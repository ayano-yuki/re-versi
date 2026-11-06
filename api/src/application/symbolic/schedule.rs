use super::{
    cnf::{Cnf, FALSE, TRUE},
    profile::Profile,
    state::State,
    symmetry,
};
use crate::application::{endgame::Endgame, frontier::Prefix};
use crate::domain::{Action, Board, Player};

/// Turn, placement and pass constraints, independent of board-transition circuits.
pub(super) struct Schedule<'a> {
    target: &'a Board,
    pub initial: &'a Board,
    offset: usize,
    pub turns: usize,
    pub profile: Profile,
    last_squares: u64,
}

impl<'a> Schedule<'a> {
    pub fn new(target: &'a Board, total_turns: usize, prefixes: &'a [Prefix]) -> Self {
        let first = prefixes.first().expect("a plan requires at least one root");
        let offset = first.actions.len();
        let initial = &first.board;
        assert!(prefixes.iter().all(|p| p.actions.len() == offset
            && p.board.size() == target.size()
            && p.board.occupied_count() == initial.occupied_count()));
        let turns = total_turns
            .checked_sub(offset)
            .expect("prefix exceeds horizon");
        let placements = target
            .occupied_count()
            .checked_sub(initial.occupied_count())
            .expect("root exceeds target occupancy");
        assert!(
            turns >= placements,
            "horizon cannot fit remaining placements"
        );
        let last_player = if total_turns % 2 == 1 {
            Player::Black
        } else {
            Player::White
        };
        Self {
            target,
            initial,
            offset,
            turns,
            profile: Profile::from_offset(offset),
            last_squares: Endgame::from_board(target).last_squares(last_player),
        }
    }

    pub fn black_turn(&self, t: usize) -> bool {
        (t + self.offset).is_multiple_of(2)
    }

    pub fn choices(&self, cnf: &mut Cnf, state: &State, t: usize) -> Vec<i32> {
        let area = self.target.size() * self.target.size();
        let mut chosen = vec![FALSE; area + 1];
        for (s, action) in chosen.iter_mut().take(area).enumerate() {
            if self.target.cells()[s].is_some()
                && state.occupied[s] != TRUE
                && (t + 1 < self.turns
                    || !self.profile.is_suffix()
                    || self.last_squares & (1 << s) != 0)
            {
                *action = cnf.variable();
            }
        }
        if self.pass_count() > 0 && t + 1 < self.turns {
            chosen[area] = cnf.variable();
        }
        chosen
    }

    pub fn constrain(
        &self,
        cnf: &mut Cnf,
        root: &State,
        moves: &[Vec<i32>],
        selectors: &[i32],
        prefixes: &[Prefix],
    ) {
        let area = self.target.size() * self.target.size();
        cnf.exactly(
            &moves.iter().map(|m| m[area]).collect::<Vec<_>>(),
            self.pass_count(),
        );
        for s in 0..area {
            if self.target.cells()[s].is_some()
                && (self.profile.is_suffix() || root.occupied[s] == FALSE)
            {
                let mut occurrences = if self.profile.is_suffix() {
                    vec![root.occupied[s]]
                } else {
                    Vec::new()
                };
                occurrences.extend(moves.iter().map(|m| m[s]));
                cnf.exactly_one(&occurrences);
            }
        }
        if let Some(first) = moves.first() {
            for (prefix, &selector) in prefixes.iter().zip(selectors) {
                if prefix.actions.last() == Some(&Action::Pass) {
                    cnf.clause(&[-selector, -first[area]]);
                }
            }
        }
        if self.offset == 0
            && let Some(square) = symmetry::first_square(self.initial, self.target)
            && let Some(first) = moves.first()
        {
            cnf.clause(&[first[square]]);
        }
    }

    fn pass_count(&self) -> usize {
        self.turns - (self.target.occupied_count() - self.initial.occupied_count())
    }
}

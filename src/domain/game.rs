use super::{Board, InputError, Player};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Place { row: usize, col: usize },
    Pass,
}

/// The turn is part of a game state even when the board is identical.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct GameState {
    board: Board,
    next_player: Player,
}

impl GameState {
    pub fn initial(size: usize) -> Result<Self, InputError> {
        Ok(Self {
            board: Board::initial(size)?,
            next_player: Player::Black,
        })
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn next_player(&self) -> Player {
        self.next_player
    }

    pub fn legal_actions(&self) -> Vec<Action> {
        let placements = self.board.placements(self.next_player);
        if placements.is_empty() {
            if self.board.can_move(self.next_player.opponent()) {
                vec![Action::Pass]
            } else {
                Vec::new()
            }
        } else {
            placements
                .into_iter()
                .map(|(index, _)| Action::Place {
                    row: index / self.board.size(),
                    col: index % self.board.size(),
                })
                .collect()
        }
    }

    pub(crate) fn after_placement(&self, index: usize, flips: &[usize]) -> Self {
        let mut next = self.clone();
        next.board.cells[index] = Some(self.next_player);
        for &index in flips {
            next.board.cells[index] = Some(self.next_player);
        }
        next.next_player = self.next_player.opponent();
        next
    }

    pub fn apply(&self, action: Action) -> Result<Self, InputError> {
        match action {
            Action::Place { row, col } => {
                if row >= self.board.size() || col >= self.board.size() {
                    return Err(InputError("着手位置が盤外です".into()));
                }
                let index = row * self.board.size() + col;
                let flips = self.board.flips(self.next_player, index);
                if flips.is_empty() {
                    return Err(InputError("そのマスには着手できません".into()));
                }
                Ok(self.after_placement(index, &flips))
            }
            Action::Pass => {
                if self.board.can_move(self.next_player) {
                    return Err(InputError("合法手があるためパスできません".into()));
                }
                if !self.board.can_move(self.next_player.opponent()) {
                    return Err(InputError(
                        "双方に合法手がなく、すでに終局しています".into(),
                    ));
                }
                let mut next = self.clone();
                next.next_player = self.next_player.opponent();
                Ok(next)
            }
        }
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;

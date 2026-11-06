use crate::domain::Player;

use super::{geometry::Geometry, position::Position, target::Target};

pub(super) const PASS: u8 = u8::MAX;

#[derive(Clone, Copy, Default)]
pub(super) struct Candidate {
    pub position: Position,
    pub action: u8,
    score: u32,
}

pub(super) struct Candidates {
    entries: [Candidate; 64],
    len: usize,
}

impl Candidates {
    pub fn generate(
        geometry: &Geometry,
        position: Position,
        player: Player,
        target: &Target,
    ) -> Self {
        let mut candidates = Self {
            entries: [Candidate::default(); 64],
            len: 0,
        };
        let (own, opponent) = position.relative(player);
        let legal = geometry.legal_moves(own, opponent);
        if legal == 0 {
            if geometry.legal_moves(opponent, own) != 0 {
                candidates.push(position, PASS, 0);
            }
            return candidates;
        }
        // Use unfiltered legal moves above: target pruning cannot allow a pass.
        let mut moves = legal & target.occupied;
        while moves != 0 {
            let index = moves.trailing_zeros() as u8;
            let square = 1 << index;
            moves &= moves - 1;
            let flips = geometry.flips(own, opponent, square);
            let next = position.play(player, square, flips);
            if target.compatible(next, geometry) {
                candidates.push(next, index, target.mismatches(next));
            }
        }
        // Only a tie-breaker within the same pass count; optimality is retained.
        candidates.entries[..candidates.len]
            .sort_unstable_by_key(|candidate| (candidate.score, candidate.action));
        candidates
    }

    fn push(&mut self, position: Position, action: u8, score: u32) {
        self.entries[self.len] = Candidate {
            position,
            action,
            score,
        };
        self.len += 1;
    }

    pub fn as_slice(&self) -> &[Candidate] {
        &self.entries[..self.len]
    }
}

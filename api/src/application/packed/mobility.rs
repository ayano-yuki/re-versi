use crate::domain::Player;

use super::{geometry::Geometry, position::Position};

pub(super) struct Mobility {
    black: u64,
    white: u64,
}

impl Mobility {
    pub fn new(position: Position, geometry: &Geometry) -> Self {
        Self {
            black: geometry.legal_moves(position.black, position.white),
            white: geometry.legal_moves(position.white, position.black),
        }
    }

    /// Check global legality before applying target restrictions: a forbidden
    /// placement cannot create a pass. A forced pass also needs a viable reply.
    pub fn can_continue(&self, player: Player, target: u64, passes_left: usize) -> bool {
        let (own, other) = match player {
            Player::Black => (self.black, self.white),
            Player::White => (self.white, self.black),
        };
        if own == 0 {
            passes_left > 0 && other & target != 0
        } else {
            own & target != 0
        }
    }

    pub fn in_target(&self, target: u64) -> u32 {
        (self.black & target).count_ones() + (self.white & target).count_ones()
    }
}

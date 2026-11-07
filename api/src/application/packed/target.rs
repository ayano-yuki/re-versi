use super::{geometry::Geometry, position::Position, relaxation::Relaxed, stability::Stability};
use crate::application::endgame::Endgame;

pub(super) struct Target {
    pub position: Position,
    pub occupied: u64,
    immutable: u64,
    stability: Stability,
    endgame: Endgame,
}

impl Target {
    pub fn new(position: Position, geometry: &Geometry) -> Self {
        let occupied = position.occupied();
        Self {
            position,
            occupied,
            immutable: geometry.immutable_squares(occupied),
            stability: Stability::new(geometry),
            endgame: Endgame::from_bits(geometry.size, position.black, position.white),
        }
    }

    pub fn compatible(&self, position: Position, geometry: &Geometry) -> bool {
        let wrong =
            (position.black & !self.position.black) | (position.white & !self.position.white);
        if wrong & self.immutable != 0 {
            return false;
        }
        if position.occupied() == self.occupied {
            return position == self.position;
        }
        if wrong != 0 {
            let full = self.stability.full_axes(position.occupied());
            for color in [position.black, position.white] {
                if color & wrong != 0 && self.stability.stable(color, &full, geometry) & wrong != 0
                {
                    return false;
                }
            }
        }
        true
    }

    pub fn mismatches(&self, position: Position) -> u32 {
        ((position.black ^ self.position.black) & position.occupied()).count_ones()
    }

    /// The last placement must flip at least one disc and cannot reuse a center disc.
    pub fn minimum_passes(&self) -> usize {
        let placements = self.occupied.count_ones() as usize - 4;
        self.endgame.minimum_passes(placements)
    }

    pub fn can_end(&self, player: crate::domain::Player) -> bool {
        self.endgame.last_squares(player) != 0
    }

    pub fn reachable_from(&self, initial: Position, geometry: &Geometry) -> bool {
        Relaxed::new(initial).can_reach(Relaxed::new(self.position), geometry)
    }

    pub fn can_finish(
        &self,
        position: Position,
        mut player: crate::domain::Player,
        turns: usize,
        geometry: &Geometry,
    ) -> bool {
        let goal = Relaxed::new(self.position);
        let mut possible = Relaxed::new(position);
        let allowed = self.occupied & !position.occupied();
        for _ in 0..turns {
            if possible.contains(goal) {
                return true;
            }
            possible = possible.advance(player, allowed, geometry);
            player = player.opponent();
        }
        possible.contains(goal)
    }
}

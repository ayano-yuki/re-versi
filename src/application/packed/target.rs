use super::{geometry::Geometry, position::Position};

pub(super) struct Target {
    pub position: Position,
    pub occupied: u64,
    immutable: u64,
}

impl Target {
    pub fn new(position: Position, geometry: &Geometry) -> Self {
        let occupied = position.occupied();
        Self {
            position,
            occupied,
            immutable: geometry.immutable_squares(occupied),
        }
    }

    pub fn compatible(&self, position: Position) -> bool {
        let wrong =
            (position.black & !self.position.black) | (position.white & !self.position.white);
        if wrong & self.immutable != 0 {
            return false;
        }
        position.occupied() != self.occupied || position == self.position
    }

    pub fn mismatches(&self, position: Position) -> u32 {
        ((position.black ^ self.position.black) & position.occupied()).count_ones()
    }
}

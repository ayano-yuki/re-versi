use crate::domain::{Board, Player};

use super::{
    frontier::Frontier,
    layout::{Layout, color},
};

pub(super) struct Position {
    pub cells: Vec<u8>,
    pub packed: Vec<u64>,
    pub frontier: Frontier,
    pub occupied: usize,
    pub mismatches: usize,
    hash: u64,
}

impl Position {
    pub fn new(initial: &Board, layout: &Layout) -> Self {
        let cells = vec![0; layout.goal.len()];
        let mut position = Self {
            frontier: Frontier::new(&cells, &layout.neighbors),
            cells,
            packed: vec![0; layout.targets.len().div_ceil(32)],
            occupied: 0,
            mismatches: layout.targets.len(),
            hash: 0,
        };
        for (index, cell) in initial.cells().iter().enumerate() {
            if let Some(player) = cell {
                position.set(index, color(*player), layout);
            }
        }
        position.frontier = Frontier::new(&position.cells, &layout.neighbors);
        position
    }

    pub fn key(&self, player: Player) -> u64 {
        self.hash
            ^ if player == Player::White {
                0xd6e8feb86659fd93
            } else {
                0
            }
    }

    pub fn set(&mut self, index: usize, new: u8, layout: &Layout) {
        let old = self.cells[index];
        self.mismatches = self.mismatches - usize::from(old != layout.goal[index])
            + usize::from(new != layout.goal[index]);
        self.occupied = self.occupied - usize::from(old != 0) + usize::from(new != 0);
        if old != 0 {
            self.hash ^= layout.keys[index][old as usize - 1];
        }
        if new != 0 {
            self.hash ^= layout.keys[index][new as usize - 1];
        }
        self.cells[index] = new;
        let slot = layout.slots[index];
        let shift = slot % 32 * 2;
        self.packed[slot / 32] = (self.packed[slot / 32] & !(3 << shift)) | ((new as u64) << shift);
    }
}

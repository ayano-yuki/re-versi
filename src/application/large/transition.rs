use crate::domain::Action;

use super::{
    capture::collect,
    layout::{Layout, NONE},
    position::Position,
};

pub(super) enum Undo {
    Place {
        index: usize,
        own: u8,
        flips: Vec<usize>,
    },
    Pass,
}

impl Undo {
    pub fn action(&self, size: usize) -> Action {
        match self {
            Self::Place { index, .. } => Action::Place {
                row: index / size,
                col: index % size,
            },
            Self::Pass => Action::Pass,
        }
    }
}

impl Position {
    pub fn apply(&mut self, index: usize, own: u8, layout: &Layout) -> Undo {
        if index == NONE {
            return Undo::Pass;
        }
        let mut flips = Vec::new();
        collect(&self.cells, layout, index, own, &mut flips);
        debug_assert!(!flips.is_empty());
        self.set(index, own, layout);
        for &flipped in &flips {
            self.set(flipped, own, layout);
        }
        self.frontier.place(index, &self.cells, &layout.neighbors);
        Undo::Place { index, own, flips }
    }

    pub fn revert(&mut self, undo: Undo, layout: &Layout) {
        if let Undo::Place { index, own, flips } = undo {
            self.set(index, 0, layout);
            for flipped in flips {
                self.set(flipped, 3 - own, layout);
            }
            self.frontier.undo(index, &self.cells, &layout.neighbors);
        }
    }
}

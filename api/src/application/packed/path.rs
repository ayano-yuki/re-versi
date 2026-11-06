use crate::domain::Action;

use super::{candidates::PASS, position::Position};

pub(super) struct Step {
    pub position: Position,
    pub parent: usize,
    pub action: u8,
}

pub(super) fn reconstruct(steps: &[Step], mut cursor: usize, size: usize) -> Vec<Action> {
    let mut actions = Vec::new();
    while steps[cursor].parent != usize::MAX {
        actions.push(action(steps[cursor].action, size));
        cursor = steps[cursor].parent;
    }
    actions.reverse();
    actions
}

pub(super) fn action(index: u8, size: usize) -> Action {
    if index == PASS {
        Action::Pass
    } else {
        Action::Place {
            row: index as usize / size,
            col: index as usize % size,
        }
    }
}

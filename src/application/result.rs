use crate::domain::Action;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SearchStats {
    pub expanded_states: usize,
    /// Cumulative admitted nodes; large-board search reuses the live board.
    pub stored_states: usize,
}

impl SearchStats {
    pub(super) fn initial() -> Self {
        Self {
            expanded_states: 0,
            stored_states: 1,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SearchOutcome {
    Found {
        actions: Vec<Action>,
        stats: SearchStats,
    },
    Unreachable {
        stats: SearchStats,
    },
    /// The search is incomplete; this does not imply unreachability.
    LimitReached {
        stats: SearchStats,
    },
}

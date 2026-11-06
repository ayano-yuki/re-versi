use crate::domain::Action;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SearchStats {
    pub expanded_states: usize,
    /// Cumulative admitted nodes, including beam candidates and repeated searches.
    pub stored_states: usize,
    pub sat_conflicts: usize,
    pub sat_decisions: usize,
    pub sat_horizons: usize,
}

impl SearchStats {
    pub(super) fn initial() -> Self {
        Self {
            expanded_states: 0,
            stored_states: 1,
            ..Self::default()
        }
    }

    /// Shared work budget: admitted board nodes plus learned SAT conflicts.
    pub fn work_units(&self) -> usize {
        self.stored_states.saturating_add(self.sat_conflicts)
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

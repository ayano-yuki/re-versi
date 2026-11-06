use crate::application::SearchStats;
use std::time::{Duration, Instant};

const TOTAL_TIME: Duration = Duration::from_secs(90);
const FRONTIER_TIME: Duration = Duration::from_secs(20);
const FRONTIER_SHARE: usize = 3;

pub(super) struct Budget {
    limit: usize,
    deadline: Instant,
}

pub(super) struct Allowance {
    pub conflicts: usize,
    pub deadline: Instant,
}

impl Budget {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            deadline: Instant::now() + TOTAL_TIME,
        }
    }

    pub fn full(&self, stats: &SearchStats) -> Option<Allowance> {
        let conflicts = self.limit.saturating_sub(stats.work_units());
        (conflicts > 0 && Instant::now() < self.deadline).then_some(Allowance {
            conflicts,
            deadline: self.deadline,
        })
    }

    pub fn frontier(&self, stats: &SearchStats) -> Option<Allowance> {
        let remaining = self.full(stats)?;
        (remaining.conflicts >= FRONTIER_SHARE).then(|| Allowance {
            conflicts: remaining.conflicts / FRONTIER_SHARE,
            deadline: remaining.deadline.min(Instant::now() + FRONTIER_TIME),
        })
    }
}

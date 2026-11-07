use super::SearchStats;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Copy, Debug)]
pub struct SearchProgress {
    pub phase: &'static str,
    pub horizon: usize,
    pub stats: SearchStats,
}

pub struct SearchControl {
    cancelled: AtomicBool,
    progress: Mutex<SearchProgress>,
}

impl Default for SearchControl {
    fn default() -> Self {
        Self {
            cancelled: AtomicBool::new(false),
            progress: Mutex::new(SearchProgress {
                phase: "queued",
                horizon: 0,
                stats: SearchStats::default(),
            }),
        }
    }
}

impl SearchControl {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
    pub fn progress(&self) -> SearchProgress {
        *self.progress.lock().expect("progress lock")
    }
    pub(crate) fn flag(&self) -> &AtomicBool {
        &self.cancelled
    }
    pub(crate) fn publish(&self, phase: &'static str, horizon: usize, stats: SearchStats) {
        *self.progress.lock().expect("progress lock") = SearchProgress {
            phase,
            horizon,
            stats,
        };
    }
}

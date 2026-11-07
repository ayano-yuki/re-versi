use serde::Serialize;
use std::sync::Arc;

use super::steps::Step;
use crate::{Board, SearchStats};

#[derive(Clone, Serialize)]
pub(super) struct SolveResponse {
    pub status: &'static str,
    #[serde(rename = "N")]
    pub size: usize,
    pub initial_board: Arc<[String]>,
    pub steps: Arc<[Step]>,
    pub counts: Option<Counts>,
    pub stats: Stats,
}

#[derive(Clone, Serialize)]
pub(super) struct Counts {
    pub turns: usize,
    pub placements: usize,
    pub passes: usize,
}

#[derive(Clone, Serialize)]
pub(super) struct Stats {
    pub expanded_states: usize,
    pub stored_states: usize,
    pub work_units: usize,
    pub sat_conflicts: usize,
    pub sat_decisions: usize,
    pub sat_horizons: usize,
    pub elapsed_ms: f64,
    pub cache_hit: bool,
}

impl Stats {
    pub fn new(stats: SearchStats, elapsed_ms: f64) -> Self {
        Self {
            expanded_states: stats.expanded_states,
            stored_states: stats.stored_states,
            work_units: stats.work_units(),
            sat_conflicts: stats.sat_conflicts,
            sat_decisions: stats.sat_decisions,
            sat_horizons: stats.sat_horizons,
            elapsed_ms,
            cache_hit: false,
        }
    }
}

pub(super) fn rows(board: &Board) -> Vec<String> {
    board
        .to_string()
        .lines()
        .map(|line| {
            line.chars()
                .map(|cell| match cell {
                    'B' => 'b',
                    'W' => 'w',
                    _ => 'n',
                })
                .collect()
        })
        .collect()
}

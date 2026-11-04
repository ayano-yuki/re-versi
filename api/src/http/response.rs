use serde::Serialize;

use super::steps::Step;
use crate::{Board, SearchStats};

#[derive(Serialize)]
pub(super) struct SolveResponse {
    pub status: &'static str,
    #[serde(rename = "N")]
    pub size: usize,
    pub initial_board: Vec<String>,
    pub steps: Vec<Step>,
    pub counts: Option<Counts>,
    pub stats: Stats,
}

#[derive(Serialize)]
pub(super) struct Counts {
    pub turns: usize,
    pub placements: usize,
    pub passes: usize,
}

#[derive(Serialize)]
pub(super) struct Stats {
    pub expanded_states: usize,
    pub stored_states: usize,
    pub elapsed_ms: f64,
}

impl Stats {
    pub fn new(stats: SearchStats, elapsed_ms: f64) -> Self {
        Self {
            expanded_states: stats.expanded_states,
            stored_states: stats.stored_states,
            elapsed_ms,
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

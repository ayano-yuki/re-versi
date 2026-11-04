use std::time::Instant;

use super::{
    ApiError,
    response::{Counts, SolveResponse, Stats, rows},
    steps,
};
use crate::{Action, Board, SearchOutcome, shortest_sequence};

pub(super) fn solve(target: Board, max_states: usize) -> Result<SolveResponse, ApiError> {
    let start = Instant::now();
    let outcome = shortest_sequence(&target, max_states)
        .map_err(|error| ApiError::invalid(error.to_string()))?;
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    let (status, actions, stats) = match outcome {
        SearchOutcome::Found { actions, stats } => ("found", Some(actions), stats),
        SearchOutcome::Unreachable { stats } => ("unreachable", None, stats),
        SearchOutcome::LimitReached { stats } => ("limit_reached", None, stats),
    };
    let counts = actions.as_ref().map(|actions| {
        let passes = actions
            .iter()
            .filter(|&&action| action == Action::Pass)
            .count();
        Counts {
            turns: actions.len(),
            placements: actions.len() - passes,
            passes,
        }
    });
    let initial =
        Board::initial(target.size()).map_err(|error| ApiError::invalid(error.to_string()))?;
    Ok(SolveResponse {
        status,
        size: target.size(),
        initial_board: rows(&initial),
        steps: steps::build(target.size(), actions.as_deref().unwrap_or_default())?,
        counts,
        stats: Stats::new(stats, elapsed),
    })
}

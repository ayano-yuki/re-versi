use std::time::Instant;

use super::{
    ApiError,
    response::{Counts, SolveResponse, Stats, rows},
    steps,
};
use crate::{
    Action, Board, Completion, SearchControl, SearchOutcome, complete_sequence, shortest_sequence,
};

pub(super) fn solve(target: &Board, max_states: usize) -> Result<SolveResponse, ApiError> {
    let start = Instant::now();
    let outcome = shortest_sequence(target, max_states)
        .map_err(|error| ApiError::invalid(error.to_string()))?;
    render(
        target.size(),
        outcome,
        start.elapsed().as_secs_f64() * 1000.0,
    )
}

pub(super) fn complete(
    target: &Board,
    control: &SearchControl,
) -> Result<Option<SolveResponse>, ApiError> {
    let start = Instant::now();
    let outcome =
        match complete_sequence(target, control).map_err(|e| ApiError::invalid(e.to_string()))? {
            Completion::Found { actions, stats } => SearchOutcome::Found { actions, stats },
            Completion::Unreachable { stats } => SearchOutcome::Unreachable { stats },
            Completion::Cancelled { .. } => return Ok(None),
        };
    render(
        target.size(),
        outcome,
        start.elapsed().as_secs_f64() * 1000.0,
    )
    .map(Some)
}

fn render(size: usize, outcome: SearchOutcome, elapsed: f64) -> Result<SolveResponse, ApiError> {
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
    let initial = Board::initial(size).map_err(|error| ApiError::invalid(error.to_string()))?;
    Ok(SolveResponse {
        status,
        size,
        initial_board: rows(&initial).into(),
        steps: steps::build(size, actions.as_deref().unwrap_or_default())?.into(),
        counts,
        stats: Stats::new(stats, elapsed),
    })
}

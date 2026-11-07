mod complete;
mod control;
mod endgame;
mod frontier;
mod large;
mod packed;
mod result;
mod symbolic;

#[cfg(test)]
mod endgame_tests;

use crate::domain::{Board, GameState, InputError};

pub use complete::{Completion, complete_sequence};
pub use control::{SearchControl, SearchProgress};
pub use result::{SearchOutcome, SearchStats};

/// Minimize placements plus forced passes from the standard initial position.
/// The target turn is unrestricted. `max_states` limits admitted board nodes
/// plus SAT conflicts; the separate counters are available in `SearchStats`.
pub fn shortest_sequence(target: &Board, max_states: usize) -> Result<SearchOutcome, InputError> {
    if max_states == 0 {
        return Err(InputError("探索状態数の上限は1以上にしてください".into()));
    }
    let initial = GameState::initial(target.size())?;
    if initial.board() == target {
        return Ok(SearchOutcome::Found {
            actions: Vec::new(),
            stats: SearchStats::initial(),
        });
    }
    if initial
        .board()
        .cells()
        .iter()
        .zip(target.cells())
        .any(|(start, end)| start.is_some() && end.is_none())
    {
        return Ok(SearchOutcome::Unreachable {
            stats: SearchStats::initial(),
        });
    }
    Ok(if target.size() <= 8 {
        packed::solve(initial.board(), target, max_states)
    } else {
        large::solve(initial.board(), target, max_states)
    })
}

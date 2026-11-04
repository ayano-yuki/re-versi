mod packed;
mod result;

use crate::domain::{Board, GameState, InputError};

pub use result::{SearchOutcome, SearchStats};

/// Minimize placements plus forced passes from the standard initial position.
/// The target turn is unrestricted. `max_states` limits admitted search nodes.
pub fn shortest_sequence(target: &Board, max_states: usize) -> Result<SearchOutcome, InputError> {
    if max_states == 0 {
        return Err(InputError("探索状態数の上限は1以上にしてください".into()));
    }
    if target.size() > 8 {
        return Err(InputError(
            "この探索方式は8×8以下の盤面に対応しています".into(),
        ));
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
    Ok(packed::solve(initial.board(), target, max_states))
}

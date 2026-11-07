use super::{SearchControl, SearchStats, large, packed};
use crate::domain::{Action, Board, InputError};

#[derive(Debug)]
pub enum Completion {
    Found {
        actions: Vec<Action>,
        stats: SearchStats,
    },
    Unreachable {
        stats: SearchStats,
    },
    Cancelled {
        stats: SearchStats,
    },
}

/// Exhaustive shortest reconstruction without a total work/time cutoff.
/// The caller may cancel. Completion time is not bounded.
pub fn complete_sequence(
    target: &Board,
    control: &SearchControl,
) -> Result<Completion, InputError> {
    let initial = Board::initial(target.size())?;
    let stats = SearchStats::initial();
    if control.is_cancelled() {
        return Ok(Completion::Cancelled { stats });
    }
    if &initial == target {
        return Ok(Completion::Found {
            actions: Vec::new(),
            stats,
        });
    }
    if initial
        .cells()
        .iter()
        .zip(target.cells())
        .any(|(a, b)| a.is_some() && b.is_none())
    {
        return Ok(Completion::Unreachable { stats });
    }
    Ok(if target.size() <= 8 {
        packed::complete::solve(&initial, target, control)
    } else {
        large::complete(&initial, target, control)
    })
}

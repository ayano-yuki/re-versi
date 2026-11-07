use crate::application::{Completion, SearchControl, SearchOutcome, SearchStats};
use crate::domain::Board;

use super::{layout::Layout, memo::Memo, position::Position, walk::WalkResult};

pub(super) struct Search<'a> {
    pub layout: Layout,
    pub position: Position,
    pub memo: Memo,
    pub stats: SearchStats,
    pub max_states: Option<usize>,
    pub control: Option<&'a SearchControl>,
}

pub(crate) fn solve(initial: &Board, target: &Board, max_states: usize) -> SearchOutcome {
    run(initial, target, Some(max_states), None).expect("bounded search cannot be cancelled")
}

pub(crate) fn complete(initial: &Board, target: &Board, control: &SearchControl) -> Completion {
    match run(initial, target, None, Some(control)) {
        Ok(SearchOutcome::Found { actions, stats }) => Completion::Found { actions, stats },
        Ok(SearchOutcome::Unreachable { stats }) => Completion::Unreachable { stats },
        Ok(SearchOutcome::LimitReached { .. }) => unreachable!("complete search has no work limit"),
        Err(stats) => Completion::Cancelled { stats },
    }
}

fn run(
    initial: &Board,
    target: &Board,
    max_states: Option<usize>,
    control: Option<&SearchControl>,
) -> Result<SearchOutcome, SearchStats> {
    let layout = Layout::new(target);
    let position = Position::new(initial, &layout);
    let mut search = Search {
        memo: Memo::new(position.packed.len(), max_states.unwrap_or(usize::MAX)),
        layout,
        position,
        stats: SearchStats::initial(),
        max_states,
        control,
    };
    if control.is_some_and(SearchControl::is_cancelled) {
        return Err(search.stats);
    }
    if !search.layout.connected()
        || search.layout.targets.iter().any(|&index| {
            search.layout.immutable[index]
                && search.position.cells[index] != 0
                && search.position.cells[index] != search.layout.goal[index]
        })
    {
        return Ok(SearchOutcome::Unreachable {
            stats: search.stats,
        });
    }
    // At most one useful pass can precede each placement. A pass after the
    // final placement cannot help reach a board-only target.
    for bound in 0..=search.layout.targets.len() - 4 {
        if let Some(control) = search.control {
            if control.is_cancelled() {
                return Err(search.stats);
            }
            control.publish("large", bound, search.stats);
        }
        if bound != 0 {
            if search
                .max_states
                .is_some_and(|max| search.stats.stored_states >= max)
            {
                return Ok(SearchOutcome::LimitReached {
                    stats: search.stats,
                });
            }
            search.stats.stored_states += 1;
        }
        match search.walk(bound) {
            WalkResult::Found(actions) => {
                return Ok(SearchOutcome::Found {
                    actions,
                    stats: search.stats,
                });
            }
            WalkResult::Failed(false) => {
                return Ok(SearchOutcome::Unreachable {
                    stats: search.stats,
                });
            }
            WalkResult::Failed(true) => {}
            WalkResult::Limit => {
                return Ok(SearchOutcome::LimitReached {
                    stats: search.stats,
                });
            }
            WalkResult::Cancelled => return Err(search.stats),
        }
    }
    Ok(SearchOutcome::Unreachable {
        stats: search.stats,
    })
}

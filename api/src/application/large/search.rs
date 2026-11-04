use crate::application::{SearchOutcome, SearchStats};
use crate::domain::Board;

use super::{layout::Layout, memo::Memo, position::Position, walk::WalkResult};

pub(super) struct Search {
    pub layout: Layout,
    pub position: Position,
    pub memo: Memo,
    pub stats: SearchStats,
    pub max_states: usize,
}

pub(crate) fn solve(initial: &Board, target: &Board, max_states: usize) -> SearchOutcome {
    let layout = Layout::new(target);
    let position = Position::new(initial, &layout);
    let mut search = Search {
        memo: Memo::new(position.packed.len(), max_states),
        layout,
        position,
        stats: SearchStats::initial(),
        max_states,
    };
    if !search.layout.connected()
        || search.layout.targets.iter().any(|&index| {
            search.layout.immutable[index]
                && search.position.cells[index] != 0
                && search.position.cells[index] != search.layout.goal[index]
        })
    {
        return SearchOutcome::Unreachable {
            stats: search.stats,
        };
    }
    // At most one useful pass can precede each placement. A pass after the
    // final placement cannot help reach a board-only target.
    for bound in 0..=search.layout.targets.len() - 4 {
        if bound != 0 {
            if search.stats.stored_states >= max_states {
                return SearchOutcome::LimitReached {
                    stats: search.stats,
                };
            }
            search.stats.stored_states += 1;
        }
        match search.walk(bound) {
            WalkResult::Found(actions) => {
                return SearchOutcome::Found {
                    actions,
                    stats: search.stats,
                };
            }
            WalkResult::Failed(false) => {
                return SearchOutcome::Unreachable {
                    stats: search.stats,
                };
            }
            WalkResult::Failed(true) => {}
            WalkResult::Limit => {
                return SearchOutcome::LimitReached {
                    stats: search.stats,
                };
            }
        }
    }
    SearchOutcome::Unreachable {
        stats: search.stats,
    }
}

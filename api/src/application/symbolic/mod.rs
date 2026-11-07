mod budget;
mod cnf;
pub(super) mod continuous;
mod frontier;
mod model;
mod plan;
mod profile;
mod rays;
mod reachability;
mod run;
mod schedule;
mod stability;
mod state;
mod symmetry;
mod transition;

use crate::application::SearchStats;
use crate::application::endgame::Endgame;
use crate::application::frontier::{Prefix, cohort};
use crate::domain::{Action, Board};
use budget::Budget;

pub(super) enum Outcome {
    Found(Vec<Action>),
    Unreachable,
    Incomplete,
}

pub(super) fn with_frontier(
    target: &Board,
    limit: usize,
    stats: &mut SearchStats,
    prefixes: &[Prefix],
) -> Outcome {
    let initial = Board::initial(target.size()).expect("validated target size");
    if &initial == target {
        return Outcome::Found(Vec::new());
    }
    let Some(placements) = target.occupied_count().checked_sub(4) else {
        return Outcome::Unreachable;
    };
    if initial
        .cells()
        .iter()
        .zip(target.cells())
        .any(|(start, end)| start.is_some() && end.is_none())
    {
        return Outcome::Unreachable;
    }
    let budget = Budget::new(limit);
    let minimum_passes = Endgame::from_board(target).minimum_passes(placements);
    let cohort = cohort(prefixes);
    if minimum_passes > 0
        && !cohort.is_empty()
        && let Some(allowance) = budget.frontier(stats)
    {
        let plan = plan::Plan::from_frontier(target, placements + minimum_passes, &cohort);
        if let run::Outcome::Found(actions) = run::solve(plan, target, allowance, stats) {
            return Outcome::Found(actions);
        }
        // UNSAT under a limited frontier does not prove this horizon impossible.
    }
    for passes in minimum_passes..placements {
        let Some(allowance) = budget.full(stats) else {
            return Outcome::Incomplete;
        };
        let plan = plan::Plan::encode(target, placements + passes);
        match run::solve(plan, target, allowance, stats) {
            run::Outcome::Interrupted => return Outcome::Incomplete,
            run::Outcome::Unsatisfiable => continue,
            run::Outcome::Found(actions) => return Outcome::Found(actions),
        }
    }
    Outcome::Unreachable
}

#[cfg(test)]
fn attempt(target: &Board, limit: usize, stats: &mut SearchStats) -> Option<Vec<Action>> {
    match with_frontier(target, limit, stats, &[]) {
        Outcome::Found(actions) => Some(actions),
        Outcome::Unreachable | Outcome::Incomplete => None,
    }
}

#[cfg(test)]
mod frontier_tests;
#[cfg(test)]
mod tests;

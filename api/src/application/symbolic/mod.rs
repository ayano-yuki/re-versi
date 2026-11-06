mod budget;
mod cnf;
mod frontier;
mod model;
mod plan;
mod profile;
mod rays;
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

pub(super) fn with_frontier(
    target: &Board,
    limit: usize,
    stats: &mut SearchStats,
    prefixes: &[Prefix],
) -> Option<Vec<Action>> {
    let initial = Board::initial(target.size()).ok()?;
    if &initial == target {
        return Some(Vec::new());
    }
    let placements = target.occupied_count().checked_sub(4)?;
    if initial
        .cells()
        .iter()
        .zip(target.cells())
        .any(|(start, end)| start.is_some() && end.is_none())
    {
        return None;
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
            return Some(actions);
        }
        // UNSAT under a limited frontier does not prove this horizon impossible.
    }
    for passes in minimum_passes..placements {
        let allowance = budget.full(stats)?;
        let plan = plan::Plan::encode(target, placements + passes);
        match run::solve(plan, target, allowance, stats) {
            run::Outcome::Interrupted => return None,
            run::Outcome::Unsatisfiable => continue,
            run::Outcome::Found(actions) => return Some(actions),
        }
    }
    None
}

#[cfg(test)]
fn attempt(target: &Board, limit: usize, stats: &mut SearchStats) -> Option<Vec<Action>> {
    with_frontier(target, limit, stats, &[])
}

#[cfg(test)]
mod frontier_tests;
#[cfg(test)]
mod tests;

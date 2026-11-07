use super::plan::Plan;
use crate::application::{SearchControl, SearchStats, frontier::Prefix};
use crate::domain::{Action, Board};
use othello_sat_engine::{Limits, Result as SatResult, Solver};

pub(in crate::application) enum Outcome {
    Found(Vec<Action>),
    Unsatisfiable,
    Interrupted,
}

pub(in crate::application) fn solve(
    target: &Board,
    horizon: usize,
    prefixes: &[Prefix],
    control: &SearchControl,
    stats: &mut SearchStats,
    limits: Limits<'_>,
) -> Outcome {
    let phase = if limits.conflicts.is_some() {
        "frontier"
    } else {
        "sat"
    };
    control.publish("encoding", horizon, *stats);
    let Plan { cnf, model } = if prefixes.is_empty() {
        Plan::encode(target, horizon)
    } else {
        Plan::from_frontier(target, horizon, prefixes)
    };
    let mut solver = Solver::default();
    for (i, clause) in cnf.clauses.iter().enumerate() {
        if i % 1024 == 0 && control.is_cancelled() {
            return Outcome::Interrupted;
        }
        solver.add_clause(clause);
    }
    drop(cnf);
    let base = *stats;
    control.publish(phase, horizon, base);
    let result = solver.solve_monitored(limits, |p| {
        let mut current = base;
        current.sat_conflicts = current.sat_conflicts.saturating_add(p.conflicts);
        current.sat_decisions = current.sat_decisions.saturating_add(p.decisions);
        current.sat_horizons += 1;
        control.publish(phase, horizon, current);
    });
    let (conflicts, decisions) = solver.counters();
    stats.sat_conflicts = stats.sat_conflicts.saturating_add(conflicts);
    stats.sat_decisions = stats.sat_decisions.saturating_add(decisions);
    stats.sat_horizons += 1;
    control.publish(phase, horizon, *stats);
    match result {
        SatResult::Satisfiable => model
            .decode(&solver, target)
            .map_or(Outcome::Interrupted, Outcome::Found),
        SatResult::Unsatisfiable => Outcome::Unsatisfiable,
        SatResult::Interrupted => Outcome::Interrupted,
    }
}

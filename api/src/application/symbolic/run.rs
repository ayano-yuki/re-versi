use super::{budget::Allowance, plan::Plan};
use crate::application::SearchStats;
use crate::domain::{Action, Board};
use othello_sat_engine::{Result as SatResult, Solver};

pub(super) enum Outcome {
    Found(Vec<Action>),
    Unsatisfiable,
    Interrupted,
}

pub(super) fn solve(
    plan: Plan,
    target: &Board,
    allowance: Allowance,
    stats: &mut SearchStats,
) -> Outcome {
    let Plan { cnf, model } = plan;
    let mut solver = Solver::default();
    for clause in &cnf.clauses {
        solver.add_clause(clause);
    }
    drop(cnf);
    let result = solver.solve(allowance.conflicts, allowance.deadline);
    let (conflicts, decisions) = solver.counters();
    stats.sat_conflicts += conflicts;
    stats.sat_decisions += decisions;
    stats.sat_horizons += 1;
    match result {
        SatResult::Interrupted => Outcome::Interrupted,
        SatResult::Unsatisfiable => Outcome::Unsatisfiable,
        SatResult::Satisfiable => model
            .decode(&solver, target)
            .map_or(Outcome::Interrupted, Outcome::Found),
    }
}

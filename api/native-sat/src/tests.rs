use super::{Result, Solver};
use std::time::{Duration, Instant};

#[test]
fn checks_sat_unsat_and_expired_deadlines() {
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut sat = Solver::default();
    sat.add_clause(&[1, 2]);
    sat.add_clause(&[-1]);
    assert!(!sat.is_true(2));
    assert_eq!(sat.solve(1000, deadline), Result::Satisfiable);
    assert!(sat.is_true(2));
    assert!(!sat.is_true(1));
    assert!(!sat.is_true(0));
    assert!(!sat.is_true(i32::MIN));
    let mut unsat = Solver::default();
    unsat.add_clause(&[]);
    assert_eq!(unsat.solve(1000, deadline), Result::Unsatisfiable);
    let mut stopped = Solver::default();
    stopped.add_clause(&[1]);
    assert_eq!(stopped.solve(1000, Instant::now()), Result::Interrupted);
}

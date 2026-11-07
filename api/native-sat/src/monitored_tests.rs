use super::{Limits, Result, Solver};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

fn pigeonhole() -> Solver {
    let mut solver = Solver::default();
    let holes = 16;
    for pigeon in 0..=holes {
        solver.add_clause(
            &(0..holes)
                .map(|h| 1 + pigeon * holes + h)
                .collect::<Vec<_>>(),
        );
    }
    for h in 0..holes {
        for a in 0..=holes {
            for b in a + 1..=holes {
                solver.add_clause(&[-(1 + a * holes + h), -(1 + b * holes + h)]);
            }
        }
    }
    solver
}

#[test]
fn monitored_search_cancels_live_native_computation_and_releases_it() {
    let cancelled = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(30));
            cancelled.store(true, Ordering::Relaxed);
        });
        let mut solver = pigeonhole();
        let start = Instant::now();
        assert_eq!(
            solver.solve_monitored(
                Limits {
                    cancelled: &cancelled,
                    conflicts: None,
                    deadline: None,
                    bytes: 64 * 1024 * 1024
                },
                |_| {}
            ),
            Result::Interrupted
        );
        assert!(start.elapsed() < Duration::from_secs(5));
    });
}

#[test]
fn memory_stop_is_not_unsat_and_callback_panics_do_not_unwind_through_c() {
    let cancelled = AtomicBool::new(false);
    let mut solver = pigeonhole();
    assert_eq!(
        solver.solve_monitored(
            Limits {
                cancelled: &cancelled,
                conflicts: None,
                deadline: None,
                bytes: 0
            },
            |_| {}
        ),
        Result::Interrupted
    );
    let panic = std::panic::catch_unwind(|| {
        let mut solver = pigeonhole();
        solver.solve_monitored(
            Limits {
                cancelled: &cancelled,
                conflicts: None,
                deadline: None,
                bytes: usize::MAX,
            },
            |_| panic!("progress callback failed"),
        );
    });
    assert!(panic.is_err());
    let mut solver = Solver::default();
    solver.add_clause(&[1]);
    assert_eq!(
        solver.solve_monitored(
            Limits {
                cancelled: &cancelled,
                conflicts: None,
                deadline: None,
                bytes: usize::MAX
            },
            |_| {}
        ),
        Result::Satisfiable
    );
    assert!(solver.is_true(1));
}

use super::{Result, Solver, ffi::*};
use std::{
    any::Any,
    ffi::{c_int, c_void},
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub struct Limits<'a> {
    pub cancelled: &'a AtomicBool,
    pub conflicts: Option<usize>,
    pub deadline: Option<Instant>,
    pub bytes: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Progress {
    pub conflicts: usize,
    pub decisions: usize,
    pub bytes: usize,
}

struct Monitor<'a, F> {
    pointer: *mut c_void,
    limits: Limits<'a>,
    report: F,
    last: Instant,
    panic: Option<Box<dyn Any + Send>>,
}

impl Solver {
    /// One uninterrupted CDCL search, with cooperative cancellation and progress.
    /// An absent conflict/deadline limit means exhaustive solving at this horizon.
    pub fn solve_monitored<F: FnMut(Progress)>(&mut self, limits: Limits<'_>, report: F) -> Result {
        assert!(!self.solved, "solve requires a fresh instance");
        self.solved = true;
        if limits.cancelled.load(Ordering::Relaxed)
            || limits.conflicts == Some(0)
            || limits.deadline.is_some_and(|t| Instant::now() >= t)
        {
            return Result::Interrupted;
        }
        let mut monitor = Monitor {
            pointer: self.pointer.as_ptr(),
            limits,
            report,
            last: Instant::now(),
            panic: None,
        };
        // SAFETY: this owned solver and stack monitor stay live during the synchronous call.
        let result = unsafe {
            if let Some(limit) = monitor.limits.conflicts {
                kissat_set_conflict_limit(
                    self.pointer.as_ptr(),
                    limit.min(u32::MAX as usize) as u32,
                );
                kissat_set_decision_limit(
                    self.pointer.as_ptr(),
                    limit.saturating_mul(16).min(u32::MAX as usize) as u32,
                );
            }
            if othello_sat_bytes(self.pointer.as_ptr()) as usize >= monitor.limits.bytes {
                return Result::Interrupted;
            }
            kissat_set_terminate(
                self.pointer.as_ptr(),
                (&mut monitor as *mut Monitor<'_, F>).cast(),
                Some(poll::<F>),
            );
            let result = kissat_solve(self.pointer.as_ptr());
            kissat_set_terminate(self.pointer.as_ptr(), std::ptr::null_mut(), None);
            result
        };
        if let Some(panic) = monitor.panic {
            resume_unwind(panic);
        }
        self.satisfied = result == 10;
        match result {
            10 => Result::Satisfiable,
            20 => Result::Unsatisfiable,
            _ => Result::Interrupted,
        }
    }
}

unsafe extern "C" fn poll<F: FnMut(Progress)>(state: *mut c_void) -> c_int {
    // SAFETY: solve_monitored supplies this exact stack type and clears the callback before return.
    let monitor = unsafe { &mut *state.cast::<Monitor<'_, F>>() };
    if monitor.panic.is_some() || monitor.limits.cancelled.load(Ordering::Relaxed) {
        return 1;
    }
    let now = Instant::now();
    if monitor.limits.deadline.is_some_and(|t| now >= t) {
        return 1;
    }
    if now.duration_since(monitor.last) < Duration::from_millis(100) {
        return 0;
    }
    monitor.last = now;
    // SAFETY: the synchronous call still owns a live native solver.
    let progress = unsafe {
        Progress {
            conflicts: othello_sat_conflicts(monitor.pointer) as usize,
            decisions: othello_sat_decisions(monitor.pointer) as usize,
            bytes: othello_sat_bytes(monitor.pointer) as usize,
        }
    };
    // Rust panics must never unwind through C; resume them after clearing the callback.
    if let Err(panic) = catch_unwind(AssertUnwindSafe(|| (monitor.report)(progress))) {
        monitor.panic = Some(panic);
        return 1;
    }
    c_int::from(progress.bytes >= monitor.limits.bytes)
}

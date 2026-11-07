mod ffi;
mod monitored;
use ffi::*;
pub use monitored::{Limits, Progress};
use std::{
    ffi::{c_int, c_void},
    ptr::NonNull,
    time::Instant,
};

#[derive(Debug, Eq, PartialEq)]
pub enum Result {
    Satisfiable,
    Unsatisfiable,
    Interrupted,
}

/// Owns one solver. All C pointers and callback lifetimes stay inside this adapter.
pub struct Solver {
    pointer: NonNull<c_void>,
    max_var: u32,
    solved: bool,
    satisfied: bool,
}

impl Default for Solver {
    fn default() -> Self {
        // SAFETY: init returns a new independent solver, released exactly once by Drop.
        let solver = Self {
            pointer: NonNull::new(unsafe { kissat_init() }).expect("SAT solver allocation"),
            max_var: 0,
            solved: false,
            satisfied: false,
        };
        unsafe {
            kissat_set_configuration(solver.pointer.as_ptr(), c"sat".as_ptr());
            kissat_set_option(solver.pointer.as_ptr(), c"quiet".as_ptr(), 1);
        }
        solver
    }
}

impl Solver {
    pub fn add_clause(&mut self, clause: &[i32]) {
        assert!(!self.solved, "Kissat is not incremental");
        // SAFETY: the owned solver is live; literals are terminated by 0 as required by IPASIR.
        unsafe {
            for &lit in clause {
                assert!(lit != 0 && lit.unsigned_abs() <= 1_000_000);
                self.max_var = self.max_var.max(lit.unsigned_abs());
                kissat_add(self.pointer.as_ptr(), lit);
            }
            kissat_add(self.pointer.as_ptr(), 0);
        }
    }

    pub fn solve(&mut self, conflicts: usize, deadline: Instant) -> Result {
        assert!(!self.solved, "solve requires a fresh instance");
        self.solved = true;
        if conflicts == 0 || Instant::now() >= deadline {
            return Result::Interrupted;
        }
        let mut deadline = deadline;
        // SAFETY: the callback borrows this stack value only during this synchronous call.
        let result = unsafe {
            kissat_set_conflict_limit(
                self.pointer.as_ptr(),
                conflicts.min(u32::MAX as usize) as u32,
            );
            kissat_set_decision_limit(
                self.pointer.as_ptr(),
                conflicts.saturating_mul(16).min(u32::MAX as usize) as u32,
            );
            kissat_set_terminate(
                self.pointer.as_ptr(),
                (&mut deadline as *mut Instant).cast(),
                Some(stop),
            );
            let result = kissat_solve(self.pointer.as_ptr());
            kissat_set_terminate(self.pointer.as_ptr(), std::ptr::null_mut(), None);
            result
        };
        self.satisfied = result == 10;
        match result {
            10 => Result::Satisfiable,
            20 => Result::Unsatisfiable,
            _ => Result::Interrupted,
        }
    }

    pub fn is_true(&self, lit: i32) -> bool {
        if !self.satisfied || lit == 0 || lit.unsigned_abs() > self.max_var {
            return false;
        }
        // SAFETY: the solver is live; the caller queries a literal after a SAT result.
        unsafe { kissat_value(self.pointer.as_ptr(), lit) == lit }
    }

    pub fn counters(&self) -> (usize, usize) {
        // SAFETY: pinned bridge reads counters from the live solver without retaining pointers.
        unsafe {
            (
                othello_sat_conflicts(self.pointer.as_ptr()) as usize,
                othello_sat_decisions(self.pointer.as_ptr()) as usize,
            )
        }
    }
}

unsafe extern "C" fn stop(state: *mut c_void) -> c_int {
    // SAFETY: solve registers a valid Instant pointer and clears it before returning.
    let deadline = unsafe { &*state.cast::<Instant>() };
    (Instant::now() >= *deadline) as c_int
}

impl Drop for Solver {
    fn drop(&mut self) {
        // SAFETY: this is the unique owner, and no callbacks outlive solve.
        unsafe {
            kissat_release(self.pointer.as_ptr());
        }
    }
}

#[cfg(test)]
mod monitored_tests;
#[cfg(test)]
mod tests;

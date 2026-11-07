use std::ffi::{c_char, c_int, c_void};

unsafe extern "C" {
    pub(super) fn kissat_init() -> *mut c_void;
    pub(super) fn kissat_release(solver: *mut c_void);
    pub(super) fn kissat_add(solver: *mut c_void, lit: c_int);
    pub(super) fn kissat_value(solver: *mut c_void, lit: c_int) -> c_int;
    pub(super) fn kissat_solve(solver: *mut c_void) -> c_int;
    pub(super) fn kissat_set_configuration(solver: *mut c_void, name: *const c_char) -> c_int;
    pub(super) fn kissat_set_option(
        solver: *mut c_void,
        name: *const c_char,
        value: c_int,
    ) -> c_int;
    pub(super) fn kissat_set_conflict_limit(solver: *mut c_void, limit: u32);
    pub(super) fn kissat_set_decision_limit(solver: *mut c_void, limit: u32);
    pub(super) fn kissat_set_terminate(
        solver: *mut c_void,
        state: *mut c_void,
        stop: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    );
    pub(super) fn othello_sat_conflicts(solver: *mut c_void) -> u64;
    pub(super) fn othello_sat_decisions(solver: *mut c_void) -> u64;
    pub(super) fn othello_sat_bytes(solver: *mut c_void) -> u64;
}

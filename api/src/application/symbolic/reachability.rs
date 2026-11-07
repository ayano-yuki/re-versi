use super::{cnf::Cnf, state::State};
use crate::application::packed::Relaxed;
use crate::domain::Board;

/// Append sound relaxed reachability facts without changing transition gate IDs.
pub(super) fn constrain(cnf: &mut Cnf, states: &[State], initial: &Board, target: &Board) {
    let bounds = Relaxed::layers(initial, target, states.len() - 1);
    for (t, state) in states.iter().enumerate().skip(1) {
        for s in 0..state.occupied.len() {
            let bit = 1 << s;
            if bounds[t].occupied() & bit == 0 {
                cnf.clause(&[-state.occupied[s]]);
            }
            if bounds[t].black & bit == 0 {
                cnf.clause(&[-state.black[s]]);
            }
            if bounds[t].white & bit == 0 {
                cnf.clause(&[-state.occupied[s], state.black[s]]);
            }
        }
    }
}

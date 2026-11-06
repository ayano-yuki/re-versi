use super::{
    cnf::{Cnf, FALSE},
    rays::Ray,
    state::State,
};

/// Exact normal Othello rules, including global legality for forced passes.
pub(super) fn encode(
    cnf: &mut Cnf,
    rays: &[Ray],
    state: &State,
    next: &State,
    moves: &[i32],
    black_turn: bool,
) {
    let area = state.occupied.len();
    let pass = moves[area];
    let white = state.white(cnf);
    let (own, opponent) = if black_turn {
        (&state.black, &white)
    } else {
        (&white, &state.black)
    };
    let mut flips = vec![Vec::new(); area];
    let mut legal = flips.clone();
    for ray in rays {
        let suffix = ray.suffix(cnf, own, opponent);
        for (s, options) in legal.iter_mut().enumerate() {
            if ray.next[s].is_some() {
                let capture = ray.capture(cnf, s, opponent, &suffix);
                options.push(capture);
                if pass != FALSE {
                    cnf.clause(&[-pass, state.occupied[s], -capture]);
                }
            }
        }
        let mut active = vec![FALSE; area];
        for &s in ray.order.iter().rev() {
            let earlier = ray.previous[s];
            let tail = ray.next[s].map_or(FALSE, |p| suffix[p]);
            let trigger = earlier.map_or(FALSE, |p| cnf.and(moves[p], tail));
            let prior = earlier.map_or(FALSE, |p| active[p]);
            let activated = cnf.or(trigger, prior);
            active[s] = cnf.and(opponent[s], activated);
            flips[s].push(active[s]);
        }
    }
    for s in 0..area {
        cnf.clause(&[-moves[s], -state.occupied[s]]);
        legal[s].push(-moves[s]);
        cnf.clause(&legal[s]);
        let captured = cnf.any(&flips[s]);
        let occupied = cnf.or(state.occupied[s], moves[s]);
        cnf.equal(next.occupied[s], occupied);
        let black = if black_turn {
            let own = cnf.or(state.black[s], moves[s]);
            cnf.or(own, captured)
        } else {
            cnf.and(state.black[s], -captured)
        };
        cnf.equal(next.black[s], black);
    }
}

/// A move cannot leave a capturable opponent ray starting at its placed disc.
/// These redundant reverse constraints strengthen propagation from the goal.
pub(super) fn postcondition(
    cnf: &mut Cnf,
    rays: &[Ray],
    state: &State,
    moves: &[i32],
    black: bool,
) {
    let white = state.white(cnf);
    let (own, opponent) = if black {
        (&state.black, &white)
    } else {
        (&white, &state.black)
    };
    for ray in rays {
        let suffix = ray.suffix(cnf, own, opponent);
        for (s, &action) in moves.iter().take(own.len()).enumerate() {
            if ray.next[s].is_some() {
                let capture = ray.capture(cnf, s, opponent, &suffix);
                cnf.clause(&[-action, -capture]);
            }
        }
    }
}

use super::{cnf::Cnf, state::State};
use crate::domain::Board;

/// Without target-occupied neighbors on both sides of any axis, a disc never flips.
pub(super) fn immutable(target: &Board, s: usize) -> bool {
    let n = target.size();
    ![(0, 1), (1, 0), (1, 1), (1, -1)]
        .into_iter()
        .any(|(dr, dc)| {
            [-1, 1].into_iter().all(|sign| {
                let row = (s / n).checked_add_signed(dr * sign);
                let col = (s % n).checked_add_signed(dc * sign);
                match (row, col) {
                    (Some(r), Some(c)) if r < n && c < n => target.cells()[r * n + c].is_some(),
                    _ => false,
                }
            })
        })
}

/// A same-color edge prefix attached to a corner is permanently stable.
/// Its color must therefore match the target at every time, not only at the end.
pub(super) fn edges(cnf: &mut Cnf, state: &State, target: &Board) {
    let n = target.size();
    let white = state.white(cnf);
    for (corner, row_step, col_step) in [
        (0, n as isize, 1),
        (n - 1, n as isize, -1),
        (n * (n - 1), -(n as isize), 1),
        (n * n - 1, -(n as isize), -1),
    ] {
        let Some(color) = target.cells()[corner] else {
            continue;
        };
        let own = if color == crate::domain::Player::Black {
            &state.black
        } else {
            &white
        };
        for step in [row_step, col_step] {
            let mut stable = own[corner];
            for distance in 1..n {
                let square = corner.checked_add_signed(step * distance as isize).unwrap();
                if target.cells()[square] != Some(color) {
                    cnf.clause(&[-stable, -own[square]]);
                    break;
                }
                stable = cnf.and(stable, own[square]);
            }
        }
    }
}

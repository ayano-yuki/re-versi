use super::{
    cnf::{Cnf, FALSE, TRUE},
    state::State,
};
use crate::application::frontier::Prefix;
use crate::domain::Player;

/// Select one reachable root, preserving the correlation between all its cells.
pub(super) fn bind(cnf: &mut Cnf, root: &mut State, prefixes: &[Prefix]) -> Vec<i32> {
    if prefixes.len() == 1 {
        return vec![TRUE];
    }
    let selectors: Vec<_> = prefixes.iter().map(|_| cnf.variable()).collect();
    cnf.exactly_one(&selectors);
    for s in 0..root.occupied.len() {
        let cells: Vec<_> = prefixes.iter().map(|p| p.board.cells()[s]).collect();
        root.occupied[s] = if cells.iter().all(|c| c.is_some()) {
            TRUE
        } else if cells.iter().all(|c| c.is_none()) {
            FALSE
        } else {
            cnf.variable()
        };
        root.black[s] = if cells.iter().all(|c| *c == Some(Player::Black)) {
            TRUE
        } else if cells.iter().all(|c| *c != Some(Player::Black)) {
            FALSE
        } else {
            cnf.variable()
        };
        for (cell, &selector) in cells.iter().zip(&selectors) {
            cnf.clause(&[
                -selector,
                if cell.is_some() {
                    root.occupied[s]
                } else {
                    -root.occupied[s]
                },
            ]);
            cnf.clause(&[
                -selector,
                if *cell == Some(Player::Black) {
                    root.black[s]
                } else {
                    -root.black[s]
                },
            ]);
        }
    }
    selectors
}

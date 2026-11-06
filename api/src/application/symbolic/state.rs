use super::{
    cnf::{Cnf, FALSE, TRUE},
    profile::Profile,
};
use crate::domain::{Board, Player};

pub(super) struct State {
    pub occupied: Vec<i32>,
    pub black: Vec<i32>,
}

impl State {
    pub fn layers(
        cnf: &mut Cnf,
        initial: &Board,
        target: &Board,
        turns: usize,
        profile: Profile,
    ) -> Vec<Self> {
        let immutable: Vec<_> = (0..target.size() * target.size())
            .map(|s| profile.is_suffix() && super::stability::immutable(target, s))
            .collect();
        (0..=turns)
            .map(|t| {
                let mut occupied = vec![FALSE; target.size() * target.size()];
                let mut black = occupied.clone();
                for s in 0..occupied.len() {
                    if t != 0 && target.cells()[s].is_none() {
                        continue;
                    }
                    if t == 0 {
                        occupied[s] = if initial.cells()[s].is_some() {
                            TRUE
                        } else {
                            FALSE
                        };
                        black[s] = if initial.cells()[s] == Some(Player::Black) {
                            TRUE
                        } else {
                            FALSE
                        };
                    } else if t == turns {
                        occupied[s] = TRUE;
                        black[s] = if target.cells()[s] == Some(Player::Black) {
                            TRUE
                        } else {
                            FALSE
                        };
                    } else {
                        occupied[s] = cnf.variable();
                        black[s] = if immutable[s] {
                            if target.cells()[s] == Some(Player::Black) {
                                occupied[s]
                            } else {
                                FALSE
                            }
                        } else {
                            cnf.variable()
                        };
                        cnf.clause(&[-black[s], occupied[s]]);
                    }
                }
                Self { occupied, black }
            })
            .collect()
    }

    pub fn white(&self, cnf: &mut Cnf) -> Vec<i32> {
        self.occupied
            .iter()
            .zip(&self.black)
            .map(|(&o, &b)| cnf.and(o, -b))
            .collect()
    }
}

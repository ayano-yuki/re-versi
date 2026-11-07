use super::{
    cnf::Cnf, frontier, model::Model, profile::REVERSE_WINDOW, rays::Ray, schedule::Schedule,
    stability, state::State, transition,
};
use crate::application::frontier::Prefix;
use crate::domain::Board;

pub(super) struct Plan {
    pub cnf: Cnf,
    pub model: Model,
}

impl Plan {
    pub fn encode(target: &Board, turns: usize) -> Self {
        let initial = Prefix {
            board: Board::initial(target.size()).expect("validated size"),
            actions: Vec::new(),
        };
        Self::from_frontier(target, turns, &[initial])
    }

    pub fn from_frontier(target: &Board, total_turns: usize, prefixes: &[Prefix]) -> Self {
        let schedule = Schedule::new(target, total_turns, prefixes);
        let mut cnf = Cnf::new();
        let area = target.size() * target.size();
        let mut states = State::layers(
            &mut cnf,
            schedule.initial,
            target,
            schedule.turns,
            schedule.profile,
        );
        let selectors = frontier::bind(&mut cnf, &mut states[0], prefixes);
        if schedule.profile.is_suffix() {
            for state in &states {
                stability::edges(&mut cnf, state, target);
            }
        }
        let rays = Ray::all(target.size());
        let mut moves: Vec<Vec<i32>> = Vec::new();
        // Preserve gate/variable insertion order: it affects native solver performance.
        for t in 0..schedule.turns {
            let chosen = schedule.choices(&mut cnf, &states[t], t);
            cnf.exactly_one(&chosen);
            if t > 0 {
                cnf.clause(&[-moves[t - 1][area], -chosen[area]]);
            }
            transition::encode(
                &mut cnf,
                &rays,
                &states[t],
                &states[t + 1],
                &chosen,
                schedule.black_turn(t),
            );
            if t + REVERSE_WINDOW >= schedule.turns {
                transition::postcondition(
                    &mut cnf,
                    &rays,
                    &states[t + 1],
                    &chosen,
                    schedule.black_turn(t),
                );
            }
            moves.push(chosen);
        }
        schedule.constrain(&mut cnf, &states[0], &moves, &selectors, prefixes);
        if !schedule.profile.is_suffix() {
            super::reachability::constrain(&mut cnf, &states, schedule.initial, target);
        }
        Self {
            cnf,
            model: Model::new(moves, selectors, prefixes),
        }
    }
}

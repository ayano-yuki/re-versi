use std::collections::{HashMap, HashSet, VecDeque};

use super::solve;
use crate::application::SearchOutcome;
use crate::domain::{Action, Board, GameState};

fn reference(depth: usize) -> HashMap<Board, (usize, bool)> {
    let start = GameState::initial(4).unwrap();
    let mut seen = HashSet::from([start.clone()]);
    let mut goals = HashMap::from([(start.board().clone(), (0, false))]);
    let mut open = VecDeque::from([(start, 0, false)]);
    while let Some((state, cost, passed)) = open.pop_front() {
        if cost == depth {
            continue;
        }
        for action in state.legal_actions() {
            let next = state.apply(action).unwrap();
            if seen.insert(next.clone()) {
                let passed = passed || action == Action::Pass;
                goals
                    .entry(next.board().clone())
                    .or_insert((cost + 1, passed));
                open.push_back((next, cost + 1, passed));
            }
        }
    }
    goals
}

fn check(target: &Board, expected: usize) {
    let SearchOutcome::Found { actions, .. } = solve(&Board::initial(4).unwrap(), target, 100_000)
    else {
        panic!("expected reachable target: {target}");
    };
    assert_eq!(actions.len(), expected, "{target}");
    let mut state = GameState::initial(4).unwrap();
    for action in actions {
        state = state.apply(action).unwrap();
    }
    assert_eq!(state.board(), target);
}

#[test]
fn iterative_pass_bounds_match_independent_bfs_through_six_turns() {
    for (target, (cost, _)) in reference(6) {
        check(&target, cost);
    }
}

#[test]
fn iterative_pass_bounds_match_bfs_for_forced_pass_positions() {
    let cases = reference(8);
    let mut passed: Vec<_> = cases.iter().filter(|(_, (_, passed))| *passed).collect();
    passed.sort_unstable_by_key(|(board, (cost, _))| (*cost, board.to_string()));
    assert!(passed.len() >= 32);
    for (target, &(cost, _)) in passed.into_iter().take(32) {
        check(target, cost);
    }
}

#[test]
fn deeper_positions_match_independent_bfs() {
    let cases = reference(10);
    let mut deepest: Vec<_> = cases.iter().collect();
    deepest
        .sort_unstable_by_key(|(board, (cost, _))| (std::cmp::Reverse(*cost), board.to_string()));
    for (target, &(cost, _)) in deepest.into_iter().take(32) {
        check(target, cost);
    }
}

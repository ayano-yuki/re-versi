#![allow(dead_code)]

use std::collections::{HashMap, HashSet, VecDeque};

use othello_sequence::{Action, Board, GameState, SearchOutcome, shortest_sequence};

pub fn replay(size: usize, actions: &[Action]) -> GameState {
    let mut state = GameState::initial(size).unwrap();
    for &action in actions {
        state = state.apply(action).unwrap();
    }
    state
}

pub fn solution(target: &Board) -> Vec<Action> {
    match shortest_sequence(target, 100_000).unwrap() {
        SearchOutcome::Found { actions, .. } => {
            assert_eq!(replay(target.size(), &actions).board(), target);
            actions
        }
        other => panic!("expected a solution, got {other:?}"),
    }
}

// Independent, unpruned breadth-first enumeration is the shortest-path oracle.
pub fn reference_boards(max_depth: usize) -> HashMap<Board, Vec<Action>> {
    let initial = GameState::initial(4).unwrap();
    let mut seen = HashSet::from([initial.clone()]);
    let mut boards = HashMap::from([(initial.board().clone(), Vec::new())]);
    let mut queue = VecDeque::from([(initial, Vec::new())]);
    while let Some((state, path)) = queue.pop_front() {
        if path.len() == max_depth {
            continue;
        }
        for action in state.legal_actions() {
            let next = state.apply(action).unwrap();
            if seen.insert(next.clone()) {
                let mut next_path = path.clone();
                next_path.push(action);
                boards
                    .entry(next.board().clone())
                    .or_insert_with(|| next_path.clone());
                queue.push_back((next, next_path));
            }
        }
    }
    boards
}

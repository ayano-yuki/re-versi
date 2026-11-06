use std::collections::{HashMap, HashSet, VecDeque};

use super::{beam, geometry::Geometry, position::Position, search, target::Target};
use crate::application::{SearchOutcome, SearchStats};
use crate::domain::{Board, GameState};

#[test]
fn every_beam_witness_matches_an_independent_shortest_path_oracle() {
    let initial = GameState::initial(4).unwrap();
    let mut seen = HashSet::from([initial.clone()]);
    let mut boards = HashMap::new();
    let mut queue = VecDeque::from([(initial.clone(), 0)]);
    while let Some((state, depth)) = queue.pop_front() {
        if depth == 8 {
            continue;
        }
        for action in state.legal_actions() {
            let next = state.apply(action).unwrap();
            boards.entry(next.board().clone()).or_insert(depth + 1);
            if seen.insert(next.clone()) {
                queue.push_back((next, depth + 1));
            }
        }
    }
    let mut cases: Vec<_> = boards.into_iter().collect();
    cases.sort_unstable_by_key(|(board, depth)| (*depth, board.to_string()));
    let geometry = Geometry::new(4);
    let start = Position::from_board(initial.board());
    let mut found = 0;
    let mut fallback = 0;
    for (board, reference) in cases.into_iter().step_by(17) {
        let target = Target::new(Position::from_board(&board), &geometry);
        let mut stats = SearchStats::initial();
        if let Some(actions) = beam::attempt(start, &target, &geometry, 10_000, &mut stats) {
            let mut replay = initial.clone();
            for &action in &actions {
                replay = replay.apply(action).unwrap();
            }
            assert_eq!(replay.board(), &board);
            assert_eq!(actions.len(), reference);
            assert!(stats.stored_states <= 10_000);
            found += 1;
        } else {
            let SearchOutcome::Found { actions, .. } =
                search::solve(start, &target, &geometry, 100_000, stats)
            else {
                panic!("complete search must recover a discarded reachable target");
            };
            assert_eq!(actions.len(), reference);
            fallback += 1;
        }
    }
    assert!(found > 32);
    assert!(fallback > 0);
}

#[test]
fn monochrome_lower_bound_uses_placement_count_and_last_mover() {
    let geometry = Geometry::new(8);
    for (color, stones, expected) in [('b', 60, 1), ('b', 59, 0), ('w', 60, 0), ('w', 59, 1)] {
        let cells = format!(
            "{}{}",
            color.to_string().repeat(stones),
            "n".repeat(64 - stones)
        );
        let board = Board::parse(8, &cells).unwrap();
        let target = Target::new(Position::from_board(&board), &geometry);
        assert_eq!(target.minimum_passes(), expected);
    }
}

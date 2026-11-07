mod support;

use othello_sequence::{
    Action, Board, Completion, GameState, SearchControl, SearchOutcome, complete_sequence,
    shortest_sequence,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[test]
fn complete_search_matches_independent_shortest_paths_and_forced_passes() {
    let mut cases: Vec<_> = support::reference_boards(6).into_iter().collect();
    cases.sort_unstable_by_key(|(board, path)| (path.len(), board.to_string()));
    for (target, reference) in cases.into_iter().step_by(19) {
        let Completion::Found { actions, .. } =
            complete_sequence(&target, &SearchControl::default()).unwrap()
        else {
            panic!("reachable board")
        };
        assert_eq!(actions.len(), reference.len());
        assert_eq!(support::replay(4, &actions).board(), &target);
    }
    let target = Board::from_json(include_str!("../../spa/src/samples/four.json")).unwrap();
    let Completion::Found { actions, .. } =
        complete_sequence(&target, &SearchControl::default()).unwrap()
    else {
        panic!("forced pass")
    };
    assert_eq!(actions.len(), 11);
    assert_eq!(support::replay(4, &actions).board(), &target);
}

#[test]
fn complete_search_finishes_an_eight_by_eight_target_that_exceeds_the_old_budget() {
    let target = Board::from_json(include_str!("../examples/sparse24.json")).unwrap();
    let SearchOutcome::Found {
        actions: bounded,
        stats,
    } = shortest_sequence(&target, 100_000).unwrap()
    else {
        panic!("the expanded SAT range must solve this target within the old budget")
    };
    assert_eq!(bounded.len(), 24);
    assert!(stats.work_units() <= 100_000);
    let control = Arc::new(SearchControl::default());
    let stop = control.clone();
    let watchdog = std::thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(30);
        while Instant::now() < until && !stop.is_cancelled() {
            std::thread::sleep(Duration::from_millis(20));
        }
        stop.cancel();
    });
    let result = complete_sequence(&target, &control).unwrap();
    control.cancel();
    watchdog.join().unwrap();
    let Completion::Found { actions, .. } = result else {
        panic!("valid sparse target must finish")
    };
    assert_eq!(actions.len(), 24);
    assert_eq!(support::replay(8, &actions).board(), &target);
}

#[test]
fn cancellation_and_impossibility_are_distinct() {
    let target = Board::parse(8, &format!("b{}", "n".repeat(63))).unwrap();
    let control = SearchControl::default();
    control.cancel();
    assert!(matches!(
        complete_sequence(&target, &control).unwrap(),
        Completion::Cancelled { .. }
    ));
    assert!(matches!(
        complete_sequence(&target, &SearchControl::default()).unwrap(),
        Completion::Unreachable { .. }
    ));
}

#[test]
fn complete_search_supports_a_board_larger_than_eight() {
    let start = GameState::initial(10).unwrap();
    let action = start
        .legal_actions()
        .into_iter()
        .find(|action| *action == (Action::Place { row: 3, col: 4 }))
        .unwrap();
    let target = start.apply(action).unwrap().board().clone();
    let Completion::Found { actions, .. } =
        complete_sequence(&target, &SearchControl::default()).unwrap()
    else {
        panic!("reachable 10x10 board")
    };
    assert_eq!(actions, vec![action]);
    assert_eq!(support::replay(10, &actions).board(), &target);
}

#[test]
fn every_five_stone_coloring_agrees_with_independent_reachability() {
    let reachable = support::reference_boards(1);
    let initial: Vec<_> = Board::initial(4)
        .unwrap()
        .to_string()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let centers = [5, 6, 9, 10];
    for square in 0..16 {
        if centers.contains(&square) {
            continue;
        }
        for placed in ['b', 'w'] {
            for pattern in 0..16 {
                let mut cells = initial.clone();
                cells[square] = placed;
                for (bit, &s) in centers.iter().enumerate() {
                    cells[s] = if pattern & (1 << bit) != 0 { 'b' } else { 'w' };
                }
                let target = Board::parse(4, &cells.into_iter().collect::<String>()).unwrap();
                let found = match complete_sequence(&target, &SearchControl::default()).unwrap() {
                    Completion::Found { actions, .. } => {
                        assert_eq!(support::replay(4, &actions).board(), &target);
                        true
                    }
                    Completion::Unreachable { .. } => false,
                    Completion::Cancelled { .. } => panic!("unexpected cancellation"),
                };
                assert_eq!(found, reachable.contains_key(&target), "{target}");
            }
        }
    }
}

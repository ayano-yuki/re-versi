mod support;

use othello_sequence::{Action, Board, GameState, SearchOutcome, shortest_sequence};
use support::solution;

#[test]
fn one_hundred_by_one_hundred_json_reconstructs_a_shortest_sequence() {
    let mut state = GameState::initial(100).unwrap();
    for turn in 0..12 {
        let actions = state.legal_actions();
        state = state.apply(actions[turn % actions.len()]).unwrap();
    }
    let rows: Vec<String> = state
        .board()
        .to_string()
        .lines()
        .map(str::to_owned)
        .collect();
    let json = serde_json::json!({"N": 100, "board": rows});
    let target = Board::from_json(&json.to_string()).unwrap();
    let actions = solution(&target);
    assert_eq!(actions.len(), target.occupied_count() - 4);
    assert!(
        actions
            .iter()
            .all(|action| matches!(action, Action::Place { .. }))
    );
}

#[test]
fn hundred_by_hundred_initial_and_limits_are_supported() {
    assert!(solution(&Board::initial(100).unwrap()).is_empty());
    let next = GameState::initial(100)
        .unwrap()
        .apply(Action::Place { row: 48, col: 49 })
        .unwrap();
    assert_eq!(
        solution(next.board()),
        vec![Action::Place { row: 48, col: 49 }]
    );
    assert!(matches!(
        shortest_sequence(next.board(), 1).unwrap(),
        SearchOutcome::LimitReached { .. }
    ));
}

#[test]
fn disconnected_target_stones_are_immediately_unreachable() {
    let mut text: Vec<_> = Board::initial(100)
        .unwrap()
        .to_string()
        .chars()
        .filter(|&c| c != '\n')
        .collect();
    text[0] = 'B';
    let target = Board::parse(100, &text.into_iter().collect::<String>()).unwrap();
    let SearchOutcome::Unreachable { stats } = shortest_sequence(&target, 10).unwrap() else {
        panic!("disconnected target must be unreachable");
    };
    assert_eq!(stats.expanded_states, 0);
}

#[test]
fn dense_hundred_by_hundred_search_obeys_the_work_budget() {
    let target = Board::parse(100, &"b".repeat(10_000)).unwrap();
    let SearchOutcome::LimitReached { stats } = shortest_sequence(&target, 64).unwrap() else {
        panic!("the dense fixture should exhaust this small work budget");
    };
    assert_eq!(stats.stored_states, 64);
}

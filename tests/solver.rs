mod support;

use othello_sequence::{Action, Board, GameState, SearchOutcome, shortest_sequence};
use support::solution;

#[test]
fn reconstructs_zero_and_one_move_targets() {
    assert!(solution(&Board::initial(4).unwrap()).is_empty());
    let target = Board::parse(4, ".B..\n.BB.\n.BW.\n....").unwrap();
    assert_eq!(solution(&target), vec![Action::Place { row: 0, col: 1 }]);
}

#[test]
fn rejects_impossible_targets_and_distinguishes_search_limits() {
    for text in [
        "....\n..B.\n.BW.\n....",
        "....\n.BB.\n.BW.\n....",
        "B...\n.WB.\n.BW.\n....",
    ] {
        let target = Board::parse(4, text).unwrap();
        assert!(matches!(
            shortest_sequence(&target, 100).unwrap(),
            SearchOutcome::Unreachable { .. }
        ));
    }
    let reachable = Board::parse(4, ".B..\n.BB.\n.BW.\n....").unwrap();
    assert!(matches!(
        shortest_sequence(&reachable, 1).unwrap(),
        SearchOutcome::LimitReached { .. }
    ));
    assert!(matches!(
        shortest_sequence(&Board::initial(8).unwrap(), 1).unwrap(),
        SearchOutcome::Found { .. }
    ));
}

#[test]
fn packed_and_large_board_backends_reconstruct_legal_sequences() {
    for size in [4, 6, 8, 10, 12] {
        let mut state = GameState::initial(size).unwrap();
        for index in 0..6 {
            let actions = state.legal_actions();
            state = state.apply(actions[index % actions.len()]).unwrap();
            let actions = solution(state.board());
            assert!(actions.len() <= index + 1);
            assert!(actions.len() >= state.board().occupied_count() - 4);
        }
    }
}

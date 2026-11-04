mod support;

use othello_sequence::{Action, Board, SearchOutcome, shortest_sequence};
use support::{reference_boards, replay, solution};

#[test]
fn optimized_search_matches_bfs_for_every_position_through_six_turns() {
    let boards = reference_boards(6);
    assert!(boards.len() > 100);
    for (target, reference) in boards {
        assert_eq!(solution(&target).len(), reference.len(), "{target}");
    }
}

#[test]
fn forced_passes_are_legal_and_paths_minimize_them() {
    let boards = reference_boards(8);
    let mut cases: Vec<_> = boards
        .iter()
        .filter(|(_, path)| path.contains(&Action::Pass))
        .collect();
    cases.sort_unstable_by_key(|(board, path)| (path.len(), board.to_string()));
    assert!(cases.len() >= 16);
    for (target, reference) in cases.into_iter().take(32) {
        let actions = solution(target);
        assert_eq!(actions.len(), reference.len());
        assert!(actions.contains(&Action::Pass));
        for (index, &action) in actions.iter().enumerate() {
            if action == Action::Pass {
                let before = replay(4, &actions[..index]);
                assert_eq!(before.legal_actions(), vec![Action::Pass]);
                let after = before.apply(Action::Pass).unwrap();
                assert_eq!(before.board(), after.board());
                assert_ne!(before.next_player(), after.next_player());
            }
        }
    }
}

#[test]
fn all_five_stone_boards_agree_with_exhaustive_reachability() {
    let reachable = reference_boards(1);
    let initial: Vec<_> = Board::initial(4)
        .unwrap()
        .to_string()
        .chars()
        .filter(|&symbol| symbol != '\n')
        .collect();
    for index in 0..16 {
        if initial[index] != '.' {
            continue;
        }
        for symbol in ['B', 'W'] {
            let mut cells = initial.clone();
            cells[index] = symbol;
            let target = Board::parse(4, &cells.iter().collect::<String>()).unwrap();
            let result = shortest_sequence(&target, 100).unwrap();
            assert_eq!(
                matches!(result, SearchOutcome::Found { .. }),
                reachable.contains_key(&target),
                "{target}"
            );
        }
    }
}

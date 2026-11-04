use crate::domain::{Board, Player};

use super::{capture, layout::Layout, moves, position::Position};

#[test]
fn large_captures_match_array_rules_and_undo_restores_all_state() {
    let mut random = 127_u64;
    for size in [10, 12, 100] {
        let text: String = (0..size * size)
            .map(|_| {
                random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                ['n', 'b', 'w'][(random >> 32) as usize % 3]
            })
            .collect();
        let board = Board::parse(size, &text).unwrap();
        let target = Board::parse(size, &"b".repeat(size * size)).unwrap();
        let layout = Layout::new(&target);
        let mut position = Position::new(&board, &layout);
        let mut before_frontier = position.frontier.indices().to_vec();
        before_frontier.sort_unstable();
        let before = (
            position.cells.clone(),
            position.packed.clone(),
            position.key(Player::Black),
            position.mismatches,
        );
        let mut flips = Vec::new();
        for (player, own) in [(Player::Black, 1), (Player::White, 2)] {
            for index in 0..size * size {
                let mut expected = board.flips(player, index);
                capture::collect(&position.cells, &layout, index, own, &mut flips);
                expected.sort_unstable();
                flips.sort_unstable();
                assert_eq!(flips, expected);
                if flips.is_empty() {
                    continue;
                }
                assert!(before_frontier.binary_search(&index).is_ok());
                if size == 100 && index % 97 != 0 {
                    continue;
                }
                let undo = position.apply(index, own, &layout);
                assert_eq!(position.cells[index], own);
                for &index in &expected {
                    assert_eq!(position.cells[index], own);
                }
                position.revert(undo, &layout);
                assert_eq!(position.cells, before.0);
                assert_eq!(position.packed, before.1);
                assert_eq!(position.key(Player::Black), before.2);
                assert_eq!(position.mismatches, before.3);
                let mut frontier = position.frontier.indices().to_vec();
                frontier.sort_unstable();
                assert_eq!(frontier, before_frontier);
            }
        }
    }
}

#[test]
fn captures_ninety_eight_stones_across_many_machine_words() {
    let mut cells = vec!['n'; 10_000];
    cells[5001..5099].fill('w');
    cells[5099] = 'b';
    let board = Board::parse(100, &cells.into_iter().collect::<String>()).unwrap();
    let target = Board::parse(100, &"b".repeat(10_000)).unwrap();
    let layout = Layout::new(&target);
    let mut position = Position::new(&board, &layout);
    let packed = position.packed.clone();
    let undo = position.apply(5000, 1, &layout);
    assert!(position.cells[5000..5100].iter().all(|&cell| cell == 1));
    position.revert(undo, &layout);
    assert_eq!(position.packed, packed);
}

#[test]
fn target_pruning_cannot_create_a_pass_in_large_backend() {
    let initial = Board::initial(4).unwrap();
    let target = Board::parse(4, "B...\n.WB.\n.BW.\n....").unwrap();
    let layout = Layout::new(&target);
    let position = Position::new(&initial, &layout);
    assert!(moves::generate(&position, &layout, 1).is_empty());
}

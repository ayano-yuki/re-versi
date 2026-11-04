use super::*;

#[test]
fn flips_all_eight_directions_in_one_move() {
    let mut board = Board::parse(6, &".".repeat(36)).unwrap();
    for dr in -1_isize..=1 {
        for dc in -1_isize..=1 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let near_row = 2_usize.checked_add_signed(dr).unwrap();
            let near_col = 2_usize.checked_add_signed(dc).unwrap();
            let far_row = 2_usize.checked_add_signed(2 * dr).unwrap();
            let far_col = 2_usize.checked_add_signed(2 * dc).unwrap();
            board.cells[near_row * 6 + near_col] = Some(Player::White);
            board.cells[far_row * 6 + far_col] = Some(Player::Black);
        }
    }
    let state = GameState {
        board,
        next_player: Player::Black,
    };
    assert_eq!(state.board.flips(Player::Black, 2 * 6 + 2).len(), 8);
    let next = state.apply(Action::Place { row: 2, col: 2 }).unwrap();
    assert_eq!(next.board.occupied_count(), 17);
    assert!(!next.board.cells.contains(&Some(Player::White)));
}

#[test]
fn does_not_wrap_at_row_boundaries_or_capture_unbracketed_lines() {
    let board = Board::parse(4, "....\nWB..\n....\n....").unwrap();
    assert!(board.flips(Player::Black, 3).is_empty());
    let board = Board::parse(4, ".WW.\n....\n....\n....").unwrap();
    assert!(board.flips(Player::Black, 0).is_empty());
}

#[test]
fn terminal_position_does_not_allow_passes_even_with_empty_squares() {
    let state = GameState {
        board: Board::parse(4, "BBBB\nBBBB\nBBBB\nBB..").unwrap(),
        next_player: Player::White,
    };
    assert!(state.legal_actions().is_empty());
    assert!(state.apply(Action::Pass).is_err());
}

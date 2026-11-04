use othello_sequence::{Action, Board, GameState, Player, shortest_sequence};

#[test]
fn validates_size_symbols_and_cell_count() {
    assert!(Board::parse(3, ".........").is_err());
    assert!(Board::parse(2, "....").is_err());
    assert!(Board::parse(4, "....").is_err());
    assert!(Board::parse(4, "....\n.WB.\n.BW.\n...X").is_err());
    assert_eq!(
        Board::parse(4, "....\n.wb.\n.bw.\n....").unwrap(),
        Board::initial(4).unwrap()
    );
    assert!(shortest_sequence(&Board::initial(4).unwrap(), 0).is_err());
}

#[test]
fn initial_position_and_four_legal_moves() {
    let initial = GameState::initial(4).unwrap();
    assert_eq!(initial.board().to_string(), "....\n.WB.\n.BW.\n....");
    assert_eq!(initial.next_player(), Player::Black);
    assert_eq!(
        initial.legal_actions(),
        vec![
            Action::Place { row: 0, col: 1 },
            Action::Place { row: 1, col: 0 },
            Action::Place { row: 2, col: 3 },
            Action::Place { row: 3, col: 2 },
        ]
    );
    assert!(initial.apply(Action::Pass).is_err());
    assert!(initial.apply(Action::Place { row: 0, col: 0 }).is_err());
    assert!(initial.apply(Action::Place { row: 1, col: 1 }).is_err());
    assert!(initial.apply(Action::Place { row: 4, col: 0 }).is_err());
}

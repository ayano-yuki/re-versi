use othello_sequence::{Action, Board, SearchOutcome, shortest_sequence};

#[test]
fn json_one_move_example_is_solved() {
    let target = Board::from_json(include_str!("../../examples/one_move.json")).unwrap();
    assert_eq!(target.size(), 4);
    assert_eq!(target.to_string(), ".B..\n.BB.\n.BW.\n....");
    match shortest_sequence(&target, 100).unwrap() {
        SearchOutcome::Found { actions, .. } => {
            assert_eq!(actions, vec![Action::Place { row: 0, col: 1 }]);
        }
        outcome => panic!("expected solution, got {outcome:?}"),
    }
}

#[test]
fn accepts_the_requested_eight_by_eight_format() {
    let target = Board::from_json(include_str!(
        "../../examples/unreachable_missing_centers.json"
    ))
    .unwrap();
    assert_eq!(target.size(), 8);
    assert_eq!(target.occupied_count(), 40);
    assert!(matches!(
        shortest_sequence(&target, 100).unwrap(),
        SearchOutcome::Unreachable { .. }
    ));
}

#[test]
fn rejects_invalid_json_and_field_types() {
    for input in [
        "N: 8\nnnnnnnnn",
        r#"{"N": 4}"#,
        r#"{"board": ["nnnn", "nwbn", "nbwn", "nnnn"]}"#,
        r#"{"N": "4", "board": ["nnnn", "nwbn", "nbwn", "nnnn"]}"#,
        r#"{"N": 4, "board": "nnnnnwbnnbwnnnnn"}"#,
        r#"{"N": -4, "board": []}"#,
        r#"{"N": 4.0, "board": []}"#,
        r#"{"N": 4, "board": ["nnnn", "nwbn", "nbwn", null]}"#,
        r#"{"N": 4, "board": ["nnnn", "nwbn", "nbwn", "nnnn"], "typo": 1}"#,
    ] {
        assert!(Board::from_json(input).is_err(), "{input}");
    }
}

#[test]
fn validates_each_row_instead_of_only_total_cell_count() {
    for input in [
        r#"{"N": 4, "board": ["nnnn", "nwbn", "nbwn"]}"#,
        r#"{"N": 4, "board": ["nnn", "nwbnn", "nbwn", "nnnn"]}"#,
        r#"{"N": 4, "board": ["nnnn", "nwbn", "nbwn", "nnnx"]}"#,
        r#"{"N": 3, "board": ["nnn", "nwb", "nbw"]}"#,
        r#"{"N": 0, "board": []}"#,
    ] {
        assert!(Board::from_json(input).is_err(), "{input}");
    }
}

#[test]
fn accepts_legacy_symbols_inside_json() {
    let target =
        Board::from_json(r#"{"N": 4, "board": ["....", ".WB.", ".BW.", "...."]}"#).unwrap();
    assert_eq!(target, Board::initial(4).unwrap());
}

use othello_sequence::{
    Board, Completion, SearchControl, SearchOutcome, complete_sequence, shortest_sequence,
};

#[test]
fn connected_but_unfillable_branch_is_proved_without_enumerating_boards() {
    // A legal 18-placement target plus b at (0, 1). It touches the target, but
    // the required capture support can never be built inside that target.
    let target = Board::from_json(include_str!("../../examples/unreachable_branch.json")).unwrap();
    let SearchOutcome::Unreachable { stats } = shortest_sequence(&target, 1).unwrap() else {
        panic!("relaxed failure is a proof, not a budget exhaustion")
    };
    assert_eq!(stats.expanded_states, 0);
    assert_eq!(stats.stored_states, 1);
    let Completion::Unreachable { stats } =
        complete_sequence(&target, &SearchControl::default()).unwrap()
    else {
        panic!("complete search must share the same early proof")
    };
    assert_eq!(stats.sat_horizons, 0);
    assert_eq!(stats.expanded_states, 0);
}

#[test]
fn checkerboard_is_proved_impossible_without_a_sat_search() {
    let target =
        Board::from_json(include_str!("../../examples/unreachable_checkerboard.json")).unwrap();
    let SearchOutcome::Unreachable { stats } = shortest_sequence(&target, 1).unwrap() else {
        panic!("no legal last placement exists")
    };
    assert_eq!(stats.expanded_states, 0);
    assert_eq!(stats.sat_horizons, 0);
    assert!(matches!(
        complete_sequence(&target, &SearchControl::default()).unwrap(),
        Completion::Unreachable { .. }
    ));
}

mod http_support;
mod support;

use othello_sequence::{Action, Board, SearchOutcome, shortest_sequence};
use support::replay;

const TARGET: &str = include_str!("../../examples/black60.json");
const WHITE_TARGET: &str = include_str!("../../examples/white64.json");

#[test]
fn supplied_sixty_black_stones_have_a_proven_shortest_sequence_within_budget() {
    let target = Board::from_json(TARGET).unwrap();
    let SearchOutcome::Found { actions, stats } = shortest_sequence(&target, 500_000).unwrap()
    else {
        panic!("the supplied dense target must be solved within 500,000 states");
    };
    assert_eq!(replay(8, &actions).board(), &target);
    assert_eq!(actions.len(), 57);
    assert_eq!(actions.iter().filter(|&&a| a == Action::Pass).count(), 1);
    assert!(stats.stored_states <= 500_000);
    assert!(stats.expanded_states <= stats.stored_states);
    // 60 stones require 56 placements. Without a pass the last mover is white,
    // and a legal white placement leaves at least one white stone. Thus 57 is minimal.
}

#[test]
fn full_white_and_full_black_boards_have_shortest_legal_sequences() {
    let targets = [
        (Board::from_json(WHITE_TARGET).unwrap(), 0),
        (Board::parse(8, &"b".repeat(64)).unwrap(), 1),
    ];
    for (target, passes) in targets {
        let SearchOutcome::Found { actions, stats } = shortest_sequence(&target, 500_000).unwrap()
        else {
            panic!("a full monochrome board must be solved within 500,000 states");
        };
        assert_eq!(replay(8, &actions).board(), &target);
        assert_eq!(actions.len(), 60 + passes);
        assert_eq!(
            actions.iter().filter(|&&a| a == Action::Pass).count(),
            passes
        );
        assert!(stats.stored_states <= 500_000);
    }
}

#[test]
fn an_incomplete_dense_search_stays_unknown_and_honors_the_shared_budget() {
    let target = Board::from_json(TARGET).unwrap();
    for budget in [1, 10_000] {
        let SearchOutcome::LimitReached { stats } = shortest_sequence(&target, budget).unwrap()
        else {
            panic!("a discarded beam must not prove unreachability");
        };
        assert_eq!(stats.stored_states, budget);
        assert!(stats.expanded_states <= stats.stored_states);
    }
}

#[tokio::test]
async fn dense_target_is_solved_through_the_same_api_used_by_the_spa() {
    for (input, turns, placements, passes) in [(TARGET, 57, 56, 1), (WHITE_TARGET, 60, 60, 0)] {
        http_support::solution::assert_found(input, [turns, placements, passes], 500_000).await;
    }
}

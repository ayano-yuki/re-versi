mod http_support;

use othello_sequence::{Board, SearchOutcome, shortest_sequence};

const TARGET: &str = include_str!("../../examples/quadrants.json");

#[tokio::test]
async fn supplied_quadrants_are_solved_at_the_placement_lower_bound() {
    let response = http_support::solution::assert_found(TARGET, [60, 60, 0], 500_000).await;
    assert_eq!(response["stats"]["sat_horizons"], 1);
    assert!(response["stats"]["sat_decisions"].as_u64().unwrap() > 0);
    // Every solution needs 64 - 4 = 60 placements. This 60-turn witness is shortest.
}

#[test]
fn mixed_target_uses_one_shared_budget_without_false_impossibility() {
    let target = Board::from_json(TARGET).unwrap();
    let outcome = shortest_sequence(&target, 10_000).unwrap();
    let stats = match outcome {
        SearchOutcome::LimitReached { stats } => stats,
        SearchOutcome::Found { actions, stats } => {
            assert_eq!(actions.len(), 60);
            stats
        }
        SearchOutcome::Unreachable { .. } => panic!("known reachable target"),
    };
    assert!(stats.sat_horizons > 0);
    assert!(stats.work_units() <= 10_000);
}

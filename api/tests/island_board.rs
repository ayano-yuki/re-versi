mod http_support;

#[tokio::test]
async fn corner_and_center_white_islands_have_a_verified_shortest_61_turn_path() {
    let input = include_str!("../../examples/white_islands.json");
    let response = http_support::solution::assert_found(input, [61, 60, 1], 500_000).await;
    assert!(response["stats"]["sat_horizons"].as_u64().unwrap() >= 1);
    assert!(response["stats"]["sat_conflicts"].as_u64().unwrap() > 0);
    // 60 placements are necessary. White cannot legally place last in the target,
    // so at least one pass is required; the witnessed 61 turns are shortest.
}

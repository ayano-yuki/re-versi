mod http_support;

#[tokio::test]
async fn expanded_sat_range_solves_the_old_limited_sparse_target_within_100k() {
    let input = include_str!("../../examples/sparse24.json");
    let response = http_support::solution::assert_found(input, [24, 24, 0], 100_000).await;
    assert!(response["stats"]["sat_horizons"].as_u64().unwrap() > 0);
    assert_eq!(response["stats"]["cache_hit"], false);
}

mod http_support;

use http_support::{app, solve};
use serde_json::{Value, json};

fn target() -> Value {
    json!({"N": 4, "board": ["nbnn", "nbbn", "nbwn", "nnnn"]})
}

#[tokio::test]
async fn returns_a_shortest_sequence_with_replay_deltas() {
    let (status, body) = solve(app(), target()).await;
    assert_eq!(status, 200);
    assert_eq!(body["status"], "found");
    assert_eq!(
        body["initial_board"],
        json!(["nnnn", "nwbn", "nbwn", "nnnn"])
    );
    assert_eq!(
        body["steps"],
        json!([{"player": "b", "kind": "place", "row": 0, "col": 1, "flipped": [[1, 1]]}])
    );
    assert_eq!(
        body["counts"],
        json!({"turns": 1, "placements": 1, "passes": 0})
    );
    assert!(body["stats"]["elapsed_ms"].as_f64().unwrap() >= 0.0);
}

#[tokio::test]
async fn distinguishes_unreachable_and_work_limit() {
    let (_, body) = solve(
        app(),
        json!({"N": 4, "board": ["bnnn", "nwbn", "nbwn", "nnnn"]}),
    )
    .await;
    assert_eq!(body["status"], "unreachable");
    assert!(body["counts"].is_null());
    let mut request = target();
    request["max_states"] = json!(1);
    let (_, body) = solve(app(), request).await;
    assert_eq!(body["status"], "limit_reached");
    assert_eq!(body["steps"], json!([]));
}

#[tokio::test]
async fn rejects_invalid_dimensions_symbols_fields_and_budgets() {
    for request in [
        json!({"N": 102, "board": []}),
        json!({"N": 5, "board": []}),
        json!({"N": 4, "board": ["nnn", "nwbnn", "nbwn", "nnnn"]}),
        json!({"N": 4, "board": ["nnnn", "nwbn", "nbwn", "nnnx"]}),
        json!({"N": 4, "board": ["nnnn", "nwbn", "nbwn", "nnnn"], "max_states": 500001}),
        json!({"N": 4, "board": ["nnnn", "nwbn", "nbwn", "nnnn"], "max_states": 0}),
        json!({"N": 4, "board": [], "unknown": true}),
    ] {
        let (status, body) = solve(app(), request).await;
        assert!(status == 400 || status == 422);
        assert_eq!(body["error"]["code"], "invalid_request");
    }
}

#[tokio::test]
async fn supports_hundred_by_hundred_without_full_board_snapshots_per_step() {
    let request: Value = serde_json::from_str(include_str!("../../examples/hundred.json")).unwrap();
    let (status, body) = solve(app(), request).await;
    assert_eq!(status, 200);
    assert_eq!(body["counts"]["turns"], 12);
    assert_eq!(body["initial_board"].as_array().unwrap().len(), 100);
    assert!(body.to_string().len() < 20000);
}

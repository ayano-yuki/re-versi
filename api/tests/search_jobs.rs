mod http_support;
use http_support::jobs::{call, finished};
use othello_sequence::http::{ApiState, router};
use serde_json::{Value, json};

fn one_move() -> Value {
    json!({"N":4,"board":["nbnn","nbbn","nbwn","nnnn"]})
}

fn one_move_10() -> Value {
    let mut board = vec!["n".repeat(10); 10];
    board[3] = "nnnnbnnnnn".into();
    board[4] = "nnnnbbnnnn".into();
    board[5] = "nnnnbwnnnn".into();
    json!({"N":10,"board":board})
}

#[tokio::test]
async fn complete_job_finishes_the_previously_limited_eight_by_eight() {
    let app = http_support::app();
    let input = serde_json::from_str(include_str!("../../examples/sparse24.json")).unwrap();
    let (status, submitted) = call(&app, "POST", "/api/v1/searches", Some(input)).await;
    assert!(status == 200 || status == 202);
    let view = finished(&app, submitted["id"].as_str().unwrap()).await;
    assert_eq!(view["status"], "completed");
    assert_eq!(view["result"]["status"], "found");
    assert_eq!(view["result"]["counts"]["turns"], 24);
    assert_eq!(view["progress"]["phase"], "done");
}

#[tokio::test]
async fn complete_job_accepts_a_board_larger_than_eight() {
    let app = http_support::app();
    let (status, submitted) = call(&app, "POST", "/api/v1/searches", Some(one_move_10())).await;
    assert!(status == 200 || status == 202);
    let view = finished(&app, submitted["id"].as_str().unwrap()).await;
    assert_eq!(view["status"], "completed");
    assert_eq!(view["result"]["status"], "found");
    assert_eq!(view["result"]["N"], 10);
    assert_eq!(view["result"]["counts"]["turns"], 1);
}

#[tokio::test]
async fn queued_duplicates_share_an_id_and_cancel_without_waiting_for_a_slot() {
    let state = ApiState::default();
    let permit = state.searches.clone().acquire_owned().await.unwrap();
    let app = router(state, vec![]);
    let (status, first) = call(&app, "POST", "/api/v1/searches", Some(one_move())).await;
    assert_eq!(status, 202);
    assert_eq!(first["status"], "queued");
    let (_, second) = call(&app, "POST", "/api/v1/searches", Some(one_move())).await;
    assert_eq!(first["id"], second["id"]);
    assert_eq!(second["reused"], true);
    let path = format!("/api/v1/searches/{}", first["id"].as_str().unwrap());
    for _ in 0..2 {
        let (status, view) = call(&app, "DELETE", &path, None).await;
        assert_eq!(status, 202);
        assert_eq!(view["status"], "cancelled");
    }
    drop(permit);
}

#[tokio::test]
async fn proved_cache_bypasses_busy_slots_and_normalizes_aliases() {
    let state = ApiState::default();
    let app = router(state.clone(), vec![]);
    let (_, first) = call(&app, "POST", "/api/v1/solve", Some(one_move())).await;
    assert_eq!(first["stats"]["cache_hit"], false);
    let _permit = state.searches.acquire_owned().await.unwrap();
    let alias = json!({"N":4,"board":[".B..",".BB.",".BW.","...."]});
    let (code, hit) = call(&app, "POST", "/api/v1/solve", Some(alias.clone())).await;
    assert_eq!(code, 200);
    assert_eq!(hit["stats"]["cache_hit"], true);
    assert_eq!(hit["steps"], first["steps"]);
    let (code, view) = call(&app, "POST", "/api/v1/searches", Some(alias)).await;
    assert_eq!(code, 200);
    assert_eq!(view["status"], "completed");
}

#[tokio::test]
async fn reusing_a_result_does_not_modify_the_original_job_statistics() {
    let app = http_support::app();
    let (_, submitted) = call(&app, "POST", "/api/v1/searches", Some(one_move())).await;
    let id = submitted["id"].as_str().unwrap();
    let original = finished(&app, id).await;
    assert_eq!(original["result"]["stats"]["cache_hit"], false);
    let (code, cached) = call(&app, "POST", "/api/v1/solve", Some(one_move())).await;
    assert_eq!(code, 200);
    assert_eq!(cached["stats"]["cache_hit"], true);
    assert_eq!(cached["steps"], original["result"]["steps"]);
    let again = finished(&app, id).await;
    assert_eq!(again["result"], original["result"]);
}

#[tokio::test]
async fn limited_results_are_not_cached_and_concurrent_requests_are_coalesced() {
    let app = http_support::app();
    let mut limited = one_move();
    limited["max_states"] = json!(1);
    let (_, result) = call(&app, "POST", "/api/v1/solve", Some(limited.clone())).await;
    assert_eq!(result["status"], "limit_reached");
    let (_, proof) = call(&app, "POST", "/api/v1/solve", Some(one_move())).await;
    assert_eq!(proof["status"], "found");
    assert_eq!(proof["stats"]["cache_hit"], false);
    let (_, hit) = call(&app, "POST", "/api/v1/solve", Some(limited)).await;
    assert_eq!(hit["status"], "found");
    assert_eq!(hit["stats"]["cache_hit"], true);
    let input: Value = serde_json::from_str(include_str!("../../examples/sparse24.json")).unwrap();
    let (a, b) = tokio::join!(
        call(&app, "POST", "/api/v1/solve", Some(input.clone())),
        call(&app, "POST", "/api/v1/solve", Some(input))
    );
    assert_eq!(a.0, 200);
    assert_eq!(b.0, 200);
    assert_eq!(a.1["stats"]["stored_states"], b.1["stats"]["stored_states"]);
}

#[tokio::test]
async fn invalid_jobs_and_unknown_identifiers_return_structured_errors() {
    let app = http_support::app();
    for input in [
        json!({"N":10,"board":[]}),
        json!({"N":4,"board":[],"max_states":1}),
    ] {
        let (code, body) = call(&app, "POST", "/api/v1/searches", Some(input)).await;
        assert!(code == 400 || code == 422);
        assert_eq!(body["error"]["code"], "invalid_request");
    }
    for method in ["GET", "DELETE"] {
        let (code, body) = call(&app, method, "/api/v1/searches/missing", None).await;
        assert_eq!(code, 404);
        assert_eq!(body["error"]["code"], "not_found");
    }
}

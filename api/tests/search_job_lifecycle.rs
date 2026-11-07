mod http_support;
use http_support::jobs::{call, finished};
use othello_sequence::http::{ApiState, router};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

#[tokio::test]
async fn synchronous_eight_by_eight_defaults_to_completion_without_a_budget() {
    let app = http_support::app();
    let input: Value = serde_json::from_str(include_str!("../../examples/sparse24.json")).unwrap();
    let mut bounded = input.clone();
    bounded["max_states"] = json!(1);
    let (_, limited) = call(&app, "POST", "/api/v1/solve", Some(bounded)).await;
    assert_eq!(limited["status"], "limit_reached");
    let (code, complete) = call(&app, "POST", "/api/v1/solve", Some(input)).await;
    assert_eq!(code, 200);
    assert_eq!(complete["status"], "found");
    assert_eq!(complete["counts"]["turns"], 24);
}

#[tokio::test]
async fn restarted_state_has_distinct_identifiers_and_shutdown_cancels_queued_work() {
    let a = ApiState::default();
    let b = ApiState::default();
    let _pa = a.searches.clone().acquire_owned().await.unwrap();
    let _pb = b.searches.clone().acquire_owned().await.unwrap();
    let app_a = router(a.clone(), vec![]);
    let app_b = router(b.clone(), vec![]);
    let input = json!({"N":4,"board":["nbnn","nbbn","nbwn","nnnn"]});
    let (_, first) = call(&app_a, "POST", "/api/v1/searches", Some(input.clone())).await;
    let (_, second) = call(&app_b, "POST", "/api/v1/searches", Some(input)).await;
    assert_ne!(first["id"], second["id"]);
    let old_path = format!("/api/v1/searches/{}", first["id"].as_str().unwrap());
    assert_eq!(call(&app_b, "GET", &old_path, None).await.0, 404);
    a.shutdown();
    b.shutdown();
    assert_eq!(
        finished(&app_a, first["id"].as_str().unwrap()).await["status"],
        "cancelled"
    );
    assert_eq!(
        finished(&app_b, second["id"].as_str().unwrap()).await["status"],
        "cancelled"
    );
}

#[tokio::test]
async fn admission_is_bounded_but_duplicates_still_attach_to_a_full_queue() {
    let state = ApiState::default();
    let _permit = state.searches.clone().acquire_owned().await.unwrap();
    let app = router(state, vec![]);
    let mut ids = Vec::new();
    let mut inputs = Vec::new();
    for square in [0, 1, 2, 3, 4, 7, 8, 11, 12] {
        let mut cells: Vec<_> = "nnnnnwbnnbwnnnnn".chars().collect();
        cells[square] = 'b';
        inputs.push(json!({"N":4,"board":cells.chunks(4).map(|r|r.iter().collect::<String>()).collect::<Vec<_>>()}));
    }
    for input in &inputs[..8] {
        let (code, view) = call(&app, "POST", "/api/v1/searches", Some(input.clone())).await;
        assert_eq!(code, 202);
        ids.push(view["id"].as_str().unwrap().to_owned());
    }
    assert_eq!(
        call(&app, "POST", "/api/v1/searches", Some(inputs[8].clone()))
            .await
            .0,
        429
    );
    let (code, same) = call(&app, "POST", "/api/v1/searches", Some(inputs[0].clone())).await;
    assert_eq!(code, 202);
    assert_eq!(same["id"], ids[0]);
    for id in ids {
        call(&app, "DELETE", &format!("/api/v1/searches/{id}"), None).await;
    }
}

#[tokio::test]
async fn active_native_search_reports_progress_cancels_and_releases_its_cpu_slot() {
    let app = http_support::app();
    let input = serde_json::from_str(include_str!("../../examples/quadrants.json")).unwrap();
    let (_, accepted) = call(&app, "POST", "/api/v1/searches", Some(input)).await;
    let id = accepted["id"].as_str().unwrap();
    let path = format!("/api/v1/searches/{id}");
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let (_, view) = call(&app, "GET", &path, None).await;
            if view["progress"]["stats"]["sat_conflicts"].as_u64().unwrap() > 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let start = Instant::now();
    call(&app, "DELETE", &path, None).await;
    let view = finished(&app, id).await;
    assert_eq!(view["status"], "cancelled");
    assert!(view["result"].is_null());
    assert!(start.elapsed() < Duration::from_secs(5));
    let (code, next) = call(
        &app,
        "POST",
        "/api/v1/solve",
        Some(json!({"N":4,"board":["nbnn","nbbn","nbwn","nnnn"]})),
    )
    .await;
    assert_eq!(code, 200);
    assert_eq!(next["status"], "found");
}

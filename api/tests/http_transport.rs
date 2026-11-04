use axum::{
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use othello_sequence::http::{ApiState, router};
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn health_responds_while_search_slot_is_busy() {
    let state = ApiState::default();
    let _permit = state.searches.clone().acquire_owned().await.unwrap();
    let app = router(state, vec![]);
    let health = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(health.status(), 200);
    let body = json!({"N": 4, "board": ["nbnn", "nbbn", "nbwn", "nnnn"]});
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/solve")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 429);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["error"]["code"],
        "busy"
    );
}

#[tokio::test]
async fn cors_allows_only_configured_origins() {
    let app = router(
        ApiState::default(),
        vec!["http://localhost:5173".parse().unwrap()],
    );
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/api/v1/solve")
                .header(header::ORIGIN, "http://localhost:5173")
                .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://localhost:5173"
    );
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .header(header::ORIGIN, "http://untrusted.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(
        !response
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );
}

#[tokio::test]
async fn malformed_and_oversized_json_return_structured_errors() {
    for (body, status) in [("{broken".to_string(), 400), ("x".repeat(65537), 413)] {
        let app = router(ApiState::default(), vec![]);
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/solve")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), status);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap()["error"]["code"],
            "invalid_request"
        );
    }
}

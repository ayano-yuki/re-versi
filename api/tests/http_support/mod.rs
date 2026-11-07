use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

pub mod jobs;
pub mod solution;

use othello_sequence::http::{ApiState, router};

pub fn app() -> Router {
    router(
        ApiState::default(),
        vec!["http://localhost:5173".parse().unwrap()],
    )
}

pub async fn solve(app: Router, body: Value) -> (u16, Value) {
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/solve")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

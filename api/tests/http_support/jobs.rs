#![allow(dead_code)]
use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use std::time::Duration;
use tower::ServiceExt;

pub async fn call(app: &Router, method: &str, path: &str, body: Option<Value>) -> (u16, Value) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.map_or_else(String::new, |b| b.to_string())))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

pub async fn finished(app: &Router, id: &str) -> Value {
    tokio::time::timeout(Duration::from_secs(40), async {
        loop {
            let (code, view) = call(app, "GET", &format!("/api/v1/searches/{id}"), None).await;
            assert_eq!(code, 200);
            if !matches!(view["status"].as_str(), Some("queued" | "running")) {
                return view;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("test search must finish")
}

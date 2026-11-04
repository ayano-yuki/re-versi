mod error;
mod request;
mod response;
mod routes;
mod service;
mod steps;

use std::sync::Arc;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, Method, header},
    routing::{get, post},
};
use tokio::sync::Semaphore;
use tower_http::cors::CorsLayer;

pub use error::ApiError;

pub const MAX_SIZE: usize = 100;
pub const MAX_STATES: usize = 500_000;

#[derive(Clone)]
pub struct ApiState {
    pub searches: Arc<Semaphore>,
}

impl Default for ApiState {
    fn default() -> Self {
        Self {
            searches: Arc::new(Semaphore::new(1)),
        }
    }
}

pub fn router(state: ApiState, origins: Vec<HeaderValue>) -> Router {
    Router::new()
        .route("/api/health", get(routes::health))
        .route("/api/v1/solve", post(routes::solve))
        .fallback(|| async { ApiError::new(404, "not_found", "APIが見つかりません") })
        .method_not_allowed_fallback(|| async {
            ApiError::new(405, "method_not_allowed", "HTTPメソッドを確認してください")
        })
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(
            CorsLayer::new()
                .allow_origin(origins)
                .allow_methods([Method::GET, Method::POST])
                .allow_headers([header::CONTENT_TYPE]),
        )
        .with_state(state)
}

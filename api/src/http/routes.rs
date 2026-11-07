use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
};
use serde_json::{Value, json};

use super::{
    ApiError, ApiState, MAX_SIZE, MAX_STATES, request::SolveRequest, response::SolveResponse,
};

pub(super) async fn health() -> Json<Value> {
    Json(
        json!({"status": "ok", "service": "othello-api", "version": env!("CARGO_PKG_VERSION"),
        "limits": {"max_board_size": MAX_SIZE, "max_states": MAX_STATES, "complete_max_board_size": MAX_SIZE}}),
    )
}

pub(super) async fn solve(
    State(state): State<ApiState>,
    payload: Result<Json<SolveRequest>, JsonRejection>,
) -> Result<Json<SolveResponse>, ApiError> {
    let Json(request) = payload.map_err(|error| {
        ApiError::new(
            error.status().as_u16(),
            "invalid_request",
            format!("JSON入力を確認してください: {}", error.body_text()),
        )
    })?;
    let target = request.validate()?;
    match request.bounded_limit() {
        Some(limit) => state.jobs.bounded(state.searches, target, limit).await,
        None => state.jobs.wait_complete(state.searches, target).await,
    }
    .map(Json)
}

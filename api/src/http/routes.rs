use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
};
use serde_json::{Value, json};

use super::{
    ApiError, ApiState, MAX_SIZE, MAX_STATES, request::SolveRequest, response::SolveResponse,
    service,
};

pub(super) async fn health() -> Json<Value> {
    Json(
        json!({"status": "ok", "service": "othello-api", "version": env!("CARGO_PKG_VERSION"),
        "limits": {"max_board_size": MAX_SIZE, "max_states": MAX_STATES}}),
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
    let permit = state.searches.try_acquire_owned().map_err(|_| {
        ApiError::new(
            429,
            "busy",
            "別の探索を実行中です。完了してから再試行してください",
        )
    })?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        service::solve(target, request.max_states)
    })
    .await
    .map_err(|_| ApiError::new(500, "internal_error", "探索処理でエラーが発生しました"))?
    .map(Json)
}

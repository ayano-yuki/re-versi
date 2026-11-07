use super::view::JobView;
use crate::http::{ApiError, ApiState, request::SolveRequest};
use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::http) struct CompleteRequest {
    #[serde(rename = "N")]
    size: usize,
    board: Vec<String>,
}

pub(in crate::http) async fn submit(
    State(state): State<ApiState>,
    payload: Result<Json<CompleteRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<JobView>), ApiError> {
    let Json(request) = payload
        .map_err(|e| ApiError::new(e.status().as_u16(), "invalid_request", e.body_text()))?;
    let target = SolveRequest {
        size: request.size,
        board: request.board,
        max_states: None,
    }
    .validate()?;
    let view = state.jobs.complete(state.searches, target)?;
    let status = if view.status == "completed" {
        StatusCode::OK
    } else {
        StatusCode::ACCEPTED
    };
    Ok((status, Json(view)))
}

pub(in crate::http) async fn status(
    State(state): State<ApiState>,
    Path(id): Path<String>,
) -> Result<Json<JobView>, ApiError> {
    let job = state
        .jobs
        .registry
        .lock()
        .expect("registry lock")
        .get(&id)?;
    Ok(Json(job.view(false)))
}

pub(in crate::http) async fn cancel(
    State(state): State<ApiState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<JobView>), ApiError> {
    let job = state
        .jobs
        .registry
        .lock()
        .expect("registry lock")
        .get(&id)?;
    job.cancel();
    Ok((StatusCode::ACCEPTED, Json(job.view(false))))
}

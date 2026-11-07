use crate::http::response::{SolveResponse, Stats};
use serde::Serialize;

#[derive(Serialize)]
pub(in crate::http) struct JobView {
    pub id: String,
    pub status: &'static str,
    pub reused: bool,
    pub progress: ProgressView,
    pub result: Option<SolveResponse>,
    pub error: Option<String>,
}

#[derive(Serialize)]
pub(in crate::http) struct ProgressView {
    pub phase: &'static str,
    pub horizon: usize,
    pub stats: Stats,
}

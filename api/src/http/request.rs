use serde::Deserialize;

use super::{ApiError, MAX_SIZE, MAX_STATES};
use crate::Board;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SolveRequest {
    #[serde(rename = "N")]
    pub size: usize,
    pub board: Vec<String>,
    #[serde(default)]
    pub max_states: Option<usize>,
}

impl SolveRequest {
    pub fn validate(&self) -> Result<Board, ApiError> {
        if self.size < 4 || self.size > MAX_SIZE || !self.size.is_multiple_of(2) {
            return Err(ApiError::invalid(format!(
                "Nは4〜{MAX_SIZE}の偶数にしてください"
            )));
        }
        if self
            .max_states
            .is_some_and(|limit| limit == 0 || limit > MAX_STATES)
        {
            return Err(ApiError::invalid(format!(
                "max_statesは1〜{MAX_STATES}で指定してください"
            )));
        }
        if self.board.len() != self.size {
            return Err(ApiError::invalid(format!("盤面は{}行必要です", self.size)));
        }
        for (row, text) in self.board.iter().enumerate() {
            if text.chars().count() != self.size {
                return Err(ApiError::invalid(format!(
                    "{}行目は{}マス必要です",
                    row + 1,
                    self.size
                )));
            }
        }
        Board::parse(self.size, &self.board.concat())
            .map_err(|error| ApiError::invalid(error.to_string()))
    }

    pub fn bounded_limit(&self) -> Option<usize> {
        self.max_states
            .or_else(|| (self.size > 8).then_some(100_000))
    }
}

use serde::Deserialize;

use crate::domain::{Board, InputError};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonBoardInput {
    #[serde(rename = "N")]
    size: usize,
    board: Vec<String>,
}

// Keep the existing facade while containing serde in the input adapter.
impl Board {
    /// Read `{"N": 4, "board": ["nbnn", "nbbn", "nbwn", "nnnn"]}`.
    /// The board must contain exactly N rows of exactly N cells each.
    pub fn from_json(input: &str) -> Result<Self, InputError> {
        let input: JsonBoardInput = serde_json::from_str(input)
            .map_err(|error| InputError(format!("JSON入力が不正です: {error}")))?;
        if input.board.len() != input.size {
            return Err(InputError(format!(
                "盤面は {} 行必要です（入力は {} 行）",
                input.size,
                input.board.len()
            )));
        }
        for (row, text) in input.board.iter().enumerate() {
            let width = text.chars().count();
            if width != input.size {
                return Err(InputError(format!(
                    "{} 行目は {} マス必要です（入力は {width} マス）",
                    row + 1,
                    input.size
                )));
            }
        }
        Self::parse(input.size, &input.board.concat())
    }
}

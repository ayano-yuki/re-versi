use serde::Serialize;

use super::ApiError;
use crate::{Action, GameState, Player};

#[derive(Clone, Serialize)]
pub(super) struct Step {
    player: &'static str,
    #[serde(flatten)]
    action: StepAction,
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum StepAction {
    Place {
        row: usize,
        col: usize,
        flipped: Vec<[usize; 2]>,
    },
    Pass,
}

pub(super) fn build(size: usize, actions: &[Action]) -> Result<Vec<Step>, ApiError> {
    let mut state = GameState::initial(size).map_err(internal)?;
    let mut steps = Vec::with_capacity(actions.len());
    for &action in actions {
        let player = match state.next_player() {
            Player::Black => "b",
            Player::White => "w",
        };
        let dto = match action {
            Action::Pass => StepAction::Pass,
            Action::Place { row, col } => {
                let flipped = state
                    .board()
                    .flips(state.next_player(), row * size + col)
                    .into_iter()
                    .map(|index| [index / size, index % size])
                    .collect();
                StepAction::Place { row, col, flipped }
            }
        };
        state = state.apply(action).map_err(internal)?;
        steps.push(Step {
            player,
            action: dto,
        });
    }
    Ok(steps)
}

fn internal(error: impl std::fmt::Display) -> ApiError {
    ApiError::new(500, "internal_error", error.to_string())
}

#![allow(dead_code)]

use super::{app, solve};
use othello_sequence::{Action, Board, GameState};
use serde_json::{Value, json};

/// Check the HTTP contract and independently replay every action and flip delta.
pub async fn assert_found(input: &str, counts: [usize; 3], budget: usize) -> Value {
    let target = Board::from_json(input).unwrap();
    let mut request: Value = serde_json::from_str(input).unwrap();
    request["max_states"] = json!(budget);
    let (status, response) = solve(app(), request).await;
    assert_eq!(status, 200);
    assert_eq!(response["status"], "found");
    assert_eq!(response["N"], target.size());
    let [turns, placements, passes] = counts;
    assert_eq!(
        response["counts"],
        json!({"turns": turns, "placements": placements, "passes": passes})
    );
    let initial = json!({"N": target.size(), "board": response["initial_board"]});
    let initial = Board::from_json(&initial.to_string()).unwrap();
    let mut state = GameState::initial(target.size()).unwrap();
    assert_eq!(state.board(), &initial);
    let steps = response["steps"].as_array().unwrap();
    assert_eq!(steps.len(), turns);
    let mut actual_passes = 0;
    for step in steps {
        assert_eq!(
            step["player"],
            state
                .next_player()
                .symbol()
                .to_ascii_lowercase()
                .to_string()
        );
        let action = match step["kind"].as_str().unwrap() {
            "pass" => {
                actual_passes += 1;
                Action::Pass
            }
            "place" => Action::Place {
                row: step["row"].as_u64().unwrap() as usize,
                col: step["col"].as_u64().unwrap() as usize,
            },
            other => panic!("unexpected action: {other}"),
        };
        let next = state.apply(action).unwrap();
        if action == Action::Pass {
            assert!(step.get("flipped").is_none());
        } else {
            assert_flips(step, &state, &next);
        }
        state = next;
    }
    assert_eq!(actual_passes, passes);
    assert_eq!(steps.len() - actual_passes, placements);
    assert_eq!(state.board(), &target);
    let stats = &response["stats"];
    let work = stats["stored_states"].as_u64().unwrap() + stats["sat_conflicts"].as_u64().unwrap();
    assert_eq!(stats["work_units"], work);
    assert!(work <= budget as u64);
    response
}

fn assert_flips(step: &Value, before: &GameState, after: &GameState) {
    let size = before.board().size();
    let expected: Vec<_> = (0..size)
        .flat_map(|row| (0..size).map(move |col| [row, col]))
        .filter(|&[r, c]| {
            before.board().cell(r, c).flatten().is_some()
                && before.board().cell(r, c) != after.board().cell(r, c)
        })
        .collect();
    let mut actual: Vec<_> = step["flipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            [
                p[0].as_u64().unwrap() as usize,
                p[1].as_u64().unwrap() as usize,
            ]
        })
        .collect();
    actual.sort_unstable();
    assert_eq!(actual, expected);
}

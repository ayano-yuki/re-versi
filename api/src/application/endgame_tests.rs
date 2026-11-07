use super::endgame::Endgame;
use crate::domain::{Action, Board, GameState, Player};
use std::collections::{HashSet, VecDeque};

#[test]
fn last_placement_bound_preserves_all_small_board_paths() {
    let start = GameState::initial(4).unwrap();
    let mut seen = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((state, turns)) = queue.pop_front() {
        if turns == 7 {
            continue;
        }
        for action in state.legal_actions() {
            let next = state.apply(action).unwrap();
            if let Action::Place { row, col } = action {
                let endgame = Endgame::from_board(next.board());
                let mover = next.board().cell(row, col).flatten().unwrap();
                assert_ne!(endgame.last_squares(mover) & (1 << (row * 4 + col)), 0);
                let placements = next.board().occupied_count() - 4;
                assert!(endgame.minimum_passes(placements) <= turns + 1 - placements);
            }
            if seen.insert(next.clone()) {
                queue.push_back((next, turns + 1));
            }
        }
    }
}

#[test]
fn islands_cannot_end_with_white_and_initial_centers_are_never_placements() {
    let board = Board::from_json(include_str!("../../../examples/white_islands.json")).unwrap();
    let endgame = Endgame::from_board(&board);
    assert_eq!(endgame.last_squares(Player::White), 0);
    assert_ne!(endgame.last_squares(Player::Black), 0);
    assert_eq!(endgame.minimum_passes(60), 1);
    let center = (1 << 27) | (1 << 28) | (1 << 35) | (1 << 36);
    for color in [Player::Black, Player::White] {
        assert_eq!(endgame.last_squares(color) & center, 0);
    }
}

#[test]
fn checkerboard_has_three_disc_runs_but_no_possible_last_placement() {
    let board = Board::from_json(include_str!(
        "../../../examples/unreachable_checkerboard.json"
    ))
    .unwrap();
    let endgame = Endgame::from_board(&board);
    for player in [Player::Black, Player::White] {
        assert_eq!(endgame.last_squares(player), 0);
    }
}

#[test]
fn last_placement_proofs_preserve_complete_eight_by_eight_histories() {
    let mut random = 91_u64;
    for _ in 0..32 {
        let mut state = GameState::initial(8).unwrap();
        loop {
            let legal = state.legal_actions();
            if legal.is_empty() {
                break;
            }
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            let action = legal[(random >> 32) as usize % legal.len()];
            state = state.apply(action).unwrap();
            if let Action::Place { row, col } = action {
                let mover = state.board().cell(row, col).flatten().unwrap();
                let endgame = Endgame::from_board(state.board());
                assert_ne!(endgame.last_squares(mover) & (1 << (row * 8 + col)), 0);
            }
        }
    }
}

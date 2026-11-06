use std::collections::{HashSet, VecDeque};

use super::{geometry::Geometry, position::Position, stability::Stability};
use crate::domain::{GameState, Player};

#[test]
fn stable_discs_survive_every_legal_successor_in_small_board_enumeration() {
    let geometry = Geometry::new(4);
    let stability = Stability::new(&geometry);
    let initial = GameState::initial(4).unwrap();
    let mut seen = HashSet::from([initial.clone()]);
    let mut queue = VecDeque::from([(initial, 0)]);
    while let Some((state, depth)) = queue.pop_front() {
        let position = Position::from_board(state.board());
        let full = stability.full_axes(position.occupied());
        let proven =
            [position.black, position.white].map(|color| stability.stable(color, &full, &geometry));
        for action in state.legal_actions() {
            let next = state.apply(action).unwrap();
            let after = Position::from_board(next.board());
            let next_full = stability.full_axes(after.occupied());
            for (index, color) in [after.black, after.white].into_iter().enumerate() {
                assert_eq!(proven[index] & color, proven[index]);
                let next_stable = stability.stable(color, &next_full, &geometry);
                assert_eq!(proven[index] & next_stable, proven[index]);
            }
            if depth < 8 && seen.insert(next.clone()) {
                queue.push_back((next, depth + 1));
            }
        }
    }
    assert!(seen.len() > 1_000);
}

#[test]
fn proven_discs_never_change_color_during_larger_random_games() {
    let mut random = 73_u64;
    for size in [6, 8] {
        let geometry = Geometry::new(size);
        let stability = Stability::new(&geometry);
        for _ in 0..32 {
            let mut state = GameState::initial(size).unwrap();
            let mut proven = [0_u64; 2];
            loop {
                let position = Position::from_board(state.board());
                let full = stability.full_axes(position.occupied());
                for (index, player) in [Player::Black, Player::White].into_iter().enumerate() {
                    let (color, _) = position.relative(player);
                    assert_eq!(color & proven[index], proven[index]);
                    proven[index] |= stability.stable(color, &full, &geometry);
                }
                let actions = state.legal_actions();
                if actions.is_empty() {
                    break;
                }
                random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                state = state
                    .apply(actions[(random >> 32) as usize % actions.len()])
                    .unwrap();
            }
        }
    }
}

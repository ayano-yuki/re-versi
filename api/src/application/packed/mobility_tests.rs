use super::{geometry::Geometry, mobility::Mobility, position::Position};
use crate::domain::{Action, Board, GameState, Player};

#[test]
fn filtering_away_legal_placements_cannot_allow_a_pass() {
    let board = Board::initial(4).unwrap();
    let geometry = Geometry::new(4);
    let mobility = Mobility::new(Position::from_board(&board), &geometry);
    // Only white's four initial legal squares are permitted by this target.
    let target = (1 << 2) | (1 << 7) | (1 << 8) | (1 << 13);
    assert!(!mobility.can_continue(Player::Black, target, 1));
    assert!(mobility.can_continue(Player::White, target, 0));
}

#[test]
fn forced_pass_requires_budget_and_a_permitted_opponent_reply() {
    let geometry = Geometry::new(4);
    let board = Board::parse(4, "BW..\n....\n....\n....").unwrap();
    let mobility = Mobility::new(Position::from_board(&board), &geometry);
    assert!(!mobility.can_continue(Player::White, 1 << 2, 0));
    assert!(mobility.can_continue(Player::White, 1 << 2, 1));
    assert!(!mobility.can_continue(Player::White, 1 << 3, 1));
    let terminal = Board::parse(4, "B...\n....\n....\n....").unwrap();
    let mobility = Mobility::new(Position::from_board(&terminal), &geometry);
    for player in [Player::Black, Player::White] {
        assert!(!mobility.can_continue(player, geometry.mask(), 1));
    }
}

#[test]
fn continuation_check_preserves_independently_played_paths_and_passes() {
    let mut random = 73_u64;
    let mut checked_passes = 0;
    for size in [4, 6, 8] {
        let geometry = Geometry::new(size);
        for _ in 0..16 {
            let mut states = vec![GameState::initial(size).unwrap()];
            let mut actions = Vec::new();
            loop {
                let state = states.last().unwrap();
                let legal = state.legal_actions();
                if legal.is_empty() {
                    break;
                }
                random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                let action = legal[(random >> 32) as usize % legal.len()];
                states.push(state.apply(action).unwrap());
                actions.push(action);
            }
            let target = Position::from_board(states.last().unwrap().board()).occupied();
            let mut passes = 0;
            for (index, action) in actions.iter().enumerate().rev() {
                if *action == Action::Pass {
                    passes += 1;
                    checked_passes += 1;
                }
                let state = &states[index];
                let mobility = Mobility::new(Position::from_board(state.board()), &geometry);
                assert!(mobility.can_continue(state.next_player(), target, passes));
            }
        }
    }
    assert!(checked_passes > 8);
}

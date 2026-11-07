use super::target::Target;
use super::{geometry::Geometry, position::Position, relaxation::Relaxed};
use crate::domain::{Board, GameState, Player};
use std::collections::{HashSet, VecDeque};

#[test]
fn relaxed_colors_and_fixed_points_preserve_all_small_legal_histories() {
    let initial = GameState::initial(4).unwrap();
    let full = Board::parse(4, &"b".repeat(16)).unwrap();
    let layers = Relaxed::layers(initial.board(), &full, 7);
    let geometry = Geometry::new(4);
    let start = Relaxed::new(Position::from_board(initial.board()));
    let mut seen = HashSet::from([initial.clone()]);
    let mut queue = VecDeque::from([(initial, 0)]);
    let mut count = 0;
    while let Some((state, depth)) = queue.pop_front() {
        let actual = Relaxed::new(Position::from_board(state.board()));
        assert!(
            layers[depth].contains(actual),
            "depth {depth}: {}",
            state.board()
        );
        assert!(start.can_reach(actual, &geometry), "{}", state.board());
        count += 1;
        if depth == 7 {
            continue;
        }
        for action in state.legal_actions() {
            let next = state.apply(action).unwrap();
            if seen.insert(next.clone()) {
                queue.push_back((next, depth + 1));
            }
        }
    }
    assert!(count > 1000);
}

#[test]
fn overlapping_may_colors_still_include_all_capture_effects() {
    let geometry = Geometry::new(8);
    for direction in 0..8 {
        let placed = 1 << 27;
        let first = geometry.shift(placed, direction);
        let second = geometry.shift(first, direction);
        let anchor = geometry.shift(second, direction);
        let facts = Relaxed {
            black: anchor | first,
            white: first | second | anchor,
        };
        let next = facts.advance(Player::Black, placed, &geometry);
        assert_eq!(
            next.black & (placed | first | second),
            placed | first | second
        );
    }
}

#[test]
fn finite_turn_bounds_preserve_suffixes_of_independent_legal_histories() {
    let start = GameState::initial(4).unwrap();
    let mut seen = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([(start.clone(), vec![start])]);
    let geometry = Geometry::new(4);
    let mut checked = 0;
    while let Some((state, history)) = queue.pop_front() {
        if checked % 31 == 0 {
            let target = Target::new(Position::from_board(state.board()), &geometry);
            for (t, prefix) in history.iter().enumerate() {
                let player = if t % 2 == 0 {
                    Player::Black
                } else {
                    Player::White
                };
                assert!(target.can_finish(
                    Position::from_board(prefix.board()),
                    player,
                    history.len() - t - 1,
                    &geometry,
                ));
            }
        }
        checked += 1;
        if history.len() == 8 {
            continue;
        }
        for action in state.legal_actions() {
            let next = state.apply(action).unwrap();
            if seen.insert(next.clone()) {
                let mut path = history.clone();
                path.push(next.clone());
                queue.push_back((next, path));
            }
        }
    }
    assert!(checked > 1000);
}

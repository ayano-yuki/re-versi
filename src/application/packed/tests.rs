use super::candidates::Candidates;
use super::{geometry::Geometry, position::Position, target::Target};
use crate::domain::{Board, GameState, Player};

#[test]
fn packed_moves_and_flips_match_array_rules_on_random_boards() {
    let mut random = 73_u64;
    for size in [4, 6, 8] {
        let geometry = Geometry::new(size);
        for _ in 0..128 {
            let text: String = (0..size * size)
                .map(|_| {
                    random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                    ['n', 'b', 'w'][(random >> 32) as usize % 3]
                })
                .collect();
            let board = Board::parse(size, &text).unwrap();
            let position = Position::from_board(&board);
            for player in [Player::Black, Player::White] {
                let (own, opponent) = position.relative(player);
                let mut expected_moves = 0;
                for index in 0..size * size {
                    if board.cells()[index].is_some() {
                        continue;
                    }
                    let flips = board.flips(player, index);
                    let expected = flips.iter().fold(0, |bits, &cell| bits | (1 << cell));
                    assert_eq!(geometry.flips(own, opponent, 1 << index), expected);
                    if !flips.is_empty() {
                        expected_moves |= 1 << index;
                    }
                }
                assert_eq!(geometry.legal_moves(own, opponent), expected_moves);
            }
        }
    }
}

#[test]
fn target_pruning_never_creates_a_pass() {
    let state = GameState::initial(4).unwrap();
    let geometry = Geometry::new(4);
    let target = Board::parse(4, "B...\n.WB.\n.BW.\n....").unwrap();
    let target = Target::new(Position::from_board(&target), &geometry);
    let candidates = Candidates::generate(
        &geometry,
        Position::from_board(state.board()),
        Player::Black,
        &target,
    );
    assert!(candidates.as_slice().is_empty());
}

#[test]
fn immutable_squares_include_corners_but_not_flippable_edges() {
    let geometry = Geometry::new(8);
    let immutable = geometry.immutable_squares(u64::MAX);
    assert_eq!(immutable, (1 << 0) | (1 << 7) | (1 << 56) | (1 << 63));
    let isolated = (1 << 18) | (1 << 27);
    assert_eq!(geometry.immutable_squares(isolated), isolated);
}

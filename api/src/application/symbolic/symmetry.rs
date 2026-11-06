use crate::domain::{Action, Board, GameState};

/// Fix a first move only if every permitted first move belongs to its orbit
/// under color-preserving symmetries of BOTH the initial and target boards.
pub(super) fn first_square(initial: &Board, target: &Board) -> Option<usize> {
    let size = target.size();
    let allowed: Vec<_> = GameState::initial(size)
        .ok()?
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Place { row, col } if target.cells()[row * size + col].is_some() => {
                Some(row * size + col)
            }
            _ => None,
        })
        .collect();
    let &leader = allowed.first()?;
    let mut orbit = Vec::new();
    for symmetry in 0..4 {
        let transform = |s: usize| {
            let (row, col) = (s / size, s % size);
            match symmetry {
                0 => s,
                1 => (size - row - 1) * size + size - col - 1,
                2 => col * size + row,
                _ => (size - col - 1) * size + size - row - 1,
            }
        };
        if [initial, target]
            .iter()
            .all(|board| (0..size * size).all(|s| board.cells()[s] == board.cells()[transform(s)]))
        {
            orbit.push(transform(leader));
        }
    }
    allowed.iter().all(|s| orbit.contains(s)).then_some(leader)
}

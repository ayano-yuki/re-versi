use super::{
    layout::{Layout, NONE},
    position::Position,
};

pub(super) fn collect(
    cells: &[u8],
    layout: &Layout,
    index: usize,
    own: u8,
    flips: &mut Vec<usize>,
) {
    flips.clear();
    if cells[index] != 0 {
        return;
    }
    for direction in 0..8 {
        let start = flips.len();
        let mut cursor = layout.neighbors[index][direction];
        while cursor != NONE && cells[cursor] == 3 - own {
            flips.push(cursor);
            cursor = layout.neighbors[cursor][direction];
        }
        if cursor == NONE || cells[cursor] != own {
            flips.truncate(start);
        }
    }
}

pub(super) fn can_move(
    position: &Position,
    layout: &Layout,
    own: u8,
    scratch: &mut Vec<usize>,
) -> bool {
    position.frontier.indices().iter().any(|&index| {
        collect(&position.cells, layout, index, own, scratch);
        !scratch.is_empty()
    })
}

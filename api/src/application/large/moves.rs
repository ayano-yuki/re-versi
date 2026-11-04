use super::{
    capture::{can_move, collect},
    layout::{Layout, NONE},
    position::Position,
};

pub(super) fn generate(position: &Position, layout: &Layout, own: u8) -> Vec<usize> {
    let mut scratch = Vec::new();
    let mut candidates = Vec::new();
    let mut has_legal = false;
    for &index in position.frontier.indices() {
        if layout.goal[index] == 0 {
            continue;
        }
        collect(&position.cells, layout, index, own, &mut scratch);
        if scratch.is_empty() {
            continue;
        }
        has_legal = true;
        if layout.immutable[index] && layout.goal[index] != own {
            continue;
        }
        let mut delta = -isize::from(layout.goal[index] == own);
        let mut compatible = true;
        for &flipped in &scratch {
            let matches = layout.goal[flipped] == own;
            if layout.immutable[flipped] && !matches {
                compatible = false;
                break;
            }
            delta += if matches { -1 } else { 1 };
        }
        if !compatible {
            continue;
        }
        if position.occupied + 1 == layout.targets.len()
            && position.mismatches.checked_add_signed(delta) != Some(0)
        {
            continue;
        }
        candidates.push((delta, index));
    }
    if candidates.is_empty()
        && !has_legal
        && !can_move(position, layout, own, &mut scratch)
        && can_move(position, layout, 3 - own, &mut scratch)
    {
        return vec![NONE];
    }
    candidates.sort_unstable();
    candidates.into_iter().map(|(_, index)| index).collect()
}

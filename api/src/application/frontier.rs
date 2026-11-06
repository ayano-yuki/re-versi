use crate::domain::{Action, Board};

/// A reachable intermediate board together with its complete legal prefix.
#[derive(Clone)]
pub(super) struct Prefix {
    pub board: Board,
    pub actions: Vec<Action>,
}

/// A single formula uses prefixes with identical turn and placement counts.
pub(super) fn cohort(prefixes: &[Prefix]) -> Vec<Prefix> {
    let Some(first) = prefixes.first() else {
        return Vec::new();
    };
    let depth = first.actions.len();
    let mut counts = std::collections::BTreeMap::new();
    for p in prefixes.iter().filter(|p| p.actions.len() == depth) {
        *counts.entry(p.board.occupied_count()).or_insert(0) += 1;
    }
    let Some((&stones, _)) = counts.iter().max_by_key(|&(_, count)| count) else {
        return Vec::new();
    };
    prefixes
        .iter()
        .filter(|p| p.actions.len() == depth && p.board.occupied_count() == stones)
        .cloned()
        .collect()
}

use crate::domain::Player;

use super::{
    layout::{Layout, color},
    moves,
    position::Position,
    transition::Undo,
};

pub(super) struct Frame {
    pub player: Player,
    pub remaining: usize,
    pub incoming: Option<Undo>,
    pub candidates: Vec<usize>,
    pub cursor: usize,
    pub cutoff: bool,
}

impl Frame {
    pub fn new(
        player: Player,
        remaining: usize,
        incoming: Option<Undo>,
        position: &Position,
        layout: &Layout,
    ) -> Self {
        Self {
            player,
            remaining,
            incoming,
            candidates: moves::generate(position, layout, color(player)),
            cursor: 0,
            cutoff: false,
        }
    }
}

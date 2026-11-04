use crate::domain::{Board, Player};

/// Two allocation-free bitboards. Turn is encoded by the search cost's parity.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) struct Position {
    pub black: u64,
    pub white: u64,
}

impl Position {
    pub fn from_board(board: &Board) -> Self {
        let mut position = Self::default();
        for (index, cell) in board.cells().iter().enumerate() {
            match cell {
                Some(Player::Black) => position.black |= 1 << index,
                Some(Player::White) => position.white |= 1 << index,
                None => {}
            }
        }
        position
    }

    pub fn occupied(self) -> u64 {
        self.black | self.white
    }

    pub fn relative(self, player: Player) -> (u64, u64) {
        match player {
            Player::Black => (self.black, self.white),
            Player::White => (self.white, self.black),
        }
    }

    pub fn play(self, player: Player, square: u64, flips: u64) -> Self {
        match player {
            Player::Black => Self {
                black: self.black | square | flips,
                white: self.white & !flips,
            },
            Player::White => Self {
                black: self.black & !flips,
                white: self.white | square | flips,
            },
        }
    }
}

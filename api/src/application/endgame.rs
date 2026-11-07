use crate::domain::{Board, Player};

/// Necessary last-placement conditions for the bitboard/SAT backends (N <= 8).
pub(super) struct Endgame {
    last: [u64; 2],
}

impl Endgame {
    pub fn from_board(board: &Board) -> Self {
        let mut colors = [0, 0];
        for (s, cell) in board.cells().iter().enumerate() {
            if let Some(player) = cell {
                colors[usize::from(*player == Player::White)] |= 1_u64 << s;
            }
        }
        Self::from_bits(board.size(), colors[0], colors[1])
    }

    pub fn from_bits(size: usize, black: u64, white: u64) -> Self {
        assert!(size <= 8);
        let mut last = [0, 0];
        let layout = super::packed::Geometry::new(size);
        for (color, own) in [black, white].into_iter().enumerate() {
            let opponent = if color == 0 { white } else { black };
            for s in 0..size * size {
                let (row, col) = (s / size, s % size);
                if (size / 2 - 1..=size / 2).contains(&row)
                    && (size / 2 - 1..=size / 2).contains(&col)
                {
                    continue; // The four initial discs cannot be placed again.
                }
                if own & (1 << s) == 0 {
                    continue;
                }
                // Every capturable ray must already have been flipped. Leaving
                // an opponent ray bracketed by this new disc is impossible.
                if layout.flips(own, opponent, 1 << s) != 0 {
                    continue;
                }
                for (dr, dc) in [
                    (0, 1),
                    (0, -1),
                    (1, 0),
                    (-1, 0),
                    (1, 1),
                    (-1, -1),
                    (1, -1),
                    (-1, 1),
                ] {
                    let run = (1..=2).all(|distance| {
                        let r = row.checked_add_signed(dr * distance);
                        let c = col.checked_add_signed(dc * distance);
                        match (r, c) {
                            (Some(r), Some(c)) if r < size && c < size => {
                                own & (1 << (r * size + c)) != 0
                            }
                            _ => false,
                        }
                    });
                    if run {
                        last[color] |= 1 << s;
                        break;
                    }
                }
            }
        }
        Self { last }
    }

    pub fn last_squares(&self, player: Player) -> u64 {
        self.last[usize::from(player == Player::White)]
    }

    pub fn minimum_passes(&self, placements: usize) -> usize {
        // With no passes, Black makes odd-numbered placements, White even ones.
        let mover = if placements % 2 == 1 {
            Player::Black
        } else {
            Player::White
        };
        usize::from(self.last_squares(mover) == 0)
    }
}

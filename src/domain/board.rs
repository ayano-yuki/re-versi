use std::fmt;

use super::{InputError, Player};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Board {
    size: usize,
    pub(super) cells: Vec<Option<Player>>,
}

impl Board {
    /// `n`/`.` is empty, `b`/`B` is black, and `w`/`W` is white.
    /// Whitespace is ignored. Standard initialization requires even N >= 4.
    pub fn parse(size: usize, text: &str) -> Result<Self, InputError> {
        let expected = Self::area(size)?;
        let cells: Vec<_> = text
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| match c {
                '.' | 'n' | 'N' => Ok(None),
                'B' | 'b' => Ok(Some(Player::Black)),
                'W' | 'w' => Ok(Some(Player::White)),
                _ => Err(InputError(format!("使えない盤面文字です: {c}"))),
            })
            .collect::<Result<_, _>>()?;
        if cells.len() != expected {
            return Err(InputError(format!(
                "盤面は {expected} マス必要です（入力は {} マス）",
                cells.len()
            )));
        }
        Ok(Self { size, cells })
    }

    pub fn initial(size: usize) -> Result<Self, InputError> {
        let mut board = Self {
            size,
            cells: vec![None; Self::area(size)?],
        };
        let a = size / 2 - 1;
        let b = size / 2;
        board.cells[a * size + a] = Some(Player::White);
        board.cells[b * size + b] = Some(Player::White);
        board.cells[a * size + b] = Some(Player::Black);
        board.cells[b * size + a] = Some(Player::Black);
        Ok(board)
    }

    fn area(size: usize) -> Result<usize, InputError> {
        if size < 4 || !size.is_multiple_of(2) {
            return Err(InputError("N は4以上の偶数にしてください".into()));
        }
        size.checked_mul(size)
            .ok_or_else(|| InputError("N が大きすぎます".into()))
    }

    pub fn size(&self) -> usize {
        self.size
    }

    /// Coordinates in the library API are zero-based.
    pub fn cell(&self, row: usize, col: usize) -> Option<Option<Player>> {
        if row < self.size && col < self.size {
            Some(self.cells[row * self.size + col])
        } else {
            None
        }
    }

    pub fn occupied_count(&self) -> usize {
        self.cells.iter().filter(|cell| cell.is_some()).count()
    }

    pub(crate) fn cells(&self) -> &[Option<Player>] {
        &self.cells
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (row_index, row) in self.cells.chunks(self.size).enumerate() {
            if row_index > 0 {
                writeln!(f)?;
            }
            for cell in row {
                write!(f, "{}", cell.map_or('.', Player::symbol))?;
            }
        }
        Ok(())
    }
}

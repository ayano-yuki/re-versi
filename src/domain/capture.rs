use super::{Board, Player};

impl Board {
    pub(crate) fn flips(&self, player: Player, index: usize) -> Vec<usize> {
        if self.cells[index].is_some() {
            return Vec::new();
        }
        let mut result = Vec::new();
        let row = index / self.size();
        let col = index % self.size();
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let start = result.len();
                let (mut r, mut c) = (row, col);
                let mut bracketed = false;
                while let (Some(nr), Some(nc)) =
                    (r.checked_add_signed(dr), c.checked_add_signed(dc))
                {
                    if nr >= self.size() || nc >= self.size() {
                        break;
                    }
                    let next = nr * self.size() + nc;
                    match self.cells[next] {
                        Some(p) if p == player.opponent() => result.push(next),
                        Some(_) => {
                            bracketed = true;
                            break;
                        }
                        None => break,
                    }
                    (r, c) = (nr, nc);
                }
                if !bracketed {
                    result.truncate(start);
                }
            }
        }
        result
    }

    pub(crate) fn placements(&self, player: Player) -> Vec<(usize, Vec<usize>)> {
        (0..self.cells.len())
            .filter_map(|index| {
                let flips = self.flips(player, index);
                (!flips.is_empty()).then_some((index, flips))
            })
            .collect()
    }

    pub(crate) fn can_move(&self, player: Player) -> bool {
        (0..self.cells.len()).any(|index| !self.flips(player, index).is_empty())
    }
}

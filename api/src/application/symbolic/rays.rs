use super::cnf::{Cnf, FALSE};

pub(super) struct Ray {
    pub next: Vec<Option<usize>>,
    pub previous: Vec<Option<usize>>,
    pub order: Vec<usize>,
}

impl Ray {
    pub fn all(size: usize) -> Vec<Self> {
        [
            (0, 1),
            (0, -1),
            (1, 0),
            (-1, 0),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ]
        .into_iter()
        .map(|(dr, dc)| {
            let neighbor = |s: usize, sign: isize| {
                let row = (s / size).checked_add_signed(dr * sign)?;
                let col = (s % size).checked_add_signed(dc * sign)?;
                (row < size && col < size).then_some(row * size + col)
            };
            let mut order: Vec<_> = (0..size * size).collect();
            order.sort_unstable_by_key(|&s| -(dr * (s / size) as isize + dc * (s % size) as isize));
            Self {
                next: (0..size * size).map(|s| neighbor(s, 1)).collect(),
                previous: (0..size * size).map(|s| neighbor(s, -1)).collect(),
                order,
            }
        })
        .collect()
    }

    pub fn suffix(&self, cnf: &mut Cnf, own: &[i32], opponent: &[i32]) -> Vec<i32> {
        let mut suffix = vec![FALSE; own.len()];
        for &s in &self.order {
            let tail = self.next[s].map_or(FALSE, |p| suffix[p]);
            let chain = cnf.and(opponent[s], tail);
            suffix[s] = cnf.or(own[s], chain);
        }
        suffix
    }

    pub fn capture(&self, cnf: &mut Cnf, s: usize, opponent: &[i32], suffix: &[i32]) -> i32 {
        self.next[s].map_or(FALSE, |p| {
            let close = self.next[p].map_or(FALSE, |q| suffix[q]);
            cnf.and(opponent[p], close)
        })
    }
}

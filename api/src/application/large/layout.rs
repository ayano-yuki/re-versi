use crate::domain::{Board, Player};

pub(super) const NONE: usize = usize::MAX;
const DIRECTIONS: [(isize, isize); 8] = [
    (0, 1),
    (0, -1),
    (1, 0),
    (-1, 0),
    (1, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
];

pub(super) struct Layout {
    pub size: usize,
    pub neighbors: Vec<[usize; 8]>,
    pub goal: Vec<u8>,
    pub targets: Vec<usize>,
    pub slots: Vec<usize>,
    pub immutable: Vec<bool>,
    pub keys: Vec<[u64; 2]>,
}

pub(super) fn color(player: Player) -> u8 {
    match player {
        Player::Black => 1,
        Player::White => 2,
    }
}

impl Layout {
    pub fn new(target: &Board) -> Self {
        let size = target.size();
        let area = size * size;
        let goal: Vec<_> = target.cells().iter().map(|p| p.map_or(0, color)).collect();
        let targets: Vec<_> = (0..area).filter(|&index| goal[index] != 0).collect();
        let mut slots = vec![NONE; area];
        for (slot, &index) in targets.iter().enumerate() {
            slots[index] = slot;
        }
        let neighbors: Vec<_> = (0..area)
            .map(|index| {
                DIRECTIONS.map(|(dr, dc)| {
                    let row = (index / size).checked_add_signed(dr);
                    let col = (index % size).checked_add_signed(dc);
                    match (row, col) {
                        (Some(r), Some(c)) if r < size && c < size => r * size + c,
                        _ => NONE,
                    }
                })
            })
            .collect();
        let mut immutable = vec![false; area];
        for &index in &targets {
            immutable[index] = !(0..4).any(|axis| {
                let [a, b] = [neighbors[index][axis * 2], neighbors[index][axis * 2 + 1]];
                a != NONE && b != NONE && goal[a] != 0 && goal[b] != 0
            });
        }
        let keys = (0..area)
            .map(|index| [mix(index as u64 * 2), mix(index as u64 * 2 + 1)])
            .collect();
        Self {
            size,
            neighbors,
            goal,
            targets,
            slots,
            immutable,
            keys,
        }
    }

    // Every placed stone touches an existing stone: disconnected target
    // components cannot be reached from the central four stones.
    pub fn connected(&self) -> bool {
        let start = (self.size / 2 - 1) * self.size + self.size / 2 - 1;
        let mut seen = vec![false; self.goal.len()];
        seen[start] = true;
        let mut pending = vec![start];
        let mut count = 0;
        while let Some(index) = pending.pop() {
            count += 1;
            for &next in &self.neighbors[index] {
                if next != NONE && self.goal[next] != 0 && !seen[next] {
                    seen[next] = true;
                    pending.push(next);
                }
            }
        }
        count == self.targets.len()
    }
}

fn mix(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9e3779b97f4a7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}

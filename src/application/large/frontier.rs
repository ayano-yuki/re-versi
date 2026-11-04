use super::layout::NONE;

/// Dense set of empty squares adjacent to stones, updated in O(8) per move.
pub(super) struct Frontier {
    indices: Vec<usize>,
    slots: Vec<usize>,
    counts: Vec<u8>,
}

impl Frontier {
    pub fn new(cells: &[u8], neighbors: &[[usize; 8]]) -> Self {
        let mut frontier = Self {
            indices: Vec::new(),
            slots: vec![NONE; cells.len()],
            counts: vec![0; cells.len()],
        };
        for (index, &cell) in cells.iter().enumerate() {
            if cell != 0 {
                for &next in &neighbors[index] {
                    if next != NONE {
                        frontier.counts[next] += 1;
                    }
                }
            }
        }
        for (index, &cell) in cells.iter().enumerate() {
            if cell == 0 && frontier.counts[index] != 0 {
                frontier.insert(index);
            }
        }
        frontier
    }

    pub fn indices(&self) -> &[usize] {
        &self.indices
    }

    pub fn place(&mut self, index: usize, cells: &[u8], neighbors: &[[usize; 8]]) {
        self.remove(index);
        for &next in &neighbors[index] {
            if next != NONE {
                self.counts[next] += 1;
                if self.counts[next] == 1 && cells[next] == 0 {
                    self.insert(next);
                }
            }
        }
    }

    pub fn undo(&mut self, index: usize, cells: &[u8], neighbors: &[[usize; 8]]) {
        for &next in &neighbors[index] {
            if next != NONE {
                self.counts[next] -= 1;
                if self.counts[next] == 0 && cells[next] == 0 {
                    self.remove(next);
                }
            }
        }
        if self.counts[index] != 0 {
            self.insert(index);
        }
    }

    fn insert(&mut self, index: usize) {
        if self.slots[index] == NONE {
            self.slots[index] = self.indices.len();
            self.indices.push(index);
        }
    }

    fn remove(&mut self, index: usize) {
        let slot = self.slots[index];
        if slot != NONE {
            self.indices.swap_remove(slot);
            if slot < self.indices.len() {
                self.slots[self.indices[slot]] = slot;
            }
            self.slots[index] = NONE;
        }
    }
}

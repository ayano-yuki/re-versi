pub(in crate::application) struct Geometry {
    pub size: usize,
    mask: u64,
    left_column: u64,
    right_column: u64,
}

impl Geometry {
    pub fn new(size: usize) -> Self {
        let mask = u64::MAX >> (64 - size * size);
        let left_column = (0..size).fold(0, |bits, row| bits | (1 << (row * size)));
        Self {
            size,
            mask,
            left_column,
            right_column: left_column << (size - 1),
        }
    }

    #[inline]
    pub fn shift(&self, bits: u64, direction: usize) -> u64 {
        let shifted = match direction {
            0 => (bits & !self.right_column) << 1,
            1 => (bits & !self.left_column) >> 1,
            2 => bits << self.size,
            3 => bits >> self.size,
            4 => (bits & !self.right_column) << (self.size + 1),
            5 => (bits & !self.left_column) >> (self.size + 1),
            6 => (bits & !self.left_column) << (self.size - 1),
            7 => (bits & !self.right_column) >> (self.size - 1),
            _ => unreachable!(),
        };
        shifted & self.mask
    }

    pub fn legal_moves(&self, own: u64, opponent: u64) -> u64 {
        let empty = self.mask & !(own | opponent);
        let mut moves = 0;
        for direction in 0..8 {
            let mut ray = self.shift(own, direction) & opponent;
            for _ in 0..self.size - 3 {
                ray |= self.shift(ray, direction) & opponent;
            }
            moves |= self.shift(ray, direction) & empty;
        }
        moves
    }

    pub fn flips(&self, own: u64, opponent: u64, square: u64) -> u64 {
        let mut flips = 0;
        for direction in 0..8 {
            let mut cursor = self.shift(square, direction);
            let mut line = 0;
            while cursor & opponent != 0 {
                line |= cursor;
                cursor = self.shift(cursor, direction);
            }
            if cursor & own != 0 {
                flips |= line;
            }
        }
        flips
    }

    // A flipped stone must have occupied neighbors on both sides of an axis.
    // If the target never fills both neighbors, that stone cannot ever flip.
    pub fn immutable_squares(&self, occupied: u64) -> u64 {
        let mut can_flip = 0;
        for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7)] {
            can_flip |= self.shift(occupied, a) & self.shift(occupied, b);
        }
        occupied & !can_flip
    }

    pub fn edge_squares(&self) -> u64 {
        let row = (1 << self.size) - 1;
        self.left_column | self.right_column | row | (row << (self.size * (self.size - 1)))
    }

    pub fn mask(&self) -> u64 {
        self.mask
    }

    pub fn connected(&self, occupied: u64, seed: u64) -> bool {
        let mut reached = seed & occupied;
        loop {
            let next = (0..8).fold(reached, |bits, d| bits | self.shift(reached, d)) & occupied;
            if next == reached {
                return reached == occupied;
            }
            reached = next;
        }
    }
}

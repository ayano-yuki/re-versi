use super::geometry::Geometry;

const AXES: [(usize, usize); 4] = [(0, 1), (2, 3), (4, 5), (6, 7)];

/// Conservative proof of stability, independent of move ordering or search width.
pub(super) struct Stability {
    lines: [Vec<u64>; 4],
    boundaries: [u64; 4],
}

impl Stability {
    pub fn new(geometry: &Geometry) -> Self {
        let mask = geometry.mask();
        let boundaries =
            AXES.map(|(a, b)| mask & !(geometry.shift(mask, a) & geometry.shift(mask, b)));
        let lines = AXES.map(|(a, b)| {
            let mut lines = Vec::new();
            for index in 0..geometry.size * geometry.size {
                let square = 1 << index;
                let mut line = square;
                for direction in [a, b] {
                    let mut ray = geometry.shift(square, direction);
                    while ray != 0 {
                        line |= ray;
                        ray = geometry.shift(ray, direction);
                    }
                }
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
            lines
        });
        Self { lines, boundaries }
    }

    pub fn full_axes(&self, occupied: u64) -> [u64; 4] {
        std::array::from_fn(|axis| {
            self.lines[axis]
                .iter()
                .filter(|&&line| line & occupied == line)
                .fold(0, |bits, &line| bits | line)
        })
    }

    pub fn stable(&self, color: u64, full: &[u64; 4], geometry: &Geometry) -> u64 {
        let mut stable = 0;
        loop {
            let mut protected = color;
            for (axis, &(a, b)) in AXES.iter().enumerate() {
                protected &= self.boundaries[axis]
                    | full[axis]
                    | geometry.shift(stable, a)
                    | geometry.shift(stable, b);
            }
            let next = stable | protected;
            if next == stable {
                return stable;
            }
            stable = next;
        }
    }
}

use super::{geometry::Geometry, position::Position};
use crate::domain::{Board, Player};

/// An overapproximation: colors may coexist and effects never delete facts.
/// Failure proves impossibility; success is not a reachability certificate.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::application) struct Relaxed {
    pub black: u64,
    pub white: u64,
}

impl Relaxed {
    pub(super) fn new(position: Position) -> Self {
        Self {
            black: position.black,
            white: position.white,
        }
    }

    fn from_board(board: &Board) -> Self {
        Self::new(Position::from_board(board))
    }

    pub fn occupied(self) -> u64 {
        self.black | self.white
    }

    pub fn contains(self, target: Self) -> bool {
        target.black & !self.black == 0 && target.white & !self.white == 0
    }

    pub(super) fn advance(self, player: Player, allowed: u64, geometry: &Geometry) -> Self {
        let (own, opponent) = match player {
            Player::Black => (self.black, self.white),
            Player::White => (self.white, self.black),
        };
        let mut moves = 0;
        for direction in 0..8 {
            moves |= geometry.shift(extend(own, opponent, direction, geometry), direction);
        }
        moves &= allowed;
        let mut gained = moves;
        for direction in 0..8 {
            // A captured disc is on a continuous opponent ray between a new
            // placement and an own anchor. Overlapping may-colors are allowed.
            gained |= extend(moves, opponent, direction, geometry)
                & extend(own, opponent, direction ^ 1, geometry);
        }
        match player {
            Player::Black => Self {
                black: own | gained,
                ..self
            },
            Player::White => Self {
                white: own | gained,
                ..self
            },
        }
    }

    pub(super) fn can_reach(self, target: Self, geometry: &Geometry) -> bool {
        let allowed = target.occupied() & !self.occupied();
        let mut current = self;
        loop {
            let next = current.advance(Player::Black, allowed, geometry).advance(
                Player::White,
                allowed,
                geometry,
            );
            if next.contains(target) {
                return true;
            }
            if next == current {
                return false;
            }
            current = next;
        }
    }

    pub fn layers(initial: &Board, target: &Board, turns: usize) -> Vec<Self> {
        let geometry = Geometry::new(target.size());
        let mut current = Self::from_board(initial);
        let allowed = Self::from_board(target).occupied() & !current.occupied();
        let mut layers = vec![current];
        for t in 0..turns {
            let player = if t % 2 == 0 {
                Player::Black
            } else {
                Player::White
            };
            current = current.advance(player, allowed, &geometry);
            layers.push(current);
        }
        layers
    }
}

fn extend(seed: u64, through: u64, direction: usize, geometry: &Geometry) -> u64 {
    let mut ray = geometry.shift(seed, direction) & through;
    for _ in 0..geometry.size - 3 {
        ray |= geometry.shift(ray, direction) & through;
    }
    ray
}

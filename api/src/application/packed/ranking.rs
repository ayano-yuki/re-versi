use super::{geometry::Geometry, mobility::Mobility, position::Position, target::Target};

pub(super) fn score(
    position: Position,
    target: &Target,
    geometry: &Geometry,
    mobility: &Mobility,
) -> i32 {
    let occupied = position.occupied().count_ones() as i32;
    let remaining = target.occupied.count_ones() as i32 - occupied;
    let mismatch = if target.position.white == 0 || target.position.black == 0 {
        // Keep a capturable opponent until the end instead of causing early termination.
        let minority = if target.position.white == 0 {
            position.white
        } else {
            position.black
        };
        let desired = (remaining / 3).min(occupied / 2);
        (minority.count_ones() as i32 - desired).abs()
    } else {
        target.mismatches(position) as i32
    };
    let mobility = mobility.in_target(target.occupied);
    let correct =
        (position.black & target.position.black) | (position.white & target.position.white);
    let edges = (correct & geometry.edge_squares()).count_ones();
    // A fixed hash spreads otherwise equivalent candidates deterministically.
    let hash =
        (position.black ^ position.white.rotate_left(17) ^ 3).wrapping_mul(0x9e3779b97f4a7c15);
    let jitter = ((hash ^ (hash >> 31)) % 100) as i32;
    100 * mismatch - 10 * mobility as i32 - 40 * edges as i32 + jitter
}

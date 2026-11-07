mod beam;
mod candidates;
pub(super) mod complete;
mod exact;
mod frontier;
mod geometry;
mod mobility;
mod path;
mod position;
mod ranking;
mod relaxation;
mod search;
mod stability;
mod target;

use crate::application::{SearchOutcome, SearchStats};
use crate::domain::Board;

use self::{position::Position, target::Target};
pub(super) use geometry::Geometry;
pub(super) use relaxation::Relaxed;

pub(super) fn solve(initial: &Board, goal: &Board, max_states: usize) -> SearchOutcome {
    let geometry = Geometry::new(goal.size());
    let target = Target::new(Position::from_board(goal), &geometry);
    let initial = Position::from_board(initial);
    let mut stats = SearchStats::initial();
    let mut frontier = Vec::new();
    if !geometry.connected(target.occupied, initial.occupied())
        || !target.compatible(initial, &geometry)
        || !target.reachable_from(initial, &geometry)
        || ![crate::domain::Player::Black, crate::domain::Player::White]
            .into_iter()
            .any(|p| target.can_end(p))
    {
        return SearchOutcome::Unreachable { stats };
    }
    if target.occupied.count_ones() >= 24 && max_states >= 10_000 {
        // Reserve at least half the shared budget for the complete search.
        if let Some(actions) = beam::with_frontier(
            initial,
            &target,
            &geometry,
            max_states / 2,
            &mut stats,
            &mut frontier,
        ) {
            return SearchOutcome::Found { actions, stats };
        }
        stats.stored_states += 1; // Re-admit the root for the complete search.
    }
    if target.position.black != 0
        && target.position.white != 0
        && goal.occupied_count() >= 24
        && max_states >= 10_000
    {
        match super::symbolic::with_frontier(goal, max_states, &mut stats, &frontier) {
            super::symbolic::Outcome::Found(actions) => {
                return SearchOutcome::Found { actions, stats };
            }
            super::symbolic::Outcome::Unreachable => return SearchOutcome::Unreachable { stats },
            super::symbolic::Outcome::Incomplete => {}
        }
    }
    let board_limit = max_states.saturating_sub(stats.sat_conflicts);
    search::solve(initial, &target, &geometry, board_limit, stats)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod beam_tests;
#[cfg(test)]
mod mobility_tests;
#[cfg(test)]
mod relaxation_tests;
#[cfg(test)]
mod stability_tests;

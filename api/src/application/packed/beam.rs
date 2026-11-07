use std::collections::HashSet;

use crate::application::SearchStats;
use crate::application::frontier::Prefix;
use crate::domain::{Action, Player};

use super::candidates::{Candidates, PASS};
use super::mobility::Mobility;
use super::path::{self, Step};
use super::{geometry::Geometry, position::Position, ranking, target::Target};

pub(super) struct Proposal {
    pub step: Step,
    score: i32,
}

/// Only searches the proven lower bound. Failure says nothing about reachability.
pub(super) fn with_frontier(
    initial: Position,
    target: &Target,
    geometry: &Geometry,
    budget: usize,
    stats: &mut SearchStats,
    frontier: &mut Vec<Prefix>,
) -> Option<Vec<Action>> {
    let placements = target.occupied.count_ones() as usize - 4;
    let passes = target.minimum_passes();
    let turns = placements + passes;
    let width = 512.min((budget / (turns * 8)).max(16));
    let mut steps = vec![Step {
        position: initial,
        parent: usize::MAX,
        action: PASS,
    }];
    let mut layer = vec![0];
    for depth in 0..turns {
        let player = if depth & 1 == 0 {
            Player::Black
        } else {
            Player::White
        };
        let mut next = Vec::new();
        let mut seen = HashSet::new();
        for &parent in &layer {
            stats.expanded_states += 1;
            let candidates = Candidates::generate(geometry, steps[parent].position, player, target);
            for candidate in candidates.as_slice() {
                let occupied = candidate.position.occupied().count_ones() as usize;
                let used_passes = depth + 1 - (occupied - 4);
                if used_passes > passes
                    || (candidate.action == PASS && depth + 1 == turns)
                    || !seen.insert(candidate.position)
                {
                    continue;
                }
                let mobility = Mobility::new(candidate.position, geometry);
                if candidate.position != target.position
                    && !mobility.can_continue(
                        player.opponent(),
                        target.occupied,
                        passes - used_passes,
                    )
                {
                    continue;
                }
                let remaining = turns - depth - 1;
                if remaining <= 6
                    && target.position.black != 0
                    && target.position.white != 0
                    && !target.can_finish(
                        candidate.position,
                        player.opponent(),
                        remaining,
                        geometry,
                    )
                {
                    continue;
                }
                if stats.stored_states >= budget {
                    return None;
                }
                stats.stored_states += 1;
                if candidate.position == target.position {
                    let mut actions = path::reconstruct(&steps, parent, geometry.size);
                    actions.push(path::action(candidate.action, geometry.size));
                    return Some(actions);
                }
                next.push(Proposal {
                    step: Step {
                        position: candidate.position,
                        parent,
                        action: candidate.action,
                    },
                    score: ranking::score(candidate.position, target, geometry, &mobility),
                });
            }
        }
        next.sort_unstable_by_key(|p| (p.score, p.step.position.black, p.step.position.white));
        next.truncate(width);
        if depth + 1 == turns * 2 / 3 && target.position.black != 0 && target.position.white != 0 {
            super::frontier::capture(&steps, &next, geometry.size, frontier);
        }
        layer.clear();
        for proposal in next {
            layer.push(steps.len());
            steps.push(proposal.step);
        }
        if layer.is_empty() {
            return None;
        }
    }
    None
}

#[cfg(test)]
pub(super) fn attempt(
    initial: Position,
    target: &Target,
    geometry: &Geometry,
    budget: usize,
    stats: &mut SearchStats,
) -> Option<Vec<Action>> {
    with_frontier(initial, target, geometry, budget, stats, &mut Vec::new())
}

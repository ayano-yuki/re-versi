use std::collections::{HashMap, VecDeque};

use crate::application::{SearchOutcome, SearchStats};
use crate::domain::{Action, Board, Player};

use super::candidates::{Candidates, PASS};
use super::{geometry::Geometry, position::Position, target::Target};

struct Node {
    position: Position,
    parent: usize,
    cost: u16,
    action: u8,
}

pub(crate) fn solve(initial: &Board, target: &Board, max_states: usize) -> SearchOutcome {
    let geometry = Geometry::new(target.size());
    let target = Target::new(Position::from_board(target), &geometry);
    let initial = Position::from_board(initial);
    let mut stats = SearchStats::initial();
    if !target.compatible(initial) {
        return SearchOutcome::Unreachable { stats };
    }
    let mut nodes = vec![Node {
        position: initial,
        parent: usize::MAX,
        cost: 0,
        action: PASS,
    }];
    // Turn is cost parity (black starts, every action changes the turn).
    // Separate maps keep it in the state key without enlarging each position.
    let mut best = [HashMap::from([(initial, 0_usize)]), HashMap::new()];
    let mut open = VecDeque::from([0]);
    while let Some(node_id) = open.pop_front() {
        let Node { position, cost, .. } = nodes[node_id];
        let turn = cost as usize & 1;
        if best[turn].get(&position) != Some(&node_id) {
            continue;
        }
        if position == target.position {
            return SearchOutcome::Found {
                actions: reconstruct(&nodes, node_id, geometry.size),
                stats,
            };
        }
        stats.expanded_states += 1;
        let player = if turn == 0 {
            Player::Black
        } else {
            Player::White
        };
        let candidates = Candidates::generate(&geometry, position, player, &target);
        for candidate in candidates.as_slice().iter().rev() {
            let next_cost = cost + 1;
            if let Some(&previous) = best[1 - turn].get(&candidate.position)
                && nodes[previous].cost <= next_cost
            {
                continue;
            }
            if nodes.len() >= max_states {
                return SearchOutcome::LimitReached { stats };
            }
            let next_id = nodes.len();
            best[1 - turn].insert(candidate.position, next_id);
            nodes.push(Node {
                position: candidate.position,
                parent: node_id,
                cost: next_cost,
                action: candidate.action,
            });
            // Placements cost zero and passes one in the reduced objective.
            if candidate.action == PASS {
                open.push_back(next_id);
            } else {
                open.push_front(next_id);
            }
            stats.stored_states = nodes.len();
        }
    }
    SearchOutcome::Unreachable { stats }
}

fn reconstruct(nodes: &[Node], mut cursor: usize, size: usize) -> Vec<Action> {
    let mut actions = Vec::new();
    while nodes[cursor].parent != usize::MAX {
        let index = nodes[cursor].action;
        actions.push(if index == PASS {
            Action::Pass
        } else {
            Action::Place {
                row: index as usize / size,
                col: index as usize % size,
            }
        });
        cursor = nodes[cursor].parent;
    }
    actions.reverse();
    actions
}

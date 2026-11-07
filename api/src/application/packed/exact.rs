use super::{
    candidates::{Candidates, PASS},
    geometry::Geometry,
    path,
    position::Position,
    target::Target,
};
use crate::application::{SearchControl, SearchStats};
use crate::domain::{Action, Player};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

/// Completed failures only; full bitboards verify hash hits. Clearing a full
/// table loses speed, never completeness. The stack has at most 119 plies.
pub(super) struct Exact<'a> {
    geometry: &'a Geometry,
    target: &'a Target,
    control: &'a SearchControl,
    failed: HashMap<(Position, bool), usize>,
    last_report: Instant,
}

impl<'a> Exact<'a> {
    pub fn new(geometry: &'a Geometry, target: &'a Target, control: &'a SearchControl) -> Self {
        Self {
            geometry,
            target,
            control,
            failed: HashMap::new(),
            last_report: Instant::now(),
        }
    }

    pub fn search(
        &mut self,
        initial: Position,
        passes: usize,
        horizon: usize,
        stats: &mut SearchStats,
    ) -> Option<Vec<Action>> {
        let mut actions = Vec::with_capacity(horizon);
        self.visit(initial, true, passes, horizon, stats, &mut actions)
            .then_some(actions)
    }

    fn visit(
        &mut self,
        position: Position,
        black: bool,
        remaining: usize,
        horizon: usize,
        stats: &mut SearchStats,
        actions: &mut Vec<Action>,
    ) -> bool {
        if self.control.is_cancelled() {
            return false;
        }
        if position == self.target.position {
            return true;
        }
        if self
            .failed
            .get(&(position, black))
            .is_some_and(|&bound| bound >= remaining)
        {
            return false;
        }
        let placements = (self.target.occupied & !position.occupied()).count_ones() as usize;
        let player = if black { Player::Black } else { Player::White };
        if placements <= 6
            && !self
                .target
                .can_finish(position, player, placements + remaining, self.geometry)
        {
            self.remember(position, black, remaining);
            return false;
        }
        stats.expanded_states = stats.expanded_states.saturating_add(1);
        if stats.expanded_states.is_multiple_of(1024)
            && self.last_report.elapsed() >= Duration::from_millis(100)
        {
            self.control.publish("dfs", horizon, *stats);
            self.last_report = Instant::now();
        }
        for candidate in
            Candidates::generate(self.geometry, position, player, self.target).as_slice()
        {
            let pass = usize::from(candidate.action == PASS);
            if pass > remaining {
                continue;
            }
            stats.stored_states = stats.stored_states.saturating_add(1);
            actions.push(path::action(candidate.action, self.geometry.size));
            if self.visit(
                candidate.position,
                !black,
                remaining - pass,
                horizon,
                stats,
                actions,
            ) {
                return true;
            }
            actions.pop();
            if self.control.is_cancelled() {
                return false;
            }
        }
        self.remember(position, black, remaining);
        false
    }

    fn remember(&mut self, position: Position, black: bool, remaining: usize) {
        if self.failed.len() >= 131_072 {
            self.failed.clear();
        }
        self.failed
            .entry((position, black))
            .and_modify(|v| *v = (*v).max(remaining))
            .or_insert(remaining);
    }
}

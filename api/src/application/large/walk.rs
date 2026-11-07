use crate::domain::{Action, Player};

use super::{
    frame::Frame,
    layout::{NONE, color},
    search::Search,
};

pub(super) enum WalkResult {
    Found(Vec<Action>),
    Failed(bool),
    Limit,
    Cancelled,
}

impl Search<'_> {
    // Explicit frames avoid Rust call-stack growth on 10,000-cell boards.
    pub fn walk(&mut self, bound: usize) -> WalkResult {
        if self.position.mismatches == 0 {
            return WalkResult::Found(Vec::new());
        }
        self.stats.expanded_states += 1;
        let mut stack = vec![Frame::new(
            Player::Black,
            bound,
            None,
            &self.position,
            &self.layout,
        )];
        while let Some(frame) = stack.last_mut() {
            if self.control.is_some_and(|control| control.is_cancelled()) {
                return WalkResult::Cancelled;
            }
            if frame.cursor == frame.candidates.len() {
                let frame = stack.pop().expect("nonempty stack");
                self.memo.record(
                    self.position.key(frame.player),
                    &self.position.packed,
                    frame.remaining,
                    frame.cutoff,
                );
                if let Some(undo) = frame.incoming {
                    self.position.revert(undo, &self.layout);
                }
                if let Some(parent) = stack.last_mut() {
                    parent.cutoff |= frame.cutoff;
                } else {
                    return WalkResult::Failed(frame.cutoff);
                }
                continue;
            }
            let index = frame.candidates[frame.cursor];
            frame.cursor += 1;
            let pass = usize::from(index == NONE);
            if pass > frame.remaining {
                frame.cutoff = true;
                continue;
            }
            if self
                .max_states
                .is_some_and(|max| self.stats.stored_states >= max)
            {
                return WalkResult::Limit;
            }
            let player = frame.player.opponent();
            let remaining = frame.remaining - pass;
            let undo = self
                .position
                .apply(index, color(frame.player), &self.layout);
            self.stats.stored_states += 1;
            if self.stats.stored_states.is_multiple_of(1024)
                && let Some(control) = self.control
            {
                control.publish("large", bound, self.stats);
            }
            if self.position.mismatches == 0 {
                let actions = stack
                    .iter()
                    .filter_map(|frame| frame.incoming.as_ref())
                    .map(|undo| undo.action(self.layout.size))
                    .chain(std::iter::once(undo.action(self.layout.size)))
                    .collect();
                return WalkResult::Found(actions);
            }
            if let Some(cutoff) =
                self.memo
                    .lookup(self.position.key(player), &self.position.packed, remaining)
            {
                frame.cutoff |= cutoff;
                self.position.revert(undo, &self.layout);
                continue;
            }
            self.stats.expanded_states += 1;
            stack.push(Frame::new(
                player,
                remaining,
                Some(undo),
                &self.position,
                &self.layout,
            ));
        }
        WalkResult::Failed(false)
    }
}

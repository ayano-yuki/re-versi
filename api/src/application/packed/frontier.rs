use super::{beam::Proposal, path};
use crate::application::frontier::Prefix;
use crate::domain::Board;

pub(super) fn capture(
    steps: &[path::Step],
    proposals: &[Proposal],
    size: usize,
    frontier: &mut Vec<Prefix>,
) {
    let stride = (proposals.len() / 128).max(1);
    for proposal in proposals.iter().step_by(stride).take(128) {
        let position = proposal.step.position;
        let text: String = (0..size * size)
            .map(|s| {
                if position.black & (1 << s) != 0 {
                    'b'
                } else if position.white & (1 << s) != 0 {
                    'w'
                } else {
                    'n'
                }
            })
            .collect();
        let mut actions = path::reconstruct(steps, proposal.step.parent, size);
        actions.push(path::action(proposal.step.action, size));
        frontier.push(Prefix {
            board: Board::parse(size, &text).expect("packed board"),
            actions,
        });
    }
}

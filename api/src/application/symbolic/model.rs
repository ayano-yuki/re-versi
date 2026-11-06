use crate::application::frontier::Prefix;
use crate::domain::{Action, Board, GameState};
use othello_sat_engine::Solver;

struct Root {
    selector: i32,
    actions: Vec<Action>,
}

/// Retains each selector's own prefix, so decoding never needs a separate root list.
pub(super) struct Model {
    moves: Vec<Vec<i32>>,
    roots: Vec<Root>,
}

impl Model {
    pub fn new(moves: Vec<Vec<i32>>, selectors: Vec<i32>, prefixes: &[Prefix]) -> Self {
        assert_eq!(selectors.len(), prefixes.len());
        let roots = selectors
            .into_iter()
            .zip(prefixes)
            .map(|(selector, prefix)| Root {
                selector,
                actions: prefix.actions.clone(),
            })
            .collect();
        Self { moves, roots }
    }

    pub fn decode(&self, solver: &Solver, target: &Board) -> Option<Vec<Action>> {
        let root = self
            .roots
            .iter()
            .find(|root| solver.is_true(root.selector))?;
        let mut actions = root.actions.clone();
        for choices in &self.moves {
            let square = choices.iter().position(|&v| solver.is_true(v))?;
            actions.push(if square == target.size() * target.size() {
                Action::Pass
            } else {
                Action::Place {
                    row: square / target.size(),
                    col: square % target.size(),
                }
            });
        }
        // Check the complete prefix and suffix with independent array-based rules.
        let mut state = GameState::initial(target.size()).ok()?;
        for &action in &actions {
            state = state.apply(action).ok()?;
        }
        (state.board() == target).then_some(actions)
    }
}

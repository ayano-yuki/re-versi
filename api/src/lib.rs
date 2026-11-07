//! Exact shortest Othello reconstruction, with JSON input adapters.

mod application;
mod domain;
pub mod http;
mod infrastructure;

pub use application::{
    Completion, SearchControl, SearchOutcome, SearchProgress, SearchStats, complete_sequence,
    shortest_sequence,
};
pub use domain::{Action, Board, GameState, InputError, Player};

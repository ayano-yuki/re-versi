//! Exact shortest Othello reconstruction.

mod application;
mod domain;

pub use application::{SearchOutcome, SearchStats, shortest_sequence};
pub use domain::{Action, Board, GameState, InputError, Player};

mod candidates;
mod geometry;
mod position;
mod search;
mod target;

pub(super) use search::solve;

#[cfg(test)]
mod tests;

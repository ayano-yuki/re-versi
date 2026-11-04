mod args;
mod output;

use std::io::{self, Read};
use std::process::ExitCode;

use othello_sequence::{Board, shortest_sequence};

pub fn run() -> Result<ExitCode, String> {
    let Some(options) = args::parse()? else {
        return Ok(ExitCode::SUCCESS);
    };
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| error.to_string())?;
    let target = Board::from_json(&input).map_err(|error| error.to_string())?;
    let outcome =
        shortest_sequence(&target, options.max_states).map_err(|error| error.to_string())?;
    output::render(target.size(), outcome)
}

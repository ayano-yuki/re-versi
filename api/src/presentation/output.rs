use std::process::ExitCode;

use othello_sequence::{Action, GameState, Player, SearchOutcome};

pub(super) fn render(size: usize, outcome: SearchOutcome) -> Result<ExitCode, String> {
    let (stats, exit_code) = match outcome {
        SearchOutcome::Found { actions, stats } => {
            print_solution(size, &actions)?;
            (stats, ExitCode::SUCCESS)
        }
        SearchOutcome::Unreachable { stats } => {
            println!("この盤面を再現する合法な手順はありません。");
            (stats, ExitCode::from(1))
        }
        SearchOutcome::LimitReached { stats } => {
            println!("探索状態数の上限に達しました。到達可能かどうかは未確定です。");
            println!("--max-states で上限を増やせます。");
            (stats, ExitCode::from(3))
        }
    };
    eprintln!(
        "探索: 展開 {} 状態 / 保存 {} 状態",
        stats.expanded_states, stats.stored_states
    );
    if stats.sat_horizons > 0 {
        eprintln!(
            "制約探索: 競合 {} / 判断 {} / 手数境界 {} / 探索量 {}",
            stats.sat_conflicts,
            stats.sat_decisions,
            stats.sat_horizons,
            stats.work_units()
        );
    }
    Ok(exit_code)
}

fn print_solution(size: usize, actions: &[Action]) -> Result<(), String> {
    let passes = actions
        .iter()
        .filter(|&&action| action == Action::Pass)
        .count();
    println!(
        "最短手順: {} 手（着手 {} 回、パス {} 回）",
        actions.len(),
        actions.len() - passes,
        passes
    );
    let mut state = GameState::initial(size).map_err(|error| error.to_string())?;
    for (index, &action) in actions.iter().enumerate() {
        let player = match state.next_player() {
            Player::Black => "黒",
            Player::White => "白",
        };
        match action {
            Action::Place { row, col } => {
                println!("{}. {player}: {} {}", index + 1, row + 1, col + 1);
            }
            Action::Pass => println!("{}. {player}: パス", index + 1),
        }
        state = state.apply(action).map_err(|error| error.to_string())?;
    }
    println!("到達盤面:\n{}", state.board());
    Ok(())
}

use super::{
    budget::Allowance, cnf::Cnf, frontier, plan::Plan, profile::Profile, run, state::State,
};
use crate::application::{SearchStats, frontier::Prefix};
use crate::domain::{Board, GameState};
use othello_sat_engine::{Result as SatResult, Solver};
use std::time::{Duration, Instant};

#[test]
fn frontier_selector_cannot_combine_cells_from_different_boards() {
    let start = GameState::initial(4).unwrap();
    let prefixes: Vec<_> = start
        .legal_actions()
        .into_iter()
        .take(2)
        .map(|a| Prefix {
            board: start.apply(a).unwrap().board().clone(),
            actions: vec![a],
        })
        .collect();
    let mut cnf = Cnf::new();
    let initial = Board::initial(4).unwrap();
    let mut root = State::layers(&mut cnf, &initial, &initial, 0, Profile::FullHistory)
        .pop()
        .unwrap();
    frontier::bind(&mut cnf, &mut root, &prefixes);
    // Each root has a different new stone. Their union is not an allowed root.
    for s in 0..16 {
        if prefixes[0].board.cells()[s].is_some() != prefixes[1].board.cells()[s].is_some() {
            cnf.clause(&[root.occupied[s]]);
        }
    }
    let mut solver = Solver::default();
    for clause in &cnf.clauses {
        solver.add_clause(clause);
    }
    assert_eq!(
        solver.solve(1000, Instant::now() + Duration::from_secs(2)),
        SatResult::Unsatisfiable
    );
}

#[test]
fn frontier_suffix_keeps_the_prefix_turn_and_returns_a_whole_legal_path() {
    let mut states = vec![(GameState::initial(4).unwrap(), Vec::new())];
    for _ in 0..3 {
        states = states
            .into_iter()
            .flat_map(|(state, actions)| {
                state.legal_actions().into_iter().map(move |a| {
                    let mut prefix = actions.clone();
                    prefix.push(a);
                    (state.apply(a).unwrap(), prefix)
                })
            })
            .collect();
    }
    let mut end = states.last().unwrap().0.clone();
    for _ in 0..2 {
        end = end.apply(end.legal_actions()[0]).unwrap();
    }
    let prefixes: Vec<_> = states
        .into_iter()
        .map(|(state, actions)| Prefix {
            board: state.board().clone(),
            actions,
        })
        .collect();
    let mut stats = SearchStats::initial();
    let result = run::solve(
        Plan::from_frontier(end.board(), 5, &prefixes),
        end.board(),
        Allowance {
            conflicts: 10_000,
            deadline: Instant::now() + Duration::from_secs(2),
        },
        &mut stats,
    );
    let run::Outcome::Found(actions) = result else {
        panic!("known reachable suffix")
    };
    assert_eq!(actions.len(), 5);
    assert!(prefixes.iter().any(|p| actions.starts_with(&p.actions)));
    let mut replay = GameState::initial(4).unwrap();
    for action in actions {
        replay = replay.apply(action).unwrap();
    }
    assert_eq!(replay.board(), end.board());
}

#[test]
fn an_impossible_selected_frontier_does_not_discard_a_reachable_horizon() {
    use crate::domain::Action;
    let target = Board::parse(4, "bbbbnbbbbbbbnwbw").unwrap();
    let actions = vec![
        Action::Place { row: 0, col: 1 },
        Action::Place { row: 0, col: 0 },
    ];
    let mut root = GameState::initial(4).unwrap();
    for &action in &actions {
        root = root.apply(action).unwrap();
    }
    // This legal prefix has a permanently white corner where the target is black.
    let prefixes = vec![Prefix {
        board: root.board().clone(),
        actions,
    }];
    let mut stats = SearchStats::initial();
    let super::Outcome::Found(actions) =
        super::with_frontier(&target, 10_000, &mut stats, &prefixes)
    else {
        panic!("the unrestricted horizon is reachable");
    };
    assert_eq!(actions.len(), 11);
    assert_eq!(stats.sat_horizons, 2); // Restricted UNSAT, then unrestricted SAT at 11.
    let mut replay = GameState::initial(4).unwrap();
    for action in actions {
        replay = replay.apply(action).unwrap();
    }
    assert_eq!(replay.board(), &target);
}

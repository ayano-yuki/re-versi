use super::attempt;
use crate::application::SearchStats;
use crate::domain::{Action, Board, GameState};
use std::collections::{HashMap, HashSet, VecDeque};

#[test]
fn symbolic_plans_match_independent_breadth_first_paths() {
    let initial = GameState::initial(4).unwrap();
    let mut seen = HashSet::from([initial.clone()]);
    let mut boards = HashMap::new();
    let mut queue = VecDeque::from([(initial, 0)]);
    while let Some((state, depth)) = queue.pop_front() {
        if depth == 6 {
            continue;
        }
        for action in state.legal_actions() {
            let next = state.apply(action).unwrap();
            boards.entry(next.board().clone()).or_insert(depth + 1);
            if seen.insert(next.clone()) {
                queue.push_back((next, depth + 1));
            }
        }
    }
    let mut cases: Vec<_> = boards.into_iter().collect();
    cases.sort_unstable_by_key(|(board, depth)| (*depth, board.to_string()));
    for (target, length) in cases.into_iter().step_by(17) {
        let mut stats = SearchStats::initial();
        let actions = attempt(&target, 10_000, &mut stats).expect("reachable target");
        assert_eq!(actions.len(), length);
        let mut state = GameState::initial(4).unwrap();
        for action in actions {
            state = state.apply(action).unwrap();
        }
        assert_eq!(state.board(), &target);
        assert!(stats.work_units() <= 10_000);
    }
}

#[test]
fn symbolic_search_proves_the_shorter_bound_before_accepting_a_forced_pass() {
    let target = Board::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../spa/src/samples/four.json"
    )))
    .unwrap();
    let mut stats = SearchStats::initial();
    let actions = attempt(&target, 100_000, &mut stats).unwrap();
    assert_eq!(actions.len(), 11);
    assert_eq!(actions.iter().filter(|&&a| a == Action::Pass).count(), 1);
    assert_eq!(stats.sat_horizons, 1); // The last-placement bound rules out 10 turns.
    let shorter = super::plan::Plan::encode(&target, 10);
    let mut solver = othello_sat_engine::Solver::default();
    for clause in &shorter.cnf.clauses {
        solver.add_clause(clause);
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    assert_eq!(
        solver.solve(1000, deadline),
        othello_sat_engine::Result::Unsatisfiable
    );
}

#[test]
fn symbolic_search_rejects_impossible_first_placements_and_honors_the_budget() {
    let initial = Board::initial(4).unwrap();
    let start = GameState::initial(4).unwrap();
    let reachable: HashSet<_> = start
        .legal_actions()
        .into_iter()
        .map(|action| start.apply(action).unwrap().board().clone())
        .collect();
    let centers: Vec<_> = (0..16).filter(|&s| initial.cells()[s].is_some()).collect();
    for s in 0..16 {
        if initial.cells()[s].is_some() {
            continue;
        }
        for symbol in ['b', 'w'] {
            for pattern in 0..16 {
                let mut text: Vec<_> = initial.to_string().chars().filter(|&c| c != '\n').collect();
                text[s] = symbol;
                for (bit, &center) in centers.iter().enumerate() {
                    text[center] = if pattern & (1 << bit) != 0 { 'b' } else { 'w' };
                }
                let target = Board::parse(4, &text.into_iter().collect::<String>()).unwrap();
                let mut stats = SearchStats::initial();
                let found = attempt(&target, 1000, &mut stats).is_some();
                assert_eq!(found, reachable.contains(&target), "{target}");
            }
        }
    }
    let target = Board::from_json(include_str!("../../../examples/quadrants.json")).unwrap();
    let mut stats = SearchStats::initial();
    assert!(attempt(&target, 1, &mut stats).is_none());
    assert_eq!(stats.sat_horizons, 0);
}

#[test]
fn full_unsat_proofs_are_distinct_from_an_exhausted_budget() {
    let target = Board::parse(4, "nbnnnbwnnbbnnnnn").unwrap();
    let mut stats = SearchStats::initial();
    assert!(matches!(
        super::with_frontier(&target, 1000, &mut stats, &[]),
        super::Outcome::Unreachable
    ));
    assert_eq!(stats.sat_horizons, 1);

    let hard = Board::from_json(include_str!("../../../examples/quadrants.json")).unwrap();
    let mut stats = SearchStats::initial();
    assert!(matches!(
        super::with_frontier(&hard, 1, &mut stats, &[]),
        super::Outcome::Incomplete
    ));
    assert_eq!(stats.sat_horizons, 0);
}

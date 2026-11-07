use super::{beam, exact::Exact, geometry::Geometry, position::Position, target::Target};
use crate::application::{
    Completion, SearchControl, SearchStats,
    frontier::cohort,
    symbolic::continuous::{self, Outcome},
};
use crate::domain::{Board, Player};
use othello_sat_engine::Limits;
use std::time::{Duration, Instant};

const FAST_WORK: usize = 500_000;
const SAT_BYTES: usize = 256 * 1024 * 1024;
const SAT_SLICE: Duration = Duration::from_secs(300);

pub(in crate::application) fn solve(
    initial: &Board,
    goal: &Board,
    control: &SearchControl,
) -> Completion {
    let geometry = Geometry::new(goal.size());
    let target = Target::new(Position::from_board(goal), &geometry);
    let initial = Position::from_board(initial);
    let mut stats = SearchStats::initial();
    if !geometry.connected(target.occupied, initial.occupied())
        || !target.compatible(initial, &geometry)
        || !target.reachable_from(initial, &geometry)
        || ![Player::Black, Player::White]
            .into_iter()
            .any(|p| target.can_end(p))
    {
        return Completion::Unreachable { stats };
    }
    let placements = goal.occupied_count() - 4;
    let minimum = target.minimum_passes();
    let mut frontier = Vec::new();
    control.publish("fast", placements + minimum, stats);
    if goal.occupied_count() >= 24 {
        if let Some(actions) = beam::with_frontier(
            initial,
            &target,
            &geometry,
            FAST_WORK / 2,
            &mut stats,
            &mut frontier,
        ) {
            return Completion::Found { actions, stats };
        }
        stats.stored_states += 1;
    }
    if control.is_cancelled() {
        return Completion::Cancelled { stats };
    }
    let frontier = cohort(&frontier);
    if minimum > 0 && !frontier.is_empty() {
        let limits = Limits {
            cancelled: control.flag(),
            conflicts: Some(FAST_WORK.saturating_sub(stats.work_units()) / 3),
            deadline: Some(Instant::now() + Duration::from_secs(20)),
            bytes: SAT_BYTES,
        };
        if let Outcome::Found(actions) = continuous::solve(
            goal,
            placements + minimum,
            &frontier,
            control,
            &mut stats,
            limits,
        ) {
            return Completion::Found { actions, stats };
        }
    }
    let mut dfs = goal.occupied_count() < 24;
    let mut exact = Exact::new(&geometry, &target, control);
    for passes in minimum..placements {
        let horizon = placements + passes;
        if control.is_cancelled() {
            return Completion::Cancelled { stats };
        }
        let last = if horizon % 2 == 1 {
            Player::Black
        } else {
            Player::White
        };
        if !target.can_end(last) {
            continue;
        }
        if !dfs {
            let limits = Limits {
                cancelled: control.flag(),
                conflicts: None,
                deadline: Some(Instant::now() + SAT_SLICE),
                bytes: SAT_BYTES,
            };
            match continuous::solve(goal, horizon, &[], control, &mut stats, limits) {
                Outcome::Found(actions) => return Completion::Found { actions, stats },
                Outcome::Unsatisfiable => continue,
                // Backend time/memory limits switch methods, never end the job.
                Outcome::Interrupted => dfs = true,
            }
        }
        if control.is_cancelled() {
            return Completion::Cancelled { stats };
        }
        control.publish("dfs", horizon, stats);
        if let Some(actions) = exact.search(initial, passes, horizon, &mut stats) {
            return Completion::Found { actions, stats };
        }
    }
    if control.is_cancelled() {
        Completion::Cancelled { stats }
    } else {
        Completion::Unreachable { stats }
    }
}

use super::job::Job;
use crate::{Board, http::ApiError};
use std::{
    collections::{BTreeMap, HashMap, hash_map::RandomState},
    hash::BuildHasher,
    sync::Arc,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Mode {
    Complete,
    Bounded(usize),
}

pub(super) struct Registry {
    epoch: String,
    next: u64,
    jobs: BTreeMap<u64, Arc<Job>>,
    active: HashMap<Board, HashMap<Mode, u64>>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            epoch: format!("{:016x}", RandomState::new().hash_one(std::process::id())),
            next: 0,
            jobs: BTreeMap::new(),
            active: HashMap::new(),
        }
    }
}

impl Registry {
    pub fn get(&self, id: &str) -> Result<Arc<Job>, ApiError> {
        id.strip_prefix(&self.epoch)
            .and_then(|id| u64::from_str_radix(id, 16).ok())
            .and_then(|id| self.jobs.get(&id).cloned())
            .ok_or_else(|| {
                ApiError::new(
                    404,
                    "not_found",
                    "探索が見つからないか、保持期限が終了しました",
                )
            })
    }
    pub fn existing(&self, target: &Board, mode: Mode) -> Option<Arc<Job>> {
        let id = self.active.get(target)?.get(&mode)?;
        self.jobs
            .get(id)
            .filter(|job| job.status().active() && !job.control.is_cancelled())
            .cloned()
    }
    pub fn admit(&self) -> Result<(), ApiError> {
        if self.jobs.values().filter(|j| j.status().active()).count() >= 8 {
            Err(ApiError::new(
                429,
                "busy",
                "探索の待ち行列が満杯です。完了後に再試行してください",
            ))
        } else {
            Ok(())
        }
    }
    pub fn create(&mut self, target: Board, mode: Mode, active: bool) -> Arc<Job> {
        while self.jobs.len() >= 128 {
            let Some(id) = self
                .jobs
                .iter()
                .find(|(_, j)| !j.status().active())
                .map(|(&id, _)| id)
            else {
                break;
            };
            self.jobs.remove(&id);
        }
        self.next = self.next.checked_add(1).expect("job identifier space");
        let token = format!("{}{:016x}", self.epoch, self.next);
        let job = Arc::new(Job::new(self.next, token, target));
        if active {
            self.active
                .entry(job.target.clone())
                .or_default()
                .insert(mode, job.id);
        }
        self.jobs.insert(job.id, job.clone());
        job
    }
    pub fn finished(&mut self, job: &Job, mode: Mode) {
        if let Some(modes) = self.active.get_mut(&job.target) {
            if modes.get(&mode) == Some(&job.id) {
                modes.remove(&mode);
            }
            if modes.is_empty() {
                self.active.remove(&job.target);
            }
        }
        if matches!(mode, Mode::Bounded(_)) {
            self.jobs.remove(&job.id);
        }
    }

    pub fn cancel_all(&self) {
        for job in self.jobs.values() {
            job.cancel();
        }
    }
}

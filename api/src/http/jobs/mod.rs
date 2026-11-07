mod job;
mod registry;
mod routes;
mod status;
mod view;
mod worker;

use super::{ApiError, cache::Cache, response::SolveResponse};
use crate::Board;
use job::Job;
use registry::{Mode, Registry};
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

pub(super) use routes::{cancel, status, submit};

#[derive(Default)]
pub(super) struct Jobs {
    registry: Mutex<Registry>,
    cache: Mutex<Cache>,
}

impl Jobs {
    pub fn shutdown(&self) {
        self.registry.lock().expect("registry lock").cancel_all();
    }
    pub async fn bounded(
        self: &Arc<Self>,
        permits: Arc<Semaphore>,
        target: Board,
        max_states: usize,
    ) -> Result<SolveResponse, ApiError> {
        let mode = Mode::Bounded(max_states);
        let (job, permit) = {
            let mut registry = self.registry.lock().expect("registry lock");
            if let Some(result) = self.cache.lock().expect("cache lock").get(&target) {
                return Ok(result);
            }
            if let Some(job) = registry.existing(&target, mode) {
                (job, None)
            } else {
                let permit = permits.clone().try_acquire_owned().map_err(|_| {
                    ApiError::new(
                        429,
                        "busy",
                        "別の探索を実行中です。完了してから再試行してください",
                    )
                })?;
                (registry.create(target, mode, true), Some(permit))
            }
        };
        if let Some(permit) = permit {
            worker::spawn(self.clone(), permits, job.clone(), mode, Some(permit));
        }
        job.wait()
            .await?
            .ok_or_else(|| ApiError::new(409, "cancelled", "探索がキャンセルされました"))
    }

    fn complete(
        self: &Arc<Self>,
        permits: Arc<Semaphore>,
        target: Board,
    ) -> Result<view::JobView, ApiError> {
        let (job, reused) = self.prepare_complete(permits, target, true)?;
        Ok(job.view(reused))
    }

    pub async fn wait_complete(
        self: &Arc<Self>,
        permits: Arc<Semaphore>,
        target: Board,
    ) -> Result<SolveResponse, ApiError> {
        let (job, _) = self.prepare_complete(permits, target, false)?;
        job.wait()
            .await?
            .ok_or_else(|| ApiError::new(409, "cancelled", "探索がキャンセルされました"))
    }

    fn prepare_complete(
        self: &Arc<Self>,
        permits: Arc<Semaphore>,
        target: Board,
        queue: bool,
    ) -> Result<(Arc<Job>, bool), ApiError> {
        let (job, permit) = {
            let mut registry = self.registry.lock().expect("registry lock");
            if let Some(result) = self.cache.lock().expect("cache lock").get(&target) {
                let job = registry.create(target, Mode::Complete, false);
                job.finish(Ok(Some(result)));
                return Ok((job, true));
            }
            if let Some(job) = registry.existing(&target, Mode::Complete) {
                return Ok((job, true));
            }
            registry.admit()?;
            let permit = if queue {
                None
            } else {
                Some(permits.clone().try_acquire_owned().map_err(|_| {
                    ApiError::new(
                        429,
                        "busy",
                        "別の探索を実行中です。完了してから再試行してください",
                    )
                })?)
            };
            (registry.create(target, Mode::Complete, true), permit)
        };
        worker::spawn(self.clone(), permits, job.clone(), Mode::Complete, permit);
        Ok((job, false))
    }
}

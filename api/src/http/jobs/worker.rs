use super::{Jobs, job::Job, registry::Mode};
use crate::http::{ApiError, service};
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

pub(super) fn spawn(
    jobs: Arc<Jobs>,
    permits: Arc<Semaphore>,
    job: Arc<Job>,
    mode: Mode,
    permit: Option<OwnedSemaphorePermit>,
) {
    tokio::spawn(async move {
        let permit = match permit {
            Some(permit) => Some(permit),
            None => acquire(&permits, &job).await,
        };
        let Some(permit) = permit else {
            job.finish(Ok(None));
            jobs.registry
                .lock()
                .expect("registry lock")
                .finished(&job, mode);
            return;
        };
        // A queued search may already have been proved by another request.
        let cached = jobs.cache.lock().expect("cache lock").get(&job.target);
        if let Some(response) = cached {
            drop(permit);
            job.finish(Ok(Some(response)));
            jobs.registry
                .lock()
                .expect("registry lock")
                .finished(&job, mode);
            return;
        }
        if !job.start() {
            job.finish(Ok(None));
            jobs.registry
                .lock()
                .expect("registry lock")
                .finished(&job, mode);
            return;
        }
        let executing = job.clone();
        let result = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            match mode {
                Mode::Complete => service::complete(executing.target.clone(), &executing.control),
                Mode::Bounded(limit) => service::solve(executing.target.clone(), limit).map(Some),
            }
        })
        .await
        .unwrap_or_else(|_| {
            Err(ApiError::new(
                500,
                "internal_error",
                "探索処理でエラーが発生しました",
            ))
        });
        if let Ok(Some(ref response)) = result {
            jobs.cache
                .lock()
                .expect("cache lock")
                .insert(&job.target, response);
        }
        job.finish(result);
        jobs.registry
            .lock()
            .expect("registry lock")
            .finished(&job, mode);
    });
}

async fn acquire(permits: &Arc<Semaphore>, job: &Job) -> Option<OwnedSemaphorePermit> {
    let mut changed = job.subscribe();
    loop {
        if job.control.is_cancelled() {
            return None;
        }
        tokio::select! {
            permit = permits.clone().acquire_owned() => return permit.ok(),
            _ = changed.changed() => {}
        }
    }
}

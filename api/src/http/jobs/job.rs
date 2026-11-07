use super::{
    status::Status,
    view::{JobView, ProgressView},
};
use crate::http::{
    ApiError,
    response::{SolveResponse, Stats},
};
use crate::{Board, SearchControl};
use std::{sync::Mutex, time::Instant};
use tokio::sync::watch;

struct Data {
    status: Status,
    result: Option<SolveResponse>,
    error: Option<ApiError>,
}

pub(super) struct Job {
    pub id: u64,
    token: String,
    pub target: Board,
    pub control: SearchControl,
    created: Instant,
    data: Mutex<Data>,
    changed: watch::Sender<()>,
}

impl Job {
    pub fn new(id: u64, token: String, target: Board) -> Self {
        Self {
            id,
            token,
            target,
            control: SearchControl::default(),
            created: Instant::now(),
            data: Mutex::new(Data {
                status: Status::Queued,
                result: None,
                error: None,
            }),
            changed: watch::channel(()).0,
        }
    }
    pub fn status(&self) -> Status {
        self.data.lock().expect("job lock").status
    }
    pub fn subscribe(&self) -> watch::Receiver<()> {
        self.changed.subscribe()
    }
    pub fn start(&self) -> bool {
        let mut data = self.data.lock().expect("job lock");
        if !data.status.active() || self.control.is_cancelled() {
            return false;
        }
        data.status = Status::Running;
        self.changed.send_replace(());
        true
    }
    pub fn cancel(&self) {
        let mut data = self.data.lock().expect("job lock");
        if !data.status.active() {
            return;
        }
        self.control.cancel();
        if data.status == Status::Queued {
            data.status = Status::Cancelled;
        }
        self.changed.send_replace(());
    }
    pub fn finish(&self, result: Result<Option<SolveResponse>, ApiError>) {
        let mut data = self.data.lock().expect("job lock");
        if !data.status.active() {
            return;
        }
        match result {
            Ok(Some(result)) => {
                data.status = Status::Completed;
                data.result = Some(result);
            }
            Ok(None) => {
                data.status = Status::Cancelled;
            }
            Err(error) => {
                data.status = Status::Failed;
                data.error = Some(error);
            }
        }
        self.changed.send_replace(());
    }
    pub async fn wait(&self) -> Result<Option<SolveResponse>, ApiError> {
        let mut changes = self.subscribe();
        loop {
            {
                let data = self.data.lock().expect("job lock");
                if !data.status.active() {
                    return data
                        .error
                        .clone()
                        .map_or_else(|| Ok(data.result.clone()), Err);
                }
            }
            changes
                .changed()
                .await
                .map_err(|_| ApiError::new(500, "internal_error", "探索通知が終了しました"))?;
        }
    }
    pub fn view(&self, reused: bool) -> JobView {
        let data = self.data.lock().expect("job lock");
        let progress = self.control.progress();
        let mut result = data.result.clone();
        if reused && let Some(ref mut result) = result {
            result.stats.cache_hit = true;
            result.stats.elapsed_ms = 0.0;
        }
        let phase = match data.status {
            Status::Completed => "done",
            Status::Cancelled => "cancelled",
            Status::Failed => "failed",
            _ => progress.phase,
        };
        let mut statistics = result
            .as_ref()
            .map(|r| r.stats.clone())
            .unwrap_or_else(|| Stats::new(progress.stats, 0.0));
        statistics.elapsed_ms = self.created.elapsed().as_secs_f64() * 1000.0;
        JobView {
            id: self.token.clone(),
            status: data.status.name(),
            reused,
            progress: ProgressView {
                phase,
                horizon: progress.horizon,
                stats: statistics,
            },
            result,
            error: data.error.as_ref().map(|e| e.message().to_owned()),
        }
    }
}

use super::response::SolveResponse;
use crate::Board;
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
};

const MAX_ENTRIES: usize = 128;
const MAX_BYTES: usize = 16 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Cache {
    entries: HashMap<Board, (Arc<SolveResponse>, usize)>,
    order: VecDeque<Board>,
    bytes: usize,
}

impl Cache {
    pub fn get(&mut self, target: &Board) -> Option<SolveResponse> {
        let (response, _) = self.entries.get(target)?;
        let mut result = response.as_ref().clone();
        result.stats.cache_hit = true;
        result.stats.elapsed_ms = 0.0;
        self.order.retain(|key| key != target);
        self.order.push_back(target.clone());
        Some(result)
    }

    pub fn insert(&mut self, target: &Board, response: &SolveResponse) {
        if target.size() > 8 || !matches!(response.status, "found" | "unreachable") {
            return;
        }
        let bytes = serde_json::to_vec(response)
            .expect("serializable solution")
            .len();
        if bytes > MAX_BYTES {
            return;
        }
        self.remove(target);
        while self.entries.len() >= MAX_ENTRIES || self.bytes + bytes > MAX_BYTES {
            let Some(key) = self.order.front().cloned() else {
                break;
            };
            self.remove(&key);
        }
        self.bytes += bytes;
        self.order.push_back(target.clone());
        self.entries
            .insert(target.clone(), (Arc::new(response.clone()), bytes));
    }

    fn remove(&mut self, key: &Board) {
        if let Some((_, bytes)) = self.entries.remove(key) {
            self.bytes -= bytes;
        }
        self.order.retain(|item| item != key);
    }
}

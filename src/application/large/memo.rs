use std::collections::HashMap;

struct Entry {
    snapshot: Box<[u64]>,
    remaining: usize,
}

/// Completed failures only. Full snapshots verify every hash hit exactly.
pub(super) struct Memo {
    entries: HashMap<u64, Entry>,
    capacity: usize,
}

impl Memo {
    pub fn new(words: usize, max_states: usize) -> Self {
        // ~16 MiB including a conservative allowance for table metadata.
        let capacity = (16 * 1024 * 1024 / (words * 8 + 64)).min(max_states);
        Self {
            entries: HashMap::new(),
            capacity,
        }
    }

    pub fn lookup(&self, hash: u64, snapshot: &[u64], remaining: usize) -> Option<bool> {
        self.entries
            .get(&hash)
            .filter(|entry| entry.remaining >= remaining && entry.snapshot.as_ref() == snapshot)
            .map(|entry| entry.remaining != usize::MAX)
    }

    pub fn record(&mut self, hash: u64, snapshot: &[u64], remaining: usize, cutoff: bool) {
        let remaining = if cutoff { remaining } else { usize::MAX };
        if let Some(entry) = self.entries.get_mut(&hash) {
            if entry.snapshot.as_ref() == snapshot {
                entry.remaining = entry.remaining.max(remaining);
            }
        } else if self.entries.len() < self.capacity {
            self.entries.insert(
                hash,
                Entry {
                    snapshot: snapshot.into(),
                    remaining,
                },
            );
        }
    }
}

//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_mempool_private.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_mempool_private.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Thread-safe mempool iteration internals. Omission: upstream iterates
//! raw pool chunks; here chunks are modelled as vectors of item ids and
//! chunk claiming is an atomic counter (same lock-less protocol).
use std::sync::atomic::{AtomicUsize, Ordering};

/// A mempool modelled as chunks of items (pool must allow iteration).
#[derive(Clone, Debug)]
pub struct BliMempool<T> { pub chunks: Vec<Vec<T>> }
/// Per-iterator state over one chunk at a time.
#[derive(Clone, Debug, Default)]
pub struct BliMempoolIter { pub chunk: usize, pub index_in_chunk: usize }
pub struct BliMempoolThreadsafeIter {
    pub iter: BliMempoolIter,
    /// Shared next-chunk counter claimed lock-lessly by iterators.
    pub cur_chunk_shared: std::sync::Arc<AtomicUsize>,
}
pub struct ParallelMempoolTaskData {
    pub ts_iter: BliMempoolThreadsafeIter,
    /// Thread-local storage slot (upstream `TaskParallelTLS`).
    pub tls: Option<Box<dyn std::any::Any + Send>>,
}
/// Create `iter_num` iterators, each to walk its own chunk at a time.
pub fn mempool_iter_threadsafe_create(iter_num: usize) -> Vec<ParallelMempoolTaskData> {
    let shared = std::sync::Arc::new(AtomicUsize::new(0));
    (0..iter_num).map(|_| ParallelMempoolTaskData {
        ts_iter: BliMempoolThreadsafeIter {
            iter: BliMempoolIter { chunk: usize::MAX, index_in_chunk: 0 },
            cur_chunk_shared: shared.clone(),
        },
        tls: None,
    }).collect()
}
pub fn mempool_iter_threadsafe_destroy(_iter_arr: Vec<ParallelMempoolTaskData>) {}
/// Next item, claiming a fresh chunk from the shared counter when the
/// current chunk is exhausted. Returns `(chunk, index)` coordinates.
pub fn mempool_iter_threadsafe_step<T>(ts_iter: &mut BliMempoolThreadsafeIter,
                                       pool: &BliMempool<T>) -> Option<(usize, usize)> {
    loop {
        if ts_iter.iter.chunk == usize::MAX
            || ts_iter.iter.index_in_chunk >= pool.chunks[ts_iter.iter.chunk].len() {
            // Threaded section: claim next chunk lock-lessly.
            let next = ts_iter.cur_chunk_shared.fetch_add(1, Ordering::SeqCst);
            if next >= pool.chunks.len() { return None; }
            ts_iter.iter.chunk = next;
            ts_iter.iter.index_in_chunk = 0;
            if pool.chunks[next].is_empty() { continue; }
        }
        let pos = (ts_iter.iter.chunk, ts_iter.iter.index_in_chunk);
        ts_iter.iter.index_in_chunk += 1;
        return Some(pos);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn threaded_iter_covers_all() {
        let pool = BliMempool { chunks: vec![vec![1, 2], vec![3]] };
        let mut iters = mempool_iter_threadsafe_create(2);
        let mut seen = Vec::new();
        for data in &mut iters {
            while let Some((c, i)) = mempool_iter_threadsafe_step(&mut data.ts_iter, &pool) {
                seen.push(pool.chunks[c][i]);
            }
        }
        seen.sort();
        assert_eq!(seen, vec![1, 2, 3]);
        mempool_iter_threadsafe_destroy(iters);
    }
}

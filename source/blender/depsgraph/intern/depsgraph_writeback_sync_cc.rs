//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_writeback_sync.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_writeback_sync.cc";
pub const ORIGINAL_LINES: usize = 29;
pub const STATUS: &str = "written";

use std::sync::Mutex;

/// Whether evaluated data is written back to originals synchronously.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SyncWriteback {
    #[default]
    No,
    Yes,
}

/// The slice of graph state the writeback queue needs.
#[derive(Debug, Default)]
pub struct DepsgraphState {
    pub is_active: bool,
    pub sync_writeback: SyncWriteback,
}

/// Queue of callbacks to run when synchronising evaluated data back to
/// the original data-blocks.
#[derive(Default)]
pub struct SyncWritebackQueue {
    callbacks: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
}
impl SyncWritebackQueue {
    pub fn new() -> Self { Self::default() }

    /// Queue `callback`, unless the graph is inactive or synchronous
    /// writeback is disabled, in which case it is dropped unrun.
    pub fn add<F>(&self, graph: &DepsgraphState, callback: F) -> bool
    where
        F: FnOnce() + Send + 'static,
    {
        if !graph.is_active || graph.sync_writeback == SyncWriteback::No {
            return false;
        }
        self.callbacks.lock().unwrap().push(Box::new(callback));
        true
    }
    pub fn len(&self) -> usize { self.callbacks.lock().unwrap().len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    /// Run and clear all queued callbacks, in submission order.
    pub fn drain(&self) -> usize {
        let callbacks: Vec<_> = std::mem::take(&mut *self.callbacks.lock().unwrap());
        let count = callbacks.len();
        for cb in callbacks { cb(); }
        count
    }
    pub fn clear(&self) { self.callbacks.lock().unwrap().clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    #[test]
    fn gated_by_active_and_mode() {
        let q = SyncWritebackQueue::new();
        let counter = std::sync::Arc::new(AtomicUsize::new(0));
        let inactive = DepsgraphState { is_active: false, sync_writeback: SyncWriteback::Yes };
        let disabled = DepsgraphState { is_active: true, sync_writeback: SyncWriteback::No };
        let enabled = DepsgraphState { is_active: true, sync_writeback: SyncWriteback::Yes };
        assert!(!q.add(&inactive, || {}));
        assert!(!q.add(&disabled, || {}));
        let c = counter.clone();
        assert!(q.add(&enabled, move || { c.fetch_add(1, Ordering::SeqCst); }));
        assert_eq!(q.len(), 1);
        assert_eq!(q.drain(), 1);
        assert_eq!(counter.load(Ordering::SeqCst), 1);
        assert!(q.is_empty());
    }
}

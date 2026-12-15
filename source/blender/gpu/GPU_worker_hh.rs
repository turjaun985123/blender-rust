//! Rust port of upstream Blender file `source/blender/gpu/GPU_worker.hh`.
//! Upstream commit: 7d892b4e. Background GPU work queue with priorities and cancellation.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_worker.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: worker threads and per-thread GPU contexts omitted; queue logic is CPU";

use std::collections::VecDeque;

pub type WorkId = u64;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum WorkPriority { #[default] Normal = 0, High = 1 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextType { #[default] Main, PerThread }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkItem {
    pub id: WorkId,
    /// Opaque payload handle (upstream passes a void pointer).
    pub payload: u64,
    pub priority: WorkPriority,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkerAction {
    Create { threads_count: u32, context_type: ContextType },
    Push { id: WorkId, priority: WorkPriority },
    Cancel { id: WorkId, cancelled: bool },
    Run { id: WorkId },
    Shutdown { dropped: usize },
}

/// Work queue mirror. Execution is pumped explicitly (`run_next`)
/// instead of on threads; the callback receives payload handles.
#[derive(Clone, Debug)]
pub struct GpuWorker {
    pub threads_count: u32,
    pub context_type: ContextType,
    pub queue: VecDeque<WorkItem>,
    next_id: WorkId,
    pub actions: Vec<WorkerAction>,
}
impl GpuWorker {
    pub fn new(threads_count: u32, context_type: ContextType) -> Self {
        Self {
            threads_count: threads_count.max(1), context_type,
            queue: VecDeque::new(), next_id: 1,
            actions: vec![WorkerAction::Create {
                threads_count: threads_count.max(1), context_type }],
        }
    }
    pub fn push_work(&mut self, payload: u64, priority: WorkPriority) -> WorkId {
        let id = self.next_id;
        self.next_id += 1;
        let item = WorkItem { id, payload, priority };
        // High-priority work jumps ahead of queued normal work.
        if priority == WorkPriority::High {
            let pos = self.queue.iter()
                .position(|w| w.priority == WorkPriority::Normal)
                .unwrap_or(self.queue.len());
            self.queue.insert(pos, item);
        } else {
            self.queue.push_back(item);
        }
        self.actions.push(WorkerAction::Push { id, priority });
        id
    }
    pub fn cancel_work(&mut self, id: WorkId) -> bool {
        let before = self.queue.len();
        self.queue.retain(|w| w.id != id);
        let cancelled = self.queue.len() != before;
        self.actions.push(WorkerAction::Cancel { id, cancelled });
        cancelled
    }
    pub fn is_empty(&self) -> bool { self.queue.is_empty() }
    pub fn len(&self) -> usize { self.queue.len() }
    /// Run one queued item through the callback (thread body mirror).
    pub fn run_next(&mut self, callback: &mut dyn FnMut(u64)) -> bool {
        match self.queue.pop_front() {
            Some(item) => {
                self.actions.push(WorkerAction::Run { id: item.id });
                callback(item.payload);
                true
            }
            None => false,
        }
    }
    pub fn run_all(&mut self, callback: &mut dyn FnMut(u64)) -> usize {
        let mut ran = 0;
        while self.run_next(callback) { ran += 1; }
        ran
    }
    pub fn shutdown(&mut self) {
        let dropped = self.queue.len();
        self.queue.clear();
        self.actions.push(WorkerAction::Shutdown { dropped });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn priority_and_cancel() {
        let mut worker = GpuWorker::new(2, ContextType::PerThread);
        let low = worker.push_work(10, WorkPriority::Normal);
        worker.push_work(20, WorkPriority::High);
        let dropped = worker.push_work(30, WorkPriority::Normal);
        assert!(worker.cancel_work(dropped));
        assert!(!worker.cancel_work(999));
        let mut seen = Vec::new();
        worker.run_all(&mut |payload| seen.push(payload));
        assert_eq!(seen, vec![20, 10]);
        assert!(worker.is_empty());
        let _ = low;
    }
}

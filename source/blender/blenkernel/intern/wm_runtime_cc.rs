//! Window-manager runtime ownership and teardown.
//!
//! The upstream file only constructs the report list and, in the
//! destructors, releases every runtime collection in a fixed order.
//! Here each collection is an owned `Vec`/`Option`, so dropping the
//! struct performs the same releases; the explicit `shutdown` method
//! mirrors the upstream order and records it for callers/tests that
//! need deterministic teardown before the value itself is dropped.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/wm_runtime.cc";
pub const ORIGINAL_LINES: usize = 77;
pub const STATUS: &str = "written-partial: concrete wmOperator/wmTimer/wmKeyConfig/wmDrag/UndoStack/wmMsgBus/TaskPool/IME types are local stand-ins; task pools drained synchronously instead of via BLI_task_pool";

use std::collections::HashMap;

/// Report-list flag verified in `BKE_report.hh`: keep reports stored.
pub const RPT_STORE: i32 = 1 << 1;

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub level: i32,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct ReportList {
    pub flags: i32,
    pub reports: Vec<Report>,
}

impl ReportList {
    pub fn new(flags: i32) -> Self {
        Self { flags, reports: Vec::new() }
    }
    pub fn push(&mut self, level: i32, message: impl Into<String>) {
        if self.flags & RPT_STORE != 0 {
            self.reports.push(Report { level, message: message.into() });
        }
    }
    pub fn clear(&mut self) {
        self.reports.clear();
    }
}

/// Stand-in for an owned runtime object whose release is observable.
#[derive(Debug)]
pub struct RuntimeObject {
    pub name: String,
    pub released: bool,
}

impl RuntimeObject {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), released: false }
    }
    fn release(&mut self) {
        self.released = true;
    }
}

#[derive(Debug, Default)]
pub struct TaskPool {
    pub pending: Vec<String>,
    pub completed: Vec<String>,
}

impl TaskPool {
    /// Drain queued work, mirroring work-and-wait before freeing a pool.
    pub fn work_and_wait(&mut self) {
        self.completed.append(&mut self.pending);
    }
}

#[derive(Debug, Default)]
pub struct WindowManagerRuntime {
    pub reports: ReportList,
    pub notifier_queue: Vec<RuntimeObject>,
    pub operators: Vec<RuntimeObject>,
    pub cursor_overlays: Vec<RuntimeObject>,
    pub timers: Vec<RuntimeObject>,
    pub keyconfigs: Vec<RuntimeObject>,
    pub drags: Vec<RuntimeObject>,
    pub undo_stack: Option<Box<RuntimeObject>>,
    pub message_bus: Option<Box<RuntimeObject>>,
    pub job_task_pools: HashMap<u8, TaskPool>,
}

impl WindowManagerRuntime {
    pub fn new() -> Self {
        Self { reports: ReportList::new(RPT_STORE), ..Self::default() }
    }

    /// Release everything in the upstream destructor's order and return
    /// the names of the stages that actually held data, in that order.
    /// Safe to call repeatedly: later calls find empty collections.
    pub fn shutdown(&mut self) -> Vec<&'static str> {
        let mut stages = Vec::new();
        if !self.reports.reports.is_empty() {
            stages.push("reports");
        }
        self.reports.clear();
        // Notifier and cursor-overlay lists are freed without running
        // element destructors upstream; here that is just dropping them.
        if !self.notifier_queue.is_empty() {
            stages.push("notifier_queue");
        }
        self.notifier_queue.clear();
        if release_all(&mut self.operators) {
            stages.push("operators");
        }
        if !self.cursor_overlays.is_empty() {
            stages.push("cursor_overlays");
        }
        self.cursor_overlays.clear();
        // Timers without a window still need freeing on exit.
        if release_all(&mut self.timers) {
            stages.push("timers");
        }
        if release_all(&mut self.keyconfigs) {
            stages.push("keyconfigs");
        }
        if release_all(&mut self.drags) {
            stages.push("drags");
        }
        if let Some(mut undo) = self.undo_stack.take() {
            undo.release();
            stages.push("undo_stack");
        }
        if let Some(mut bus) = self.message_bus.take() {
            bus.release();
            stages.push("message_bus");
        }
        if !self.job_task_pools.is_empty() {
            for pool in self.job_task_pools.values_mut() {
                pool.work_and_wait();
            }
            self.job_task_pools.clear();
            stages.push("job_task_pools");
        }
        stages
    }

    pub fn is_empty(&self) -> bool {
        self.reports.reports.is_empty()
            && self.notifier_queue.is_empty()
            && self.operators.is_empty()
            && self.cursor_overlays.is_empty()
            && self.timers.is_empty()
            && self.keyconfigs.is_empty()
            && self.drags.is_empty()
            && self.undo_stack.is_none()
            && self.message_bus.is_none()
            && self.job_task_pools.is_empty()
    }
}

fn release_all(list: &mut Vec<RuntimeObject>) -> bool {
    // Upstream pops from the head until empty.
    let had = !list.is_empty();
    while !list.is_empty() {
        let mut object = list.remove(0);
        object.release();
    }
    had
}

#[derive(Debug, Default)]
pub struct WindowRuntime {
    pub ime_data: Option<Box<RuntimeObject>>,
    pub event_queue: Vec<RuntimeObject>,
}

impl WindowRuntime {
    /// The event queue must already be drained when a window goes away;
    /// IME data, when present, is released here.
    pub fn shutdown(&mut self) -> Result<(), &'static str> {
        if let Some(mut ime) = self.ime_data.take() {
            ime.release();
        }
        if self.event_queue.is_empty() {
            Ok(())
        } else {
            Err("event_queue not empty at window runtime shutdown")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_are_stored_only_with_store_flag() {
        let mut runtime = WindowManagerRuntime::new();
        assert_eq!(runtime.reports.flags, RPT_STORE);
        runtime.reports.push(1, "hello");
        assert_eq!(runtime.reports.reports.len(), 1);
        let mut unstored = ReportList::new(0);
        unstored.push(1, "dropped");
        assert!(unstored.reports.is_empty());
    }

    #[test]
    fn shutdown_releases_in_order_and_is_idempotent() {
        let mut runtime = WindowManagerRuntime::new();
        runtime.reports.push(1, "x");
        runtime.operators.push(RuntimeObject::new("op"));
        runtime.timers.push(RuntimeObject::new("timer"));
        runtime.undo_stack = Some(Box::new(RuntimeObject::new("undo")));
        let mut pool = TaskPool::default();
        pool.pending.push("job".to_string());
        runtime.job_task_pools.insert(3, pool);
        assert_eq!(
            runtime.shutdown(),
            vec!["reports", "operators", "timers", "undo_stack", "job_task_pools"]
        );
        assert!(runtime.is_empty());
        assert!(runtime.shutdown().is_empty());
    }

    #[test]
    fn window_runtime_requires_drained_event_queue() {
        let mut window = WindowRuntime::default();
        window.ime_data = Some(Box::new(RuntimeObject::new("ime")));
        assert!(window.shutdown().is_ok());
        window.event_queue.push(RuntimeObject::new("event"));
        assert!(window.shutdown().is_err());
    }
}

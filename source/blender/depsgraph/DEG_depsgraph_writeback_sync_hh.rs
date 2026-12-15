//! Deferred writeback to original data-blocks. Tasks queued during
//! evaluation run afterwards, only while the depsgraph is active,
//! because they may add ID relations (non-atomic user counts).

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/DEG_depsgraph_writeback_sync.hh";
pub const ORIGINAL_LINES: usize = 34;
pub const STATUS: &str = "written";

/// Minimal depsgraph state relevant to writeback: activity plus the
/// queued tasks. Tasks are boxed closures, run in queue order.
#[derive(Default)]
pub struct Depsgraph {
    pub is_active: bool,
    pub is_evaluating: bool,
    queue: Vec<Box<dyn FnOnce() + Send>>,
}

impl Depsgraph {
    pub fn new(is_active: bool) -> Self {
        Self { is_active, is_evaluating: false, queue: Vec::new() }
    }
    pub fn pending_writebacks(&self) -> usize {
        self.queue.len()
    }
    /// Run queued writebacks if active; returns how many ran.
    /// Inactive graphs drop their queue without running it.
    pub fn flush_writebacks(&mut self) -> usize {
        let tasks = std::mem::take(&mut self.queue);
        if !self.is_active {
            return 0;
        }
        let count = tasks.len();
        for task in tasks {
            task();
        }
        count
    }
}

pub mod sync_writeback {
    use super::Depsgraph;

    /// Queue a task to run after evaluation finishes (active only).
    pub fn add(depsgraph: &mut Depsgraph, task: impl FnOnce() + Send + 'static) {
        depsgraph.queue.push(Box::new(task));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn tasks_run_in_order_when_active() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut dg = Depsgraph::new(true);
        for i in 0..3 {
            let log = Arc::clone(&log);
            sync_writeback::add(&mut dg, move || log.lock().unwrap().push(i));
        }
        assert_eq!(dg.pending_writebacks(), 3);
        assert_eq!(dg.flush_writebacks(), 3);
        assert_eq!(*log.lock().unwrap(), vec![0, 1, 2]);
        assert_eq!(dg.pending_writebacks(), 0);
    }

    #[test]
    fn inactive_graph_drops_tasks() {
        let ran = Arc::new(Mutex::new(false));
        let mut dg = Depsgraph::new(false);
        let flag = Arc::clone(&ran);
        sync_writeback::add(&mut dg, move || *flag.lock().unwrap() = true);
        assert_eq!(dg.flush_writebacks(), 0);
        assert!(!*ran.lock().unwrap());
    }
}

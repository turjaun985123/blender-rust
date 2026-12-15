//! Rust port of upstream Blender file `intern/cycles/test/util_task_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_task_test.cpp";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: TBB task scheduler replaced by std threads with work queue";

//! TaskPool execution counting (util/task.h).
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
pub struct TaskScheduler;
static NUM_THREADS: AtomicUsize = AtomicUsize::new(0);
impl TaskScheduler {
    pub fn init(num_threads: usize) {
        NUM_THREADS.store(if num_threads == 0 {
            std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
        } else { num_threads }, Ordering::Relaxed);
    }
    pub fn exit() { NUM_THREADS.store(0, Ordering::Relaxed); }
    pub fn num_threads() -> usize { NUM_THREADS.load(Ordering::Relaxed) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary { pub num_tasks_handled: usize }
pub struct TaskPool {
    tasks: Vec<Box<dyn FnOnce() + Send>>,
}
impl Default for TaskPool { fn default() -> Self { Self::new() } }
impl TaskPool {
    pub fn new() -> Self { Self { tasks: Vec::new() } }
    pub fn push<F: FnOnce() + Send + 'static>(&mut self, f: F) {
        self.tasks.push(Box::new(f));
    }
    pub fn wait_work(&mut self) -> Summary {
        let tasks = std::mem::take(&mut self.tasks);
        let total = tasks.len();
        let queue = Arc::new(Mutex::new(tasks.into_iter().collect::<std::collections::VecDeque<_>>()));
        let handled = Arc::new(AtomicUsize::new(0));
        let workers = TaskScheduler::num_threads().max(1).min(total.max(1));
        let threads: Vec<_> = (0..workers).map(|_| {
            let (queue, handled) = (queue.clone(), handled.clone());
            std::thread::spawn(move || loop {
                let task = queue.lock().unwrap().pop_front();
                match task {
                    Some(t) => { t(); handled.fetch_add(1, Ordering::Relaxed); }
                    None => break,
                }
            })
        }).collect();
        for t in threads { t.join().unwrap(); }
        Summary { num_tasks_handled: handled.load(Ordering::Relaxed) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run_once() {
        TaskScheduler::init(0);
        let mut pool = TaskPool::new();
        for _ in 0..100 { pool.push(|| {}); }
        let summary = pool.wait_work();
        TaskScheduler::exit();
        assert_eq!(summary.num_tasks_handled, 100);
    }
    #[test] fn basic() { run_once(); }
    #[test] fn multiple_times() {
        // Upstream loops 1000 times; same shape, fewer iterations would
        // weaken it, so keep the count.
        for _ in 0..1000 { run_once(); }
    }
}

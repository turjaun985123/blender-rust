//! Multithreaded task consumer with single-threaded fallback.
//! Note: no bpy here — also used by fbx2json/json2fbx scripts.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/fbx_utils_threading.py";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written";

/// For debugging/profiling; can be forced off by callers of `new_cpu_bound`.
pub const MULTITHREADING_ENABLED: bool = true;

pub fn get_cpu_count() -> usize {
    // std::thread::available_parallelism reflects CPU affinity/cgroup limits,
    // like os.sched_getaffinity in the original; fall back to 1.
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

type Task = Box<dyn FnOnce() + Send + 'static>;

struct Queue {
    tasks: VecDeque<Option<Task>>, // None = shut-down sentinel
    queued: usize,
}

/// Helper encapsulating running a function on separate threads, with
/// lazy thread startup: a new consumer thread starts only when the queue
/// grows beyond `max_queue_per_consumer * current_consumers`.
pub struct MultiThreadedTaskConsumer {
    queue: Arc<(Mutex<Queue>, Condvar)>,
    handles: Vec<JoinHandle<Result<(), String>>>,
    max_consumer_threads: usize,
    max_queue_per_consumer: usize,
    shutting_down: bool,
}

impl MultiThreadedTaskConsumer {
    pub fn new(max_consumer_threads: usize, max_queue_per_consumer: usize) -> Self {
        assert!(MULTITHREADING_ENABLED);
        Self {
            queue: Arc::new((Mutex::new(Queue { tasks: VecDeque::new(), queued: 0 }), Condvar::new())),
            handles: Vec::new(),
            max_consumer_threads,
            max_queue_per_consumer,
            shutting_down: false,
        }
    }

    fn spawn_consumer(&mut self) {
        let queue = Arc::clone(&self.queue);
        self.handles.push(std::thread::spawn(move || -> Result<(), String> {
            loop {
                let task = {
                    let (lock, cvar) = &*queue;
                    let mut q = lock.lock().unwrap();
                    loop {
                        if let Some(t) = q.tasks.pop_front() {
                            q.queued = q.queued.saturating_sub(1);
                            break t;
                        }
                        q = cvar.wait(q).unwrap();
                    }
                };
                match task {
                    None => {
                        // Propagate shut-down to the other consumers.
                        let (lock, cvar) = &*queue;
                        lock.lock().unwrap().tasks.push_back(None);
                        cvar.notify_one();
                        return Ok(());
                    }
                    Some(task) => {
                        // A panicking task stops all consumers (sentinel
                        // propagation in the original's finally block).
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
                        if result.is_err() {
                            let (lock, cvar) = &*queue;
                            lock.lock().unwrap().tasks.push_back(None);
                            cvar.notify_one();
                            return Err("consumer task panicked".to_string());
                        }
                    }
                }
            }
        }));
    }

    /// Schedule `task`; consumer threads start lazily as the queue grows.
    pub fn schedule<F: FnOnce() + Send + 'static>(&mut self, task: F) {
        if self.shutting_down {
            panic!("Cannot schedule new tasks after shutdown");
        }
        let queued = {
            let (lock, cvar) = &*self.queue;
            let mut q = lock.lock().unwrap();
            q.tasks.push_back(Some(Box::new(task)));
            q.queued += 1;
            let n = q.queued;
            cvar.notify_one();
            n
        };
        let current = self.handles.len();
        if current < self.max_consumer_threads
            && queued > self.max_queue_per_consumer * current
        {
            self.spawn_consumer();
        }
    }

    /// Signal shut-down, wait for all scheduled tasks, propagate the first
    /// consumer error. Equivalent to exiting the original context manager.
    pub fn shutdown(mut self) -> Result<(), String> {
        self.shutting_down = true;
        {
            let (lock, cvar) = &*self.queue;
            lock.lock().unwrap().tasks.push_back(None);
            cvar.notify_one();
        }
        let mut first_err = None;
        for handle in self.handles.drain(..) {
            match handle.join() {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    if first_err.is_none() {
                        first_err = Some(e);
                    }
                }
                Err(_) => {
                    if first_err.is_none() {
                        first_err = Some("consumer thread panicked".to_string());
                    }
                }
            }
        }
        match first_err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    /// Thread budget for CPU-bound work: CPUs minus other threads in use,
    /// capped at `hard_max_threads` (default 32, matching the original).
    /// Returns None when single-threaded fallback should be used.
    pub fn cpu_bound_max_threads(other_cpu_bound_threads_in_use: i64, hard_max_threads: usize) -> Option<usize> {
        if !MULTITHREADING_ENABLED {
            return None;
        }
        let max = get_cpu_count() as i64 - other_cpu_bound_threads_in_use;
        let max = max.min(hard_max_threads as i64);
        if max > 0 {
            Some(max as usize)
        } else {
            None
        }
    }
}

/// Run `schedule_all` with a scheduler closure: tasks run on consumer
/// threads when possible, otherwise immediately on the calling thread
/// (the original's nullcontext fallback). Waits for completion and
/// propagates consumer errors before returning.
pub fn new_cpu_bound<S>(other_cpu_bound_threads_in_use: i64, hard_max_threads: usize, schedule_all: S) -> Result<(), String>
where
    S: FnOnce(&mut dyn FnMut(Task)),
{
    match MultiThreadedTaskConsumer::cpu_bound_max_threads(other_cpu_bound_threads_in_use, hard_max_threads) {
        Some(max_threads) => {
            let mut consumer = MultiThreadedTaskConsumer::new(max_threads, 5);
            {
                let mut sched = |task: Task| consumer.schedule(task);
                schedule_all(&mut sched);
            }
            consumer.shutdown()
        }
        None => {
            let mut sched = |task: Task| task();
            schedule_all(&mut sched);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    #[test]
    fn runs_all_tasks() {
        let counter = Arc::new(AtomicUsize::new(0));
        let c = Arc::clone(&counter);
        new_cpu_bound(1, 32, move |sched: &mut dyn FnMut(Box<dyn FnOnce() + Send>)| {
            for _ in 0..50 {
                let c = Arc::clone(&c);
                sched(Box::new(move || { c.fetch_add(1, Ordering::SeqCst); }));
            }
        }).unwrap();
        assert_eq!(counter.load(Ordering::SeqCst), 50);
        assert!(get_cpu_count() >= 1);
        // Forcing other threads >= CPUs + 5 gives the single-thread path
        // only when that exceeds the CPU count; budget math itself:
        assert_eq!(MultiThreadedTaskConsumer::cpu_bound_max_threads(10_000, 32), None);
    }
}

//! Rust port of upstream Blender file `source/blender/blenlib/intern/task_pool.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/task_pool.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 478;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Task pool: tasks pushed to a pool run on scheduler threads (or a
//! dedicated background thread, serially, suspended until wait, or inline
//! with no threads). Upstream uses a TBB task group; here a shared work
//! queue with worker threads spawned on demand. Priorities are recorded
//! (TBB >= 2021 dropped task-group priorities upstream too).
//!
//! Task data ownership: a pushed closure owns its data; the upstream
//! `free_taskdata`/`freedata` pair becomes drop of the closure after run.
//! Worker-thread task callbacks receive a view pool sharing queue state
//! but not the userdata cell; use captured `Arc`s for shared data.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskPriority {
    Low,
    High,
}
pub const TASK_PRIORITY_LOW: TaskPriority = TaskPriority::Low;
pub const TASK_PRIORITY_HIGH: TaskPriority = TaskPriority::High;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TaskPoolType {
    Regular,
    Suspended,
    NoThreads,
    Background,
    BackgroundSerial,
}

type TaskFn = Box<dyn FnOnce(&TaskPool) + Send>;

struct PoolInner {
    queue: Mutex<VecDeque<TaskFn>>,
    suspended: Mutex<Vec<TaskFn>>,
    is_suspended: AtomicBool,
    pending: AtomicUsize,
    done: Condvar,
    done_mutex: Mutex<()>,
    shutdown: AtomicBool,
    workers_started: AtomicUsize,
    max_workers: usize,
    serial: bool,
}

pub struct TaskPool {
    pool_type: TaskPoolType,
    priority: TaskPriority,
    userdata: Mutex<Option<Box<dyn std::any::Any + Send>>>,
    inner: Arc<PoolInner>,
    background_thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}

fn scheduler_threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

impl TaskPool {
    fn create(pool_type: TaskPoolType, priority: TaskPriority) -> Self {
        let use_threads = scheduler_threads() > 1 && pool_type != TaskPoolType::NoThreads;
        // Background with threads behaves like the regular pool upstream;
        // serial background always gets its own thread.
        let (pool_type, max_workers) = match pool_type {
            TaskPoolType::Background if use_threads => {
                (TaskPoolType::Regular, scheduler_threads())
            }
            TaskPoolType::Background | TaskPoolType::BackgroundSerial => (pool_type, 1),
            TaskPoolType::NoThreads => (pool_type, 0),
            _ if use_threads => (pool_type, scheduler_threads()),
            _ => (pool_type, 0),
        };
        let pool = Self {
            pool_type,
            priority,
            userdata: Mutex::new(None),
            inner: Arc::new(PoolInner {
                queue: Mutex::new(VecDeque::new()),
                suspended: Mutex::new(Vec::new()),
                is_suspended: AtomicBool::new(pool_type == TaskPoolType::Suspended),
                pending: AtomicUsize::new(0),
                done: Condvar::new(),
                done_mutex: Mutex::new(()),
                shutdown: AtomicBool::new(false),
                workers_started: AtomicUsize::new(0),
                max_workers,
                serial: pool_type == TaskPoolType::BackgroundSerial,
            }),
            background_thread: Mutex::new(None),
        };
        if matches!(pool_type, TaskPoolType::Background | TaskPoolType::BackgroundSerial) {
            pool.ensure_workers(1);
        }
        pool
    }

    /// Regular pool: tasks start as soon as pushed.
    pub fn new(priority: TaskPriority) -> Self {
        Self::create(TaskPoolType::Regular, priority)
    }
    /// Always run in a background thread, never inline.
    pub fn new_background(priority: TaskPriority) -> Self {
        Self::create(TaskPoolType::Background, priority)
    }
    /// Background, one task after another, never in parallel.
    pub fn new_background_serial(priority: TaskPriority) -> Self {
        Self::create(TaskPoolType::BackgroundSerial, priority)
    }
    /// Don't execute until `work_and_wait`.
    pub fn new_suspended(priority: TaskPriority) -> Self {
        Self::create(TaskPoolType::Suspended, priority)
    }
    /// Execute immediately on the pushing thread (debugging).
    pub fn new_no_threads() -> Self {
        Self::create(TaskPoolType::NoThreads, TaskPriority::High)
    }

    pub fn set_user_data(&self, data: Box<dyn std::any::Any + Send>) {
        *self.userdata.lock().unwrap() = Some(data);
    }
    pub fn with_user_data<R>(
        &self,
        f: impl FnOnce(Option<&(dyn std::any::Any + Send)>) -> R,
    ) -> R {
        let guard = self.userdata.lock().unwrap();
        f(guard.as_deref())
    }
    pub fn priority(&self) -> TaskPriority {
        self.priority
    }

    fn ensure_workers(&self, want: usize) {
        let want = want.min(self.inner.max_workers);
        loop {
            let started = self.inner.workers_started.load(Ordering::Relaxed);
            if started >= want {
                return;
            }
            if self
                .inner
                .workers_started
                .compare_exchange(started, started + 1, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
            {
                let inner = Arc::clone(&self.inner);
                // Workers need a pool handle to pass to tasks; tasks get a
                // lightweight view via a leaked-free weak approach: the
                // closure receives `&TaskPool` only for inline execution,
                // workers pass a pool reconstructed around the same inner.
                let handle = std::thread::spawn(move || worker_loop(inner));
                if self.inner.serial
                    || matches!(
                        self.pool_type,
                        TaskPoolType::Background | TaskPoolType::BackgroundSerial
                    )
                {
                    *self.background_thread.lock().unwrap() = Some(handle);
                }
            }
        }
    }

    /// Push a task. It may spawn further tasks via the pool reference.
    pub fn push<F>(&self, run: F)
    where
        F: FnOnce(&TaskPool) + Send + 'static,
    {
        if self.inner.is_suspended.load(Ordering::Relaxed) {
            self.inner.suspended.lock().unwrap().push(Box::new(run));
            return;
        }
        if self.inner.max_workers == 0 {
            run(self);
            return;
        }
        self.inner.pending.fetch_add(1, Ordering::Relaxed);
        self.inner.queue.lock().unwrap().push_back(Box::new(run));
        let queued = self.inner.queue.lock().unwrap().len();
        self.ensure_workers(queued.max(1));
        self.inner.done.notify_all();
    }

    /// Work and wait until all tasks are done. The calling thread helps
    /// execute queued tasks (like TBB `task_group::wait`), which keeps
    /// nested pools from starving.
    pub fn work_and_wait(&self) {
        if self.inner.is_suspended.swap(false, Ordering::Relaxed) {
            let tasks: Vec<TaskFn> = std::mem::take(&mut *self.inner.suspended.lock().unwrap());
            for task in tasks {
                if self.inner.max_workers == 0 {
                    task(self);
                } else {
                    self.inner.pending.fetch_add(1, Ordering::Relaxed);
                    self.inner.queue.lock().unwrap().push_back(task);
                }
            }
            if self.inner.max_workers > 0 {
                self.ensure_workers(self.inner.max_workers);
                self.inner.done.notify_all();
            }
        }
        if self.inner.max_workers == 0 {
            return;
        }
        // Help with work while waiting, unless this is a background pool
        // (its tasks must not run on the calling thread).
        let background = matches!(
            self.pool_type,
            TaskPoolType::Background | TaskPoolType::BackgroundSerial
        );
        loop {
            if !background {
                if let Some(task) = self.inner.queue.lock().unwrap().pop_front() {
                    task(self);
                    self.finish_one();
                    continue;
                }
            }
            if self.inner.pending.load(Ordering::Relaxed) == 0 {
                return;
            }
            let guard = self.inner.done_mutex.lock().unwrap();
            if self.inner.pending.load(Ordering::Relaxed) == 0 {
                return;
            }
            let _ = self
                .inner
                .done
                .wait_timeout(guard, std::time::Duration::from_millis(1))
                .unwrap();
        }
    }

    fn finish_one(&self) {
        if self.inner.pending.fetch_sub(1, Ordering::Relaxed) == 1 {
            self.inner.done.notify_all();
        }
    }
}

fn worker_loop(inner: Arc<PoolInner>) {
    // A view pool sharing the same inner state, for task callbacks.
    let view = TaskPool {
        pool_type: TaskPoolType::Regular,
        priority: TaskPriority::High,
        userdata: Mutex::new(None),
        inner: Arc::clone(&inner),
        background_thread: Mutex::new(None),
    };
    loop {
        let task = inner.queue.lock().unwrap().pop_front();
        match task {
            Some(task) => {
                task(&view);
                view.finish_one();
            }
            None => {
                if inner.shutdown.load(Ordering::Relaxed) {
                    return;
                }
                let guard = inner.done_mutex.lock().unwrap();
                let _ = inner
                    .done
                    .wait_timeout(guard, std::time::Duration::from_millis(1))
                    .unwrap();
            }
        }
    }
}

impl Drop for TaskPool {
    fn drop(&mut self) {
        // Background pools drain and join their thread (upstream dtor).
        if matches!(
            self.pool_type,
            TaskPoolType::Background | TaskPoolType::BackgroundSerial
        ) {
            self.work_and_wait();
            self.inner.shutdown.store(true, Ordering::Relaxed);
            self.inner.done.notify_all();
            if let Some(handle) = self.background_thread.lock().unwrap().take() {
                let _ = handle.join();
            }
        } else {
            self.inner.shutdown.store(true, Ordering::Relaxed);
            self.inner.done.notify_all();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicI64;
    #[test]
    fn pool_runs_all() {
        let pool = TaskPool::new(TaskPriority::High);
        let sum = Arc::new(AtomicI64::new(0));
        for i in 0..100 {
            let sum = Arc::clone(&sum);
            pool.push(move |_| {
                sum.fetch_add(i, Ordering::Relaxed);
            });
        }
        pool.work_and_wait();
        assert_eq!(sum.load(Ordering::Relaxed), 99 * 100 / 2);
    }
    #[test]
    fn suspended_and_no_threads() {
        let pool = TaskPool::new_suspended(TaskPriority::Low);
        let hits = Arc::new(AtomicI64::new(0));
        let h = Arc::clone(&hits);
        pool.push(move |_| {
            h.fetch_add(1, Ordering::Relaxed);
        });
        assert_eq!(hits.load(Ordering::Relaxed), 0);
        pool.work_and_wait();
        assert_eq!(hits.load(Ordering::Relaxed), 1);

        let pool = TaskPool::new_no_threads();
        let main = std::thread::current().id();
        pool.push(move |_| assert_eq!(std::thread::current().id(), main));
    }
    #[test]
    fn background_serial_order() {
        let pool = TaskPool::new_background_serial(TaskPriority::High);
        let order = Arc::new(Mutex::new(Vec::new()));
        for i in 0..10 {
            let order = Arc::clone(&order);
            pool.push(move |_| order.lock().unwrap().push(i));
        }
        pool.work_and_wait();
        assert_eq!(*order.lock().unwrap(), (0..10).collect::<Vec<_>>());
    }
}

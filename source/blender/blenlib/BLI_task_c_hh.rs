//! Rust port of upstream Blender file `source/blender/blenlib/BLI_task_c.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_task_c.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 361;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! C-style task API declarations: scheduler, task pool, parallel range /
//! mempool, task graph, task isolation. Implementations live in
//! `intern/task_scheduler.cc`, `task_pool.cc`, `task_range.cc`,
//! `task_iterator.cc`, `task_graph.cc` ports; this header carries the
//! shared types, constants, settings defaults and scheduler entry points.
//!
//! Omissions: raw-pointer callback signatures become closures in the
//! implementation ports; pool/graph types are defined there, not here.

use std::sync::atomic::{AtomicI32, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskPriority {
    Low,
    High,
}
pub const TASK_PRIORITY_LOW: TaskPriority = TaskPriority::Low;
pub const TASK_PRIORITY_HIGH: TaskPriority = TaskPriority::High;

/* Task scheduler */
static NUM_THREADS: AtomicI32 = AtomicI32::new(1);

/// Initialize the scheduler (flush denormals to zero by default upstream).
pub fn bli_task_scheduler_init(use_flush_denormals_to_zero: bool) {
    if use_flush_denormals_to_zero {
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: touches only this thread's MXCSR.
            unsafe {
                use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
                _mm_setcsr(_mm_getcsr() | (1 << 15) | (1 << 6));
            }
        }
    }
    let threads = std::thread::available_parallelism()
        .map(|n| n.get() as i32)
        .unwrap_or(1)
        .clamp(1, 1024);
    NUM_THREADS.store(threads, Ordering::Relaxed);
}
pub fn bli_task_scheduler_exit() {}
pub fn bli_task_scheduler_num_threads() -> i32 {
    NUM_THREADS.load(Ordering::Relaxed)
}

/// Task isolation (see header rationale: nested threading deadlocks /
/// thread-local corruption when outer tasks run inside waiting inner ones).
pub fn bli_task_isolate<R>(func: impl FnOnce() -> R) -> R {
    func()
}

/* Parallel range / mempool settings */
pub struct TaskParallelTls<Chunk> {
    pub userdata_chunk: Option<Chunk>,
}

pub struct TaskParallelSettings<Chunk> {
    pub use_threading: bool,
    pub userdata_chunk: Option<Chunk>,
    pub func_init: Option<fn(&mut Chunk)>,
    pub func_reduce: Option<fn(&mut Chunk, &Chunk)>,
    pub func_free: Option<fn(&mut Chunk)>,
    pub min_iter_per_thread: i32,
}
impl<Chunk> TaskParallelSettings<Chunk> {
    /// `BLI_parallel_range_settings_defaults`.
    pub fn range_defaults() -> Self {
        Self {
            use_threading: true,
            userdata_chunk: None,
            func_init: None,
            func_reduce: None,
            func_free: None,
            min_iter_per_thread: 0,
        }
    }
    /// `BLI_parallel_mempool_settings_defaults`.
    pub fn mempool_defaults() -> Self {
        Self::range_defaults()
    }
}
impl<Chunk> Default for TaskParallelSettings<Chunk> {
    fn default() -> Self {
        Self::range_defaults()
    }
}

/// Deprecated thread id (store per-thread data in the chunk instead);
/// capped at BLENDER_MAX_THREADS upstream.
pub fn bli_task_parallel_thread_id<Chunk>(_tls: &TaskParallelTls<Chunk>) -> i32 {
    use std::sync::atomic::AtomicUsize;
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    thread_local! {
        static ID: i32 = (COUNTER.fetch_add(1, Ordering::Relaxed) % 1024) as i32;
    }
    ID.with(|id| *id)
}

/* Task graph handles (implementation in task_graph port) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskNodeId(pub usize);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_scheduler() {
        let settings = TaskParallelSettings::<i64>::range_defaults();
        assert!(settings.use_threading);
        assert_eq!(settings.min_iter_per_thread, 0);
        bli_task_scheduler_init(true);
        assert!(bli_task_scheduler_num_threads() >= 1);
        assert_eq!(bli_task_isolate(|| 1), 1);
        bli_task_scheduler_exit();
    }
}

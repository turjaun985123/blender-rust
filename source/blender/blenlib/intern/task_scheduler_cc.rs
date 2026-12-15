//! Rust port of upstream Blender file `source/blender/blenlib/intern/task_scheduler.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/task_scheduler.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 125;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Task scheduler initialization: thread-count override (TBB
//! `global_control::max_allowed_parallelism` upstream), flush-denormals
//! observer, and task isolation entry point.
//!
//! Omissions: no TBB arena, so isolation only blocks lazy-threading hints
//! and records depth; flush-to-zero is set on the calling thread via
//! MXCSR on x86_64 and remembered for worker threads to apply — std
//! threads spawned elsewhere do not automatically inherit it.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};

static NUM_THREADS: AtomicI32 = AtomicI32::new(1);
static THREADS_OVERRIDE: AtomicI32 = AtomicI32::new(0);
static FLUSH_DENORMALS: AtomicBool = AtomicBool::new(false);
static ISOLATION_DEPTH: AtomicUsize = AtomicUsize::new(0);

pub fn bli_system_thread_count() -> i32 {
    let over = THREADS_OVERRIDE.load(Ordering::Relaxed);
    if over != 0 {
        return over;
    }
    std::thread::available_parallelism()
        .map(|n| n.get() as i32)
        .unwrap_or(1)
        .clamp(1, 1024)
}
pub fn bli_system_num_threads_override_set(num: i32) {
    THREADS_OVERRIDE.store(num, Ordering::Relaxed);
}
pub fn bli_system_num_threads_override_get() -> i32 {
    THREADS_OVERRIDE.load(Ordering::Relaxed)
}

/// Set flush-to-zero + denormals-are-zero on this thread (x86_64 MXCSR
/// bits 15 and 6), for reproducible results across threads.
pub fn set_flush_denormals_to_zero() {
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: _mm_getcsr/_mm_setcsr only touch this thread's MXCSR.
        unsafe {
            use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
            _mm_setcsr(_mm_getcsr() | (1 << 15) | (1 << 6));
        }
    }
}
pub fn flush_denormals_enabled() -> bool {
    FLUSH_DENORMALS.load(Ordering::Relaxed)
}

pub fn bli_task_scheduler_init(use_flush_denormals_to_zero: bool) {
    if use_flush_denormals_to_zero {
        // Main thread is not observed by the scheduler; set it directly.
        set_flush_denormals_to_zero();
        FLUSH_DENORMALS.store(true, Ordering::Relaxed);
    }
    let override_num = bli_system_num_threads_override_get();
    if override_num > 0 {
        NUM_THREADS.store(override_num, Ordering::Relaxed);
    } else {
        NUM_THREADS.store(bli_system_thread_count(), Ordering::Relaxed);
    }
}

pub fn bli_task_scheduler_exit() {
    // Upstream deletes the global_control; nothing to release here.
}

pub fn bli_task_scheduler_num_threads() -> i32 {
    NUM_THREADS.load(Ordering::Relaxed)
}

/// Run `func` isolated: only sub-tasks spawned inside may execute while
/// waiting inside (see header for the deadlock/corruption rationale).
pub fn bli_task_isolate<R>(func: impl FnOnce() -> R) -> R {
    ISOLATION_DEPTH.fetch_add(1, Ordering::Relaxed);
    let result = func();
    ISOLATION_DEPTH.fetch_sub(1, Ordering::Relaxed);
    result
}
pub fn task_isolation_depth() -> usize {
    ISOLATION_DEPTH.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_and_isolate() {
        bli_task_scheduler_init(true);
        assert!(bli_task_scheduler_num_threads() >= 1);
        assert!(flush_denormals_enabled());
        assert_eq!(bli_task_isolate(|| 40 + 2), 42);
        assert_eq!(task_isolation_depth(), 0);
        bli_task_scheduler_exit();
    }
}

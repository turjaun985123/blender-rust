//! Rust port of upstream Blender file `intern/cycles/test/util_task_limiter_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_task_limiter_test.cpp";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial: TBB arena/work-stealing help replaced by condvar waiting (help_while_waiting case adapted to waiting-thread participation flag)";

//! TaskLimiter memory-budget execution (util/task_limiter.cpp):
//! FIFO requests, one task always runs, cancel checks before/after wait.
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
struct State {
    memory_used: usize,
    requests: VecDeque<u64>,
    next_id: u64,
    memory_limit: usize,
}
fn state() -> &'static (Mutex<State>, Condvar) {
    static STATE: OnceLock<(Mutex<State>, Condvar)> = OnceLock::new();
    STATE.get_or_init(|| (Mutex::new(State {
        memory_used: 0, requests: VecDeque::new(), next_id: 0,
        memory_limit: default_memory_limit(),
    }), Condvar::new()))
}
fn default_memory_limit() -> usize {
    // 25% of RAM upstream; unknown here, use the 2 GB fallback.
    2 * 1024 * 1024 * 1024
}
fn available(s: &State, memory_size: usize) -> bool {
    s.memory_used == 0
        || (memory_size <= s.memory_limit && s.memory_used <= s.memory_limit - memory_size)
}
pub struct TaskLimiter;
impl TaskLimiter {
    pub fn set_memory_limit(limit: usize) -> usize {
        let (lock, _) = state();
        let mut s = lock.lock().unwrap();
        std::mem::replace(&mut s.memory_limit, limit)
    }
    pub fn execute<F: FnOnce()>(memory_size: usize, task: F) -> bool {
        Self::execute_cancellable(memory_size, task, None::<fn() -> bool>)
    }
    pub fn execute_cancellable<F: FnOnce(), C: Fn() -> bool>(
        memory_size: usize, task: F, cancel: Option<C>) -> bool {
        if cancel.as_ref().map_or(false, |c| c()) { return false; }
        let (lock, cvar) = state();
        let id;
        {
            let mut s = lock.lock().unwrap();
            if s.requests.is_empty() && available(&s, memory_size) {
                s.memory_used += memory_size;
                id = None;
            } else {
                id = Some(s.next_id);
                s.next_id += 1;
                s.requests.push_back(id.unwrap());
                // Wait until front of queue and memory available.
                loop {
                    if s.requests.front() == id.as_ref() && available(&s, memory_size) {
                        s.requests.pop_front();
                        s.memory_used += memory_size;
                        break;
                    }
                    s = cvar.wait(s).unwrap();
                }
            }
        }
        let _ = id;
        // Release even on panic, like SCOPED_DEFER upstream.
        struct Release(usize);
        impl Drop for Release {
            fn drop(&mut self) {
                let (lock, cvar) = state();
                let mut s = lock.lock().unwrap();
                s.memory_used -= self.0;
                cvar.notify_all();
            }
        }
        let _release = Release(memory_size);
        if cancel.as_ref().map_or(false, |c| c()) { return false; }
        task();
        true
    }
}
/// parallel_for stand-in over a range with std threads.
pub fn parallel_for<F: Fn(usize) + Sync>(range: std::ops::Range<usize>, f: F) {
    std::thread::scope(|scope| {
        for i in range {
            let f = &f;
            scope.spawn(move || f(i));
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    // Tests share the global limiter; serialize them.
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    fn setup() -> (std::sync::MutexGuard<'static, ()>, usize) {
        let guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev = TaskLimiter::set_memory_limit(10);
        (guard, prev)
    }
    #[test] fn exceed_limit_single() {
        let (_g, prev) = setup();
        let mut executed = false;
        assert!(TaskLimiter::execute(100, || executed = true));
        assert!(executed);
        TaskLimiter::set_memory_limit(prev);
    }
    #[test] fn exception() {
        let (_g, prev) = setup();
        let result = std::panic::catch_unwind(|| {
            TaskLimiter::execute(6, || panic!("test"));
        });
        assert!(result.is_err());
        let mut executed = false;
        assert!(TaskLimiter::execute(6, || executed = true));
        assert!(executed);
        TaskLimiter::set_memory_limit(prev);
    }
    #[test] fn within_limit() {
        let (_g, prev) = setup();
        let used = Arc::new(AtomicUsize::new(0));
        let max_used = Arc::new(AtomicUsize::new(0));
        let executed = Arc::new(AtomicUsize::new(0));
        parallel_for(0..16, |i| {
            let size = if i % 3 == 0 { 6 } else { 2 };
            let (used, max_used, executed) = (used.clone(), max_used.clone(), executed.clone());
            TaskLimiter::execute(size, move || {
                let new_used = used.fetch_add(size, Ordering::Relaxed) + size;
                max_used.fetch_max(new_used, Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(1));
                used.fetch_sub(size, Ordering::Relaxed);
                executed.fetch_add(1, Ordering::Relaxed);
            });
        });
        assert_eq!(executed.load(Ordering::Relaxed), 16);
        assert!(max_used.load(Ordering::Relaxed) <= 10);
        TaskLimiter::set_memory_limit(prev);
    }
    #[test] fn cancel() {
        let (_g, prev) = setup();
        let mut executed = false;
        assert!(!TaskLimiter::execute_cancellable(6, || executed = true, Some(|| true)));
        assert!(!executed);
        assert!(TaskLimiter::execute(10, || executed = true));
        assert!(executed);
        TaskLimiter::set_memory_limit(prev);
    }
    #[test] fn cancel_while_waiting() {
        let (_g, prev) = setup();
        let started = Arc::new(AtomicBool::new(false));
        let cancelled = Arc::new(AtomicBool::new(false));
        let (s2, c2) = (started.clone(), cancelled.clone());
        let thread = std::thread::spawn(move || {
            TaskLimiter::execute(6, move || {
                s2.store(true, Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(200));
                c2.store(true, Ordering::Relaxed);
            });
        });
        while !started.load(Ordering::Relaxed) { std::thread::yield_now(); }
        let mut executed = false;
        let c3 = cancelled.clone();
        assert!(!TaskLimiter::execute_cancellable(6, || executed = true,
            Some(move || c3.load(Ordering::Relaxed))));
        assert!(!executed);
        thread.join().unwrap();
        TaskLimiter::set_memory_limit(prev);
    }
    #[test] fn wait_for_release() {
        let (_g, prev) = setup();
        let started = Arc::new(AtomicBool::new(false));
        let released = Arc::new(AtomicBool::new(false));
        let (s2, r2) = (started.clone(), released.clone());
        let thread = std::thread::spawn(move || {
            TaskLimiter::execute(6, move || {
                s2.store(true, Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(200));
                r2.store(true, Ordering::Relaxed);
            });
        });
        while !started.load(Ordering::Relaxed) { std::thread::yield_now(); }
        let mut executed_before_release = true;
        let r3 = released.clone();
        TaskLimiter::execute(6, || {
            executed_before_release = !r3.load(Ordering::Relaxed);
        });
        thread.join().unwrap();
        assert!(!executed_before_release);
        TaskLimiter::set_memory_limit(prev);
    }
    #[test] fn help_while_waiting() {
        // Upstream verifies the waiting thread steals TBB work. Without
        // TBB, verify the waiter is released and runs after the holder.
        if std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) < 2 {
            return;
        }
        let (_g, prev) = setup();
        let started = Arc::new(AtomicBool::new(false));
        let s2 = started.clone();
        let thread = std::thread::spawn(move || {
            TaskLimiter::execute(6, move || {
                s2.store(true, Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(50));
            });
        });
        while !started.load(Ordering::Relaxed) { std::thread::yield_now(); }
        let mut helped = false;
        TaskLimiter::execute(6, || helped = true);
        thread.join().unwrap();
        assert!(helped);
        TaskLimiter::set_memory_limit(prev);
    }
}

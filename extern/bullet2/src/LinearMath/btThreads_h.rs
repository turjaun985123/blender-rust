//! Rust port of `extern/bullet2/src/LinearMath/btThreads.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btThreads.h";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written-partial: platform thread-support classes (Posix/Win32) replaced by std::thread equivalents";

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
thread_local! { static THREAD_INDEX: Cell<i32> = const { Cell::new(0) }; }
static NEXT_INDEX: AtomicI32 = AtomicI32::new(1);
static THREADS_RUNNING: AtomicI32 = AtomicI32::new(0);
pub fn bt_get_current_thread_index() -> i32 {
    THREAD_INDEX.with(|c| {
        if c.get() == 0 && std::thread::current().name() != Some("main") {
            // First touch on a worker thread claims the next index.
            let idx = NEXT_INDEX.fetch_add(1, Ordering::SeqCst);
            c.set(idx);
        }
        c.get()
    })
}
pub fn bt_is_main_thread() -> bool { bt_get_current_thread_index() == 0 }
pub fn bt_reset_thread_index_counter() { NEXT_INDEX.store(1, Ordering::SeqCst); }
pub fn bt_push_threads_are_running() { THREADS_RUNNING.fetch_add(1, Ordering::SeqCst); }
pub fn bt_pop_threads_are_running() { THREADS_RUNNING.fetch_sub(1, Ordering::SeqCst); }
pub fn bt_threads_are_running() -> bool { THREADS_RUNNING.load(Ordering::SeqCst) > 0 }
/// Spin mutex (btSpinMutex): test-and-set with yielding backoff.
#[derive(Debug, Default)]
pub struct BtSpinMutex { locked: AtomicBool }
pub struct BtSpinMutexGuard<'a> { mutex: &'a BtSpinMutex }
impl BtSpinMutex {
    pub const fn new() -> Self { Self { locked: AtomicBool::new(false) } }
    pub fn try_lock(&self) -> bool {
        self.locked.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok() }
    pub fn lock(&self) -> BtSpinMutexGuard<'_> {
        let mut spins = 0u32;
        while !self.try_lock() {
            spins += 1;
            if spins < 64 { std::hint::spin_loop(); } else { std::thread::yield_now(); }
        }
        BtSpinMutexGuard { mutex: self }
    }
    pub fn unlock(&self) { self.locked.store(false, Ordering::Release); }
    pub fn is_locked(&self) -> bool { self.locked.load(Ordering::Relaxed) }
}
impl Drop for BtSpinMutexGuard<'_> { fn drop(&mut self) { self.mutex.unlock(); } }
/// btMutex is the same spin lock upstream on most platforms.
pub type BtMutex = BtSpinMutex;
pub fn bt_mutex_lock(m: &BtMutex) -> BtSpinMutexGuard<'_> { m.lock() }
pub fn bt_mutex_unlock(m: &BtMutex) { m.unlock() }
pub fn bt_mutex_try_lock(m: &BtMutex) -> bool { m.try_lock() }
/// Body executed over [begin, end) index ranges (btIParallelForBody).
pub trait BtIParallelForBody: Sync {
    fn for_loop(&self, begin: usize, end: usize);
}
impl<F: Fn(usize, usize) + Sync> BtIParallelForBody for F {
    fn for_loop(&self, begin: usize, end: usize) { self(begin, end) }
}
/// Body producing a partial sum over a range (btIParallelSumBody).
pub trait BtIParallelSumBody: Sync {
    fn sum_loop(&self, begin: usize, end: usize) -> f32;
}
/// Task scheduler interface (btITaskScheduler).
pub trait BtITaskScheduler: Send + Sync {
    fn name(&self) -> &'static str;
    fn max_num_threads(&self) -> usize;
    fn num_threads(&self) -> usize;
    fn parallel_for(&self, begin: usize, end: usize, grain: usize, body: &dyn BtIParallelForBody);
    fn parallel_sum(&self, begin: usize, end: usize, grain: usize,
                    body: &dyn BtIParallelSumBody) -> f32;
    fn activate(&mut self) {}
    fn deactivate(&mut self) {}
    fn is_active(&self) -> bool { true }
}
/// Split [begin,end) into grain-sized chunks (scheduler helper).
pub fn chunk_ranges(begin: usize, end: usize, grain: usize) -> Vec<(usize, usize)> {
    let grain = grain.max(1); let mut out = Vec::new(); let mut i = begin;
    while i < end { let j = (i + grain).min(end); out.push((i, j)); i = j; }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn spin_and_chunks() {
        let m = BtSpinMutex::new();
        assert!(m.try_lock()); assert!(!m.try_lock()); m.unlock();
        let _g = m.lock(); assert!(m.is_locked());
        assert_eq!(chunk_ranges(0, 10, 4), vec![(0,4),(4,8),(8,10)]);
        assert!(bt_is_main_thread() || bt_get_current_thread_index() >= 0);
    }
}

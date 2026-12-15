//! Rust port of upstream Blender file `source/blender/blenlib/BLI_mutex.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_mutex.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! The default Blender mutex. Upstream aliases `tbb::mutex` when TBB is
//! present (1 byte, spin-then-block, unfair) and `std::mutex` otherwise.
//! Rust approximation: a spin-then-yield lock over one atomic byte, with
//! the same subset API (lock/try_lock/unlock via RAII guard). It is not
//! usable with condition variables, exactly as upstream notes for TBB.
//!
//! Omissions: no exact TBB contention behaviour; guard is not `Send`
//! across the lock the way `std::lock_guard` can be moved in C++.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, Ordering};

/// Spin-then-yield mutex protecting `T` (upstream `blender::Mutex`).
pub struct Mutex<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

// SAFETY: access to `data` only happens under the atomic lock; sending the
// mutex or sharing it between threads is sound when `T: Send`.
unsafe impl<T: Send> Send for Mutex<T> {}
unsafe impl<T: Send> Sync for Mutex<T> {}

pub struct MutexGuard<'a, T> {
    mutex: &'a Mutex<T>,
}

impl<T> Mutex<T> {
    pub const fn new(data: T) -> Self {
        Self { locked: AtomicBool::new(false), data: UnsafeCell::new(data) }
    }
    pub fn lock(&self) -> MutexGuard<'_, T> {
        let mut spins = 0u32;
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            spins += 1;
            if spins < 64 {
                std::hint::spin_loop();
            } else {
                std::thread::yield_now();
            }
        }
        MutexGuard { mutex: self }
    }
    pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
        self.locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()
            .map(|_| MutexGuard { mutex: self })
    }
    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::Relaxed)
    }
}

impl<T> std::ops::Deref for MutexGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: guard exists only while the lock is held by this thread.
        unsafe { &*self.mutex.data.get() }
    }
}
impl<T> std::ops::DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as above, and `&mut self` excludes other guards' access.
        unsafe { &mut *self.mutex.data.get() }
    }
}
impl<T> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) {
        self.mutex.locked.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lock_and_try() {
        let m = Mutex::new(1);
        {
            let mut g = m.lock();
            *g += 1;
            assert!(m.try_lock().is_none());
        }
        assert_eq!(*m.lock(), 2);
    }
}

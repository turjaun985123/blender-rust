//! Rust port of upstream Blender file `source/blender/blenlib/BLI_cache_mutex.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_cache_mutex.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! `CacheMutex`: protects one lazily computed cache stored next to it,
//! avoiding forgotten double-checked locking / task isolation at call
//! sites. Implementation of the slow path lives in `intern/cache_mutex.cc`;
//! this header port carries the full type so it is usable standalone.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Default)]
pub struct CacheMutex {
    mutex: Mutex<()>,
    cache_valid: AtomicBool,
}

impl CacheMutex {
    pub fn new() -> Self {
        Self::default()
    }
    /// Ensure the cache is up to date, computing it once if dirty.
    /// Thread-safe assuming the same computation from every thread.
    pub fn ensure(&self, compute_cache: impl FnOnce()) {
        if self.cache_valid.load(Ordering::Acquire) {
            return;
        }
        let _lock = self.mutex.lock().unwrap_or_else(|e| e.into_inner());
        if self.cache_valid.load(Ordering::Relaxed) {
            return;
        }
        compute_cache();
        self.cache_valid.store(true, Ordering::Release);
    }
    pub fn tag_dirty(&self) {
        self.cache_valid.store(false, Ordering::SeqCst);
    }
    pub fn is_dirty(&self) -> bool {
        !self.is_cached()
    }
    /// When true, data computed by `ensure` is visible to this thread.
    pub fn is_cached(&self) -> bool {
        self.cache_valid.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let cm = CacheMutex::new();
        assert!(cm.is_dirty());
        cm.ensure(|| {});
        assert!(cm.is_cached());
        cm.tag_dirty();
        assert!(cm.is_dirty());
    }
}

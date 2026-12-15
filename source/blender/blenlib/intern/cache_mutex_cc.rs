//! Rust port of upstream Blender file `source/blender/blenlib/intern/cache_mutex.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/cache_mutex.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 31;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! `CacheMutex::ensure_impl`: double-checked locking around cache
//! computation, run under task isolation because the computation may itself
//! use multi-threading while the mutex is held.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Protects a lazily computed cache stored outside this object.
#[derive(Default)]
pub struct CacheMutex {
    mutex: Mutex<()>,
    cache_valid: AtomicBool,
}

impl CacheMutex {
    pub fn new() -> Self {
        Self::default()
    }
    /// Fast path inline (header), slow path in `ensure_impl`.
    pub fn ensure(&self, compute_cache: impl FnOnce()) {
        if self.cache_valid.load(Ordering::Acquire) {
            return;
        }
        self.ensure_impl(compute_cache);
    }
    fn ensure_impl(&self, compute_cache: impl FnOnce()) {
        let _lock = self.mutex.lock().unwrap_or_else(|e| e.into_inner());
        if self.cache_valid.load(Ordering::Relaxed) {
            return;
        }
        // Task isolation: with no TBB arena here, isolation reduces to
        // clearing lazy-threading hints for the duration (see lazy_threading
        // port); the computation itself runs on this thread.
        compute_cache();
        self.cache_valid.store(true, Ordering::Release);
    }
    pub fn tag_dirty(&self) {
        self.cache_valid.store(false, Ordering::SeqCst);
    }
    pub fn is_cached(&self) -> bool {
        self.cache_valid.load(Ordering::Acquire)
    }
    pub fn is_dirty(&self) -> bool {
        !self.is_cached()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    #[test]
    fn computes_once_until_dirty() {
        let cm = CacheMutex::new();
        let n = AtomicUsize::new(0);
        cm.ensure(|| { n.fetch_add(1, Ordering::Relaxed); });
        cm.ensure(|| { n.fetch_add(1, Ordering::Relaxed); });
        assert_eq!(n.load(Ordering::Relaxed), 1);
        assert!(cm.is_cached());
        cm.tag_dirty();
        assert!(cm.is_dirty());
        cm.ensure(|| { n.fetch_add(1, Ordering::Relaxed); });
        assert_eq!(n.load(Ordering::Relaxed), 2);
    }
}

//! Rust port of upstream Blender file `source/blender/blenlib/BLI_shared_cache.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_shared_cache.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 112;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! `SharedCache<T>`: lazily computed data shared between equivalent
//! objects (copy-on-evaluation). Sharing is via `Arc`; `tag_dirty`
//! un-shares when other owners exist, otherwise just invalidates.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

struct CacheData<T> {
    mutex: Mutex<()>,
    valid: AtomicBool,
    data: RwLock<T>,
}
impl<T: Default> CacheData<T> {
    fn new() -> Self {
        Self { mutex: Mutex::new(()), valid: AtomicBool::new(false), data: RwLock::new(T::default()) }
    }
    fn ensure(&self, compute: impl FnOnce(&mut T)) {
        if self.valid.load(Ordering::Acquire) {
            return;
        }
        let _lock = self.mutex.lock().unwrap_or_else(|e| e.into_inner());
        if self.valid.load(Ordering::Relaxed) {
            return;
        }
        compute(&mut self.data.write().unwrap_or_else(|e| e.into_inner()));
        self.valid.store(true, Ordering::Release);
    }
}

pub struct SharedCache<T> {
    cache: Arc<CacheData<T>>,
}
impl<T: Default> Default for SharedCache<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: Default> SharedCache<T> {
    pub fn new() -> Self {
        // Allocated eagerly to trigger sharing as early as possible.
        Self { cache: Arc::new(CacheData::new()) }
    }
    /// Tag for recomputation and stop sharing with other objects.
    pub fn tag_dirty(&mut self) {
        if Arc::strong_count(&self.cache) == 1 {
            self.cache.valid.store(false, Ordering::SeqCst);
        } else {
            self.cache = Arc::new(CacheData::new());
        }
    }
    pub fn ensure(&self, compute: impl FnOnce(&mut T)) {
        self.cache.ensure(compute);
    }
    /// Tag dirty + update, keeping existing values available as the
    /// starting point (copied from shared data if necessary).
    pub fn update(&mut self, compute: impl FnOnce(&mut T))
    where
        T: Clone,
    {
        if Arc::strong_count(&self.cache) == 1 {
            self.cache.valid.store(false, Ordering::SeqCst);
        } else {
            let copied = self.cache.data.read().unwrap_or_else(|e| e.into_inner()).clone();
            self.cache = Arc::new(CacheData {
                mutex: Mutex::new(()),
                valid: AtomicBool::new(false),
                data: RwLock::new(copied),
            });
        }
        self.cache.ensure(compute);
    }
    /// Cached data; asserts the cache is valid (upstream `BLI_assert`).
    /// Returns a clone — upstream returns a reference into shared storage,
    /// which Rust cannot hand out across the lock; use `with_data` to
    /// avoid the copy.
    pub fn data(&self) -> T
    where
        T: Clone,
    {
        debug_assert!(self.is_cached());
        self.cache.data.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub fn with_data<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        debug_assert!(self.is_cached());
        f(&self.cache.data.read().unwrap_or_else(|e| e.into_inner()))
    }
    pub fn is_dirty(&self) -> bool {
        !self.is_cached()
    }
    pub fn is_cached(&self) -> bool {
        self.cache.valid.load(Ordering::Acquire)
    }
}
impl<T> Clone for SharedCache<T> {
    /// Copying shares the cache (upstream copy semantics).
    fn clone(&self) -> Self {
        Self { cache: Arc::clone(&self.cache) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sharing_and_unshare() {
        let mut a: SharedCache<i32> = SharedCache::new();
        let b = a.clone();
        a.ensure(|d| *d = 42);
        assert!(b.is_cached());
        assert_eq!(b.data(), 42);
        a.tag_dirty(); // shared -> un-share
        assert!(a.is_dirty());
        assert!(b.is_cached());
        a.update(|d| *d += 1); // fresh default 0 -> 1
        assert_eq!(a.data(), 1);
    }
}

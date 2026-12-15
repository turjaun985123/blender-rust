//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/cpu_processor_cache.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/cpu_processor_cache.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

use std::sync::{Mutex, OnceLock};
/// Lazily created, cached CPU processor. Creation happens at most once;
/// a failed creation (None) is also cached, matching upstream.
pub struct CpuProcessorCache<T> {
    inner: OnceLock<Option<T>>,
    lock: Mutex<()>,
}
impl<T> Default for CpuProcessorCache<T> { fn default() -> Self { Self::new() } }
impl<T> CpuProcessorCache<T> {
    pub fn new() -> Self { Self { inner: OnceLock::new(), lock: Mutex::new(()) } }
    pub fn get(&self, create: impl FnOnce() -> Option<T>) -> Option<&T> {
        let _guard = self.lock.lock().unwrap();
        self.inner.get_or_init(create).as_ref()
    }
    pub fn is_created(&self) -> bool { self.inner.get().is_some() }
    pub fn clear(&mut self) { self.inner = OnceLock::new(); }
}
#[cfg(test)]
mod tests { use super::*;
    use std::cell::Cell;
    #[test] fn creates_once() {
        let cache = CpuProcessorCache::new();
        let calls = Cell::new(0);
        assert_eq!(cache.get(|| { calls.set(calls.get() + 1); Some(7) }), Some(&7));
        assert_eq!(cache.get(|| { calls.set(calls.get() + 1); Some(9) }), Some(&7));
        assert_eq!(calls.get(), 1);
    }
    #[test] fn failure_cached() {
        let mut cache: CpuProcessorCache<i32> = CpuProcessorCache::new();
        assert_eq!(cache.get(|| None), None);
        assert!(cache.is_created());
        cache.clear();
        assert!(!cache.is_created());
    }
}

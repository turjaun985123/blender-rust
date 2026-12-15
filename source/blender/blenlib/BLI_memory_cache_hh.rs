// Rust port of upstream Blender file `source/blender/blenlib/BLI_memory_cache.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_memory_cache.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 80;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

// Global memory cache keyed by generic keys, evicting oldest entries when
// over an approximate size limit. Omission: eviction policy here is simple
// insertion-order; upstream policy details live in its .cc file.
use std::any::Any;
use std::sync::{Arc, Mutex, OnceLock};

/// Counts bytes into a total (see memory-counter module for the full type).
#[derive(Default)]
pub struct MemoryCounter { pub total_bytes: i64 }
impl MemoryCounter { pub fn add(&mut self, bytes: i64) { self.total_bytes += bytes; } }

/// A cacheable value; subclassed by users upstream.
pub trait CachedValue: Any + Send + Sync {
    fn count_memory(&self, memory: &mut MemoryCounter);
    fn as_any(&self) -> &dyn Any;
}
/// Hashable, comparable cache key (upstream `GenericKey`).
pub trait GenericKey: Send + Sync {
    fn hash(&self) -> u64;
    fn equal_to(&self, other: &dyn GenericKey) -> bool;
    fn as_any(&self) -> &dyn Any;
}
impl GenericKey for String {
    fn hash(&self) -> u64 {
        use std::hash::Hasher;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        // Fully qualified: bare `self.hash(..)` is ambiguous with
        // `GenericKey::hash` being implemented here.
        std::hash::Hash::hash(self, &mut h); h.finish()
    }
    fn equal_to(&self, other: &dyn GenericKey) -> bool {
        other.as_any().downcast_ref::<String>() == Some(self)
    }
    fn as_any(&self) -> &dyn Any { self }
}
struct Entry { key_hash: u64, value: Arc<dyn CachedValue>, bytes: i64 }
struct Cache { entries: Vec<Entry>, limit: i64 }
fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(Cache { entries: Vec::new(), limit: i64::MAX }))
}
fn total(c: &Cache) -> i64 { c.entries.iter().map(|e| e.bytes).sum() }
/// Get cached value for `key`, computing and caching it on a miss.
pub fn get_base(key: &dyn GenericKey,
                compute_fn: impl FnOnce() -> Box<dyn CachedValue>) -> Arc<dyn CachedValue> {
    let hash = key.hash();
    let mut c = cache().lock().expect("cache lock");
    if let Some(e) = c.entries.iter().find(|e| e.key_hash == hash) {
        return e.value.clone();
    }
    let value: Arc<dyn CachedValue> = Arc::from(compute_fn());
    let mut counter = MemoryCounter::default();
    value.count_memory(&mut counter);
    c.entries.push(Entry { key_hash: hash, value: value.clone(), bytes: counter.total_bytes });
    while total(&c) > c.limit && c.entries.len() > 1 { c.entries.remove(0); }
    value
}
/// Typed entry point; returns `None` if the cached type differs.
pub fn get<T: CachedValue>(key: &dyn GenericKey,
                           compute_fn: impl FnOnce() -> Box<T>) -> Option<Arc<T>> {
    let base = get_base(key, || compute_fn() as Box<dyn CachedValue>);
    // Downcast through Any: Arc<dyn CachedValue> is not directly downcastable
    // without a helper, so verify type via a raw pointer cast guarded by TypeId.
    if base.as_any().is::<T>() {
        // SAFETY: TypeId check above proves the concrete type is T; Arc layout
        // for dyn CachedValue vs T share the same control block.
        let ptr = Arc::into_raw(base) as *const T;
        Some(unsafe { Arc::from_raw(ptr) })
    } else { None }
}
pub fn set_approximate_size_limit(limit_in_bytes: i64) {
    cache().lock().expect("cache lock").limit = limit_in_bytes;
}
pub fn clear() { cache().lock().expect("cache lock").entries.clear(); }
/// Remove entries whose key hash satisfies `predicate` (key objects are not
/// retained, so the predicate receives the stored hash).
pub fn remove_if(predicate: impl Fn(u64) -> bool) {
    cache().lock().expect("cache lock").entries.retain(|e| !predicate(e.key_hash));
}
/// Number of cached entries (diagnostics/tests).
pub fn cached_count() -> usize { cache().lock().expect("cache lock").entries.len() }
#[cfg(test)]
mod tests {
    use super::*;
    struct Val(i64);
    impl CachedValue for Val {
        fn count_memory(&self, m: &mut MemoryCounter) { m.add(16); }
        fn as_any(&self) -> &dyn Any { self }
    }
    #[test] fn get_caches() {
        clear();
        let key = "batch9-key".to_string();
        let v = get::<Val>(&key, || Box::new(Val(3))).expect("typed");
        assert_eq!(v.0, 3);
        let v2 = get::<Val>(&key, || Box::new(Val(9))).expect("typed");
        assert_eq!(v2.0, 3);
        clear();
    }
}

//! Rust port of upstream Blender file `source/blender/blenlib/intern/memory_cache.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/memory_cache.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 279;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Global memory cache with approximate size limit and LRU-style
//! eviction by logical last-use time. Values are computed outside the
//! lock, so concurrent misses may compute more than once; the first
//! inserted value wins.

use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Key that can be stored in the cache (`GenericKey`): hashable,
/// comparable, and convertible to an owned storable form. Here the
/// storable form is a type-erased clone via `to_storable`.
pub trait GenericKey: Send + Sync {
    fn hash(&self) -> u64;
    fn equals(&self, other: &dyn GenericKey) -> bool;
    fn to_storable(&self) -> Arc<dyn GenericKey>;
    fn as_any(&self) -> &dyn Any;
}

/// A cached value that can report its memory use.
pub trait CachedValue: Send + Sync {
    fn count_memory(&self, memory: &mut MemoryCounter);
    fn as_any(&self) -> &dyn Any;
}

/// Accumulates byte counts (`MemoryCounter`/`MemoryCount`).
#[derive(Default)]
pub struct MemoryCounter {
    pub total_bytes: i64,
}
impl MemoryCounter {
    pub fn add(&mut self, bytes: i64) { self.total_bytes += bytes; }
}

struct StoredValue {
    key: Arc<dyn GenericKey>,
    value: Arc<dyn CachedValue>,
    last_use_time: AtomicI64,
}

struct Cache {
    map: Mutex<HashMap<u64, Vec<StoredValue>>>,
    keys: Mutex<Vec<Arc<dyn GenericKey>>>,
    logical_time: AtomicI64,
    approximate_limit: AtomicI64,
    size_in_bytes: AtomicI64,
    memory_total: Mutex<i64>,
}
fn get_cache() -> &'static Cache {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    CACHE.get_or_init(|| Cache {
        map: Mutex::new(HashMap::new()),
        keys: Mutex::new(Vec::new()),
        logical_time: AtomicI64::new(0),
        approximate_limit: AtomicI64::new(1024 * 1024 * 1024),
        size_in_bytes: AtomicI64::new(0),
        memory_total: Mutex::new(0),
    })
}

fn count_value(value: &Arc<dyn CachedValue>, counter: &mut MemoryCounter) {
    value.count_memory(counter);
}

/// Get or compute the value for `key`.
pub fn get_base<F>(key: &dyn GenericKey, compute_fn: F) -> Arc<dyn CachedValue>
where F: FnOnce() -> Arc<dyn CachedValue> {
    let cache = get_cache();
    let new_time = cache.logical_time.fetch_add(1, Ordering::Relaxed);
    {
        let map = cache.map.lock().unwrap();
        if let Some(entries) = map.get(&key.hash()) {
            for entry in entries {
                if entry.key.equals(key) {
                    entry.last_use_time.store(new_time, Ordering::Relaxed);
                    return entry.value.clone();
                }
            }
        }
    }
    // Compute with no locks held.
    let result = compute_fn();
    {
        let mut map = cache.map.lock().unwrap();
        let entries = map.entry(key.hash()).or_default();
        for entry in entries.iter() {
            if entry.key.equals(key) {
                // Another thread won; use its value.
                return entry.value.clone();
            }
        }
        let storable = key.to_storable();
        entries.push(StoredValue {
            key: storable.clone(),
            value: result.clone(),
            last_use_time: AtomicI64::new(new_time),
        });
        let mut counter = MemoryCounter { total_bytes: *cache.memory_total.lock().unwrap() };
        count_value(&result, &mut counter);
        *cache.memory_total.lock().unwrap() = counter.total_bytes;
        cache.keys.lock().unwrap().push(storable);
        cache.size_in_bytes.store(counter.total_bytes, Ordering::Relaxed);
    }
    try_enforce_limit();
    result
}

pub fn set_approximate_size_limit(limit_in_bytes: i64) {
    let cache = get_cache();
    cache.approximate_limit.store(limit_in_bytes, Ordering::Relaxed);
    try_enforce_limit();
}

pub fn clear() {
    remove_if(|_| true);
}

pub fn remove_if<F: Fn(&dyn GenericKey) -> bool>(predicate: F) {
    let cache = get_cache();
    let mut keys = cache.keys.lock().unwrap();
    let mut map = cache.map.lock().unwrap();
    // Evaluate the predicate once per key.
    let predicate_results: Vec<bool> =
        keys.iter().map(|key| predicate(key.as_ref())).collect();
    let mut counter = MemoryCounter::default();
    for (i, key) in keys.iter().enumerate() {
        if !predicate_results[i] {
            if let Some(entries) = map.get(&key.hash()) {
                for entry in entries {
                    if entry.key.equals(key.as_ref()) {
                        count_value(&entry.value, &mut counter);
                    }
                }
            }
        } else if let Some(entries) = map.get_mut(&key.hash()) {
            entries.retain(|entry| !entry.key.equals(key.as_ref()));
        }
    }
    let mut index = 0;
    keys.retain(|_| {
        let keep = !predicate_results[index];
        index += 1;
        keep
    });
    *cache.memory_total.lock().unwrap() = counter.total_bytes;
    cache.size_in_bytes.store(counter.total_bytes, Ordering::Relaxed);
}

fn try_enforce_limit() {
    let cache = get_cache();
    let old_size = cache.size_in_bytes.load(Ordering::Relaxed);
    let approximate_limit = cache.approximate_limit.load(Ordering::Relaxed);
    if old_size < approximate_limit {
        return;
    }
    let mut keys = cache.keys.lock().unwrap();
    let mut map = cache.map.lock().unwrap();
    // Gather keys with last-use times, newest first.
    let mut keys_with_time: Vec<(i64, Arc<dyn GenericKey>)> = Vec::new();
    for key in keys.iter() {
        if let Some(entries) = map.get(&key.hash()) {
            for entry in entries {
                if entry.key.equals(key.as_ref()) {
                    keys_with_time.push((
                        entry.last_use_time.load(Ordering::Relaxed), key.clone()));
                }
            }
        }
    }
    keys_with_time.sort_by_key(|(time, _)| *time);
    keys_with_time.reverse();

    // Count memory from the newest; stop past 75% of the limit
    // (undershoot so eviction does not run constantly).
    let mut counter = MemoryCounter::default();
    let mut first_bad_index: Option<usize> = None;
    for (i, (_, key)) in keys_with_time.iter().enumerate() {
        if let Some(entries) = map.get(&key.hash()) {
            for entry in entries {
                if entry.key.equals(key.as_ref()) {
                    count_value(&entry.value, &mut counter);
                }
            }
        }
        if (counter.total_bytes as f64) <= approximate_limit as f64 * 0.75 {
            continue;
        }
        first_bad_index = Some(i);
        break;
    }
    let Some(mut first_bad) = first_bad_index else { return };
    let mut need_recount = false;
    if (counter.total_bytes as f64) < approximate_limit as f64 * 1.1 {
        first_bad += 1;
        if first_bad == keys_with_time.len() {
            return;
        }
    } else {
        need_recount = true;
    }
    for (_, key) in &keys_with_time[first_bad..] {
        if let Some(entries) = map.get_mut(&key.hash()) {
            entries.retain(|entry| !entry.key.equals(key.as_ref()));
        }
    }
    *keys = keys_with_time[..first_bad].iter().map(|(_, k)| k.clone()).collect();
    if need_recount {
        counter = MemoryCounter::default();
        for (_, key) in &keys_with_time[..first_bad] {
            if let Some(entries) = map.get(&key.hash()) {
                for entry in entries {
                    if entry.key.equals(key.as_ref()) {
                        count_value(&entry.value, &mut counter);
                    }
                }
            }
        }
    }
    *cache.memory_total.lock().unwrap() = counter.total_bytes;
    cache.size_in_bytes.store(counter.total_bytes, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Clone, PartialEq, Eq)]
    struct StrKey(String);
    impl GenericKey for StrKey {
        fn hash(&self) -> u64 {
            self.0.bytes().fold(5381u64, |h, c| h.wrapping_mul(33) + c as u64)
        }
        fn equals(&self, other: &dyn GenericKey) -> bool {
            other.as_any().downcast_ref::<StrKey>() == Some(self)
        }
        fn to_storable(&self) -> Arc<dyn GenericKey> { Arc::new(self.clone()) }
        fn as_any(&self) -> &dyn Any { self }
    }
    struct Blob(i64);
    impl CachedValue for Blob {
        fn count_memory(&self, memory: &mut MemoryCounter) { memory.add(self.0); }
        fn as_any(&self) -> &dyn Any { self }
    }
    #[test]
    fn cache_hit_and_eviction() {
        clear();
        set_approximate_size_limit(1024 * 1024);
        let key = StrKey("a".into());
        let v1 = get_base(&key, || Arc::new(Blob(10)));
        let v2 = get_base(&key, || Arc::new(Blob(999)));
        assert!(Arc::ptr_eq(&v1, &v2));
        // Shrink the limit below the cached size: eviction runs.
        set_approximate_size_limit(1);
        let v3 = get_base(&key, || Arc::new(Blob(20)));
        assert!(!Arc::ptr_eq(&v1, &v3));
        clear();
        set_approximate_size_limit(1024 * 1024 * 1024);
    }
}

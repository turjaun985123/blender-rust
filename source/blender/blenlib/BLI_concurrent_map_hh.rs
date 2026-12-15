//! Rust port of upstream Blender file `source/blender/blenlib/BLI_concurrent_map.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_concurrent_map.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 198;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Concurrent hash map: add/remove/lookup from many threads, access via
//! accessors so one writer (or many readers) hold a value at a time.
//! Upstream wraps `tbb::concurrent_hash_map` with a mutex+set fallback.
//! Rust version: sharded `RwLock<HashMap>`; accessors own an `Arc` to the
//! value cell, so removal waits for no one but the cell outlives removal
//! (documented divergence).
//!
//! Omissions: no iteration (as upstream); accessor holds a cloned `Arc`
//! instead of locking a bucket for its whole lifetime.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

const SHARDS: usize = 16;

pub struct ConcurrentMap<K, V> {
    shards: Vec<RwLock<HashMap<K, Arc<RwLock<V>>>>>,
}
impl<K, V> Default for ConcurrentMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K, V> ConcurrentMap<K, V> {
    pub fn new() -> Self {
        Self { shards: (0..SHARDS).map(|_| RwLock::new(HashMap::new())).collect() }
    }
}
impl<K: Hash + Eq + Clone, V: Default> ConcurrentMap<K, V> {
    fn shard(&self, key: &K) -> &RwLock<HashMap<K, Arc<RwLock<V>>>> {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut h);
        &self.shards[(h.finish() as usize) % SHARDS]
    }
    /// Write accessor if present.
    pub fn lookup(&self, key: &K) -> Option<MutableAccessor<V>> {
        let cell = self.shard(key).read().unwrap().get(key).cloned()?;
        Some(MutableAccessor { cell })
    }
    /// Read accessor if present.
    pub fn lookup_const(&self, key: &K) -> Option<ConstAccessor<V>> {
        let cell = self.shard(key).read().unwrap().get(key).cloned()?;
        Some(ConstAccessor { cell })
    }
    /// Insert default value if absent; returns (accessor, newly_added).
    pub fn add(&self, key: K) -> (MutableAccessor<V>, bool) {
        let mut map = self.shard(&key).write().unwrap();
        let newly = !map.contains_key(&key);
        let cell = map.entry(key).or_insert_with(|| Arc::new(RwLock::new(V::default()))).clone();
        (MutableAccessor { cell }, newly)
    }
    pub fn remove(&self, key: &K) -> bool {
        self.shard(key).write().unwrap().remove(key).is_some()
    }
    pub fn len(&self) -> usize {
        self.shards.iter().map(|s| s.read().unwrap().len()).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Exclusive access to a value (`accessor->second` upstream; key access is
/// via the caller's key here).
pub struct MutableAccessor<V> {
    cell: Arc<RwLock<V>>,
}
impl<V> MutableAccessor<V> {
    pub fn get(&self) -> RwLockReadGuard<'_, V> {
        self.cell.read().unwrap()
    }
    pub fn get_mut(&self) -> RwLockWriteGuard<'_, V> {
        self.cell.write().unwrap()
    }
}
pub struct ConstAccessor<V> {
    cell: Arc<RwLock<V>>,
}
impl<V> ConstAccessor<V> {
    pub fn get(&self) -> RwLockReadGuard<'_, V> {
        self.cell.read().unwrap()
    }
}

// Keep BuildHasherDefault referenced for custom-hash parity notes.
#[allow(dead_code)]
type DefaultBuildHasher = BuildHasherDefault<std::collections::hash_map::DefaultHasher>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_lookup_remove() {
        let map: ConcurrentMap<i32, i32> = ConcurrentMap::new();
        let (acc, added) = map.add(1);
        assert!(added);
        *acc.get_mut() = 42;
        let (acc2, added2) = map.add(1);
        assert!(!added2);
        assert_eq!(*acc2.get(), 42);
        assert!(map.lookup(&2).is_none());
        assert!(map.remove(&1));
        assert!(!map.remove(&1));
    }
}

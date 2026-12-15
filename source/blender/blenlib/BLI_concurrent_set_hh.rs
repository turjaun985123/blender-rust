//! Rust port of upstream Blender file `source/blender/blenlib/BLI_concurrent_set.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_concurrent_set.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 199;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Concurrent set with stable key addresses: once added, a key is never
//! relocated by growth. Upstream wraps `tbb::concurrent_unordered_set`
//! with a mutex + individually heap-allocated keys fallback. Rust version:
//! sharded maps from key to `Arc<Key>`, so returned references (via `Arc`)
//! stay valid for the set's lifetime.
//!
//! Omissions: heterogeneous lookup (`lookup_key_or_add_as` with a
//! different key type) is approximated by `Borrow`-based lookup only.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, RwLock};

const SHARDS: usize = 16;

pub struct ConcurrentSet<K> {
    shards: Vec<RwLock<HashMap<K, Arc<K>>>>,
}
impl<K> Default for ConcurrentSet<K> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K> ConcurrentSet<K> {
    pub fn new() -> Self {
        Self { shards: (0..SHARDS).map(|_| RwLock::new(HashMap::new())).collect() }
    }
}
impl<K: Hash + Eq + Clone> ConcurrentSet<K> {
    fn shard(&self, key: &K) -> &RwLock<HashMap<K, Arc<K>>> {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut h);
        &self.shards[(h.finish() as usize) % SHARDS]
    }
    /// Look up without adding.
    pub fn lookup_ptr(&self, key: &K) -> Option<Arc<K>> {
        self.shard(key).read().unwrap().get(key).cloned()
    }
    /// Add if absent; returns the stored key (possibly another thread's
    /// equal key).
    pub fn lookup_key_or_add(&self, key: K) -> Arc<K> {
        if let Some(existing) = self.lookup_ptr(&key) {
            return existing;
        }
        let mut map = self.shard(&key).write().unwrap();
        map.entry(key.clone()).or_insert_with(|| Arc::new(key)).clone()
    }
    pub fn size(&self) -> i64 {
        self.shards.iter().map(|s| s.read().unwrap().len() as i64).sum()
    }
    pub fn reserve(&self, _n: i64) {
        // Shards grow on demand; reserving per shard would need the key
        // distribution, so this is intentionally a no-op hint.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intern() {
        let set: ConcurrentSet<String> = ConcurrentSet::new();
        let a = set.lookup_key_or_add("x".to_string());
        let b = set.lookup_key_or_add("x".to_string());
        assert!(Arc::ptr_eq(&a, &b));
        assert_eq!(set.size(), 1);
        assert!(set.lookup_ptr(&"y".to_string()).is_none());
    }
}

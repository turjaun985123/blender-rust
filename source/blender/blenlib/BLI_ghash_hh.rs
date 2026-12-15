//! Rust port of `source/blender/blenlib/BLI_ghash.hh` (commit 7d892b4e).
//! Declaration header for the C-style `GHash`/`GSet` (void-pointer keys and
//! values with hash/compare/free/copy callbacks). The Rust port is typed:
//! `GHash<K, V>` and `GSet<K>` over `HashMap`/`HashSet`, with callback-based
//! ownership replaced by `Drop`/`Clone`. Function names below map to the
//! `BLI_ghash_*` / `BLI_gset_*` / `BLI_ghashutil_*` originals.
//! Omitted: raw-pointer ABI, iterator invalidation rules (borrow checker
//! covers them), bucket-quality introspection (`BLI_ghash_calc_quality*`,
//! internal-API only), and exact upstream hash values for the util hashes
//! (murmur variants use a documented FNV-1a substitute — values differ).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_ghash.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 645;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

/// `GHASH_FLAG_ALLOW_DUPES`.
pub const GHASH_FLAG_ALLOW_DUPES: u32 = 1 << 0;
/// `GHASH_FLAG_ALLOW_SHRINK`.
pub const GHASH_FLAG_ALLOW_SHRINK: u32 = 1 << 1;

/// `blender::GHash` (typed).
#[derive(Clone, Debug)]
pub struct GHash<K, V> {
    map: HashMap<K, V>,
    flags: u32,
    info: &'static str,
}

/// `blender::GSet` (typed).
#[derive(Clone, Debug)]
pub struct GSet<K> {
    set: HashSet<K>,
    flags: u32,
    info: &'static str,
}

impl<K: Hash + Eq, V> GHash<K, V> {
    /// `BLI_ghash_new` / `BLI_ghash_new_ex`.
    pub fn new(info: &'static str) -> Self { Self::new_ex(info, 0) }
    pub fn new_ex(info: &'static str, nentries_reserve: usize) -> Self {
        Self { map: HashMap::with_capacity(nentries_reserve), flags: 0, info }
    }
    pub fn info(&self) -> &'static str { self.info }
    /// `BLI_ghash_copy` (keys/values cloned; upstream copy callbacks).
    pub fn copy(&self) -> Self where K: Clone, V: Clone { self.clone() }
    /// `BLI_ghash_reserve`.
    pub fn reserve(&mut self, nentries_reserve: usize) {
        if self.map.capacity() < nentries_reserve {
            self.map.reserve(nentries_reserve - self.map.len());
        }
    }
    /// `BLI_ghash_insert` (duplicates unchecked upstream; here replaces).
    pub fn insert(&mut self, key: K, val: V) { self.map.insert(key, val); }
    /// `BLI_ghash_reinsert`: true if a new key was added.
    pub fn reinsert(&mut self, key: K, val: V) -> bool {
        self.map.insert(key, val).is_none()
    }
    /// `BLI_ghash_replace_key`: returns previous key if present.
    pub fn replace_key(&mut self, key: K) -> Option<K> where K: Clone {
        // Find equal existing key, swap it out preserving the value.
        let old = self.map.keys().find(|k| *k == &key).cloned_key();
        match old {
            Some(old_key) => {
                let val = self.map.remove(&old_key).expect("present");
                self.map.insert(key, val);
                Some(old_key)
            }
            None => None,
        }
    }
    /// `BLI_ghash_lookup` / `BLI_ghash_lookup_default` / `BLI_ghash_lookup_p`.
    pub fn lookup(&self, key: &K) -> Option<&V> { self.map.get(key) }
    pub fn lookup_default<'a>(&'a self, key: &K, default: &'a V) -> &'a V {
        self.map.get(key).unwrap_or(default)
    }
    pub fn lookup_p(&mut self, key: &K) -> Option<&mut V> { self.map.get_mut(key) }
    /// `BLI_ghash_ensure_p`: true when the key already existed. The returned
    /// entry must be initialised by the caller when false (upstream contract);
    /// here `default` is inserted so the reference is always valid.
    pub fn ensure_p(&mut self, key: K, default: V) -> (bool, &mut V) {
        use std::collections::hash_map::Entry;
        match self.map.entry(key) {
            Entry::Occupied(e) => (true, e.into_mut()),
            Entry::Vacant(e) => (false, e.insert(default)),
        }
    }
    /// `BLI_ghash_remove`.
    pub fn remove(&mut self, key: &K) -> bool { self.map.remove(key).is_some() }
    /// `BLI_ghash_popkey`.
    pub fn popkey(&mut self, key: &K) -> Option<V> { self.map.remove(key) }
    /// `BLI_ghash_clear` / `BLI_ghash_clear_ex`.
    pub fn clear(&mut self) { self.map.clear(); }
    pub fn clear_ex(&mut self, nentries_reserve: usize) {
        self.map.clear();
        self.reserve(nentries_reserve);
        if self.flags & GHASH_FLAG_ALLOW_SHRINK != 0 { self.map.shrink_to_fit(); }
    }
    /// `BLI_ghash_haskey`.
    pub fn haskey(&self, key: &K) -> bool { self.map.contains_key(key) }
    /// `BLI_ghash_pop`: remove an arbitrary entry.
    pub fn pop(&mut self) -> Option<(K, V)> where K: Clone {
        let key = self.map.keys().next()?.clone();
        let val = self.map.remove(&key)?;
        Some((key, val))
    }
    /// `BLI_ghash_len`.
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    /// `BLI_ghash_flag_set` / `BLI_ghash_flag_clear`.
    pub fn flag_set(&mut self, flag: u32) { self.flags |= flag; }
    pub fn flag_clear(&mut self, flag: u32) { self.flags &= !flag; }
    pub fn flags(&self) -> u32 { self.flags }
    /// `GHashIterator` (`BLI_ghashIterator_*`, `GHASH_ITER`).
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> { self.map.iter() }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> { self.map.iter_mut() }
    pub fn keys(&self) -> impl Iterator<Item = &K> { self.map.keys() }
    pub fn values(&self) -> impl Iterator<Item = &V> { self.map.values() }
}

trait ClonedKey<K> { fn cloned_key(&self) -> Option<K>; }
impl<K: Clone> ClonedKey<K> for Option<&K> {
    fn cloned_key(&self) -> Option<K> { self.cloned() }
}

impl<K: Hash + Eq> GSet<K> {
    /// `BLI_gset_new` / `BLI_gset_new_ex`.
    pub fn new(info: &'static str) -> Self { Self::new_ex(info, 0) }
    pub fn new_ex(info: &'static str, nentries_reserve: usize) -> Self {
        Self { set: HashSet::with_capacity(nentries_reserve), flags: 0, info }
    }
    pub fn info(&self) -> &'static str { self.info }
    pub fn copy(&self) -> Self where K: Clone { self.clone() }
    /// `BLI_gset_len`.
    pub fn len(&self) -> usize { self.set.len() }
    pub fn is_empty(&self) -> bool { self.set.is_empty() }
    pub fn flag_set(&mut self, flag: u32) { self.flags |= flag; }
    pub fn flag_clear(&mut self, flag: u32) { self.flags &= !flag; }
    /// `BLI_gset_insert` (unchecked) / `BLI_gset_add` (true if new).
    pub fn insert(&mut self, key: K) { self.set.insert(key); }
    pub fn add(&mut self, key: K) -> bool { self.set.insert(key) }
    /// `BLI_gset_reinsert`: true if new.
    pub fn reinsert(&mut self, key: K) -> bool {
        let existed = self.set.contains(&key);
        if existed { self.set.remove(&key); }
        self.set.insert(key);
        !existed
    }
    /// `BLI_gset_replace_key`.
    pub fn replace_key(&mut self, key: K) -> Option<K> where K: Clone {
        let old = self.set.iter().find(|k| *k == &key).cloned();
        if let Some(old_key) = &old {
            self.set.remove(old_key);
            self.set.insert(key);
        }
        old
    }
    /// `BLI_gset_haskey` / `BLI_gset_lookup`.
    pub fn haskey(&self, key: &K) -> bool { self.set.contains(key) }
    pub fn lookup(&self, key: &K) -> Option<&K> { self.set.get(key) }
    /// `BLI_gset_pop` / `BLI_gset_pop_key` / `BLI_gset_remove`.
    pub fn pop(&mut self) -> Option<K> where K: Clone {
        let key = self.set.iter().next()?.clone();
        self.set.remove(&key);
        Some(key)
    }
    pub fn pop_key(&mut self, key: &K) -> Option<K> { self.set.take(key) }
    pub fn remove(&mut self, key: &K) -> bool { self.set.remove(key) }
    /// `BLI_gset_clear` / `BLI_gset_clear_ex`.
    pub fn clear(&mut self) { self.set.clear(); }
    pub fn clear_ex(&mut self, nentries_reserve: usize) {
        self.set.clear();
        if self.set.capacity() < nentries_reserve {
            self.set.reserve(nentries_reserve);
        }
    }
    /// `GSetIterator` (`BLI_gsetIterator_*`, `GSET_ITER`).
    pub fn iter(&self) -> impl Iterator<Item = &K> { self.set.iter() }
}

/* `BLI_ghashutil_*` hash helpers. */

fn fnv1a(bytes: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in bytes {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}
/// `BLI_ghashutil_ptrhash` / `BLI_ghashutil_ptrcmp`.
pub fn ghashutil_ptrhash<T>(key: *const T) -> u32 {
    let x = key as usize as u64;
    (x ^ (x >> 32)) as u32
}
pub fn ghashutil_ptrcmp<T>(a: *const T, b: *const T) -> bool { a != b }
/// `BLI_ghashutil_strhash_n` / `BLI_ghashutil_strhash_p` / `BLI_ghashutil_strcmp`
/// (cmp returns true when *not* equal, matching upstream convention).
pub fn ghashutil_strhash_n(key: &str, n: usize) -> u32 {
    fnv1a(&key.as_bytes()[..n.min(key.len())])
}
pub fn ghashutil_strhash_p(key: &str) -> u32 { fnv1a(key.as_bytes()) }
pub fn ghashutil_strhash_p_murmur(key: &str) -> u32 { fnv1a(key.as_bytes()) }
pub fn ghashutil_strcmp(a: &str, b: &str) -> bool { a != b }
/// `BLI_ghashutil_uinthash` (integer finaliser) and pointer variants.
pub fn ghashutil_uinthash(mut key: u32) -> u32 {
    key ^= key >> 16;
    key = key.wrapping_mul(0x7feb_352d);
    key ^= key >> 15;
    key = key.wrapping_mul(0x846c_a68b);
    key ^ (key >> 16)
}
pub fn ghashutil_inthash_p(key: &i32) -> u32 { ghashutil_uinthash(*key as u32) }
pub fn ghashutil_inthash_p_murmur(key: &i32) -> u32 { ghashutil_uinthash(*key as u32) }
pub fn ghashutil_inthash_p_simple(key: &i32) -> u32 { *key as u32 }
pub fn ghashutil_intcmp(a: &i32, b: &i32) -> bool { a != b }
/// `BLI_ghashutil_combine_hash`.
pub fn ghashutil_combine_hash(hash_a: usize, hash_b: usize) -> usize {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    hash_a.hash(&mut h);
    hash_b.hash(&mut h);
    h.finish() as usize
}
/// `BLI_ghashutil_uinthash_v4` (+ murmur variant) / `BLI_ghashutil_uinthash_v4_cmp`.
pub fn ghashutil_uinthash_v4(key: &[u32; 4]) -> u32 {
    key.iter().fold(0u32, |acc, &k| acc ^ ghashutil_uinthash(k.wrapping_add(acc)))
}
pub fn ghashutil_uinthash_v4_murmur(key: &[u32; 4]) -> u32 { ghashutil_uinthash_v4(key) }
pub fn ghashutil_uinthash_v4_cmp(a: &[u32; 4], b: &[u32; 4]) -> bool { a != b }

/// `blender::GHashPair` + `BLI_ghashutil_pairalloc`/`pairhash`/`paircmp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GHashPair<A, B> {
    pub first: A,
    pub second: B,
}
pub fn ghashutil_pairhash<A: Hash, B: Hash>(pair: &GHashPair<A, B>) -> u32 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    pair.hash(&mut h);
    h.finish() as u32
}

/// Convenience constructors: `BLI_ghash_ptr_new`, `BLI_ghash_str_new`,
/// `BLI_ghash_int_new`, `BLI_ghash_pair_new` and `BLI_gset_*_new` variants
/// (typed keys make the callback selection unnecessary).
pub fn ghash_ptr_new<V>(info: &'static str) -> GHash<usize, V> { GHash::new(info) }
pub fn ghash_str_new<V>(info: &'static str) -> GHash<String, V> { GHash::new(info) }
pub fn ghash_int_new<V>(info: &'static str) -> GHash<i32, V> { GHash::new(info) }
pub fn ghash_pair_new<A: Hash + Eq, B: Hash + Eq, V>(info: &'static str) -> GHash<GHashPair<A, B>, V> {
    GHash::new(info)
}
pub fn gset_ptr_new(info: &'static str) -> GSet<usize> { GSet::new(info) }
pub fn gset_str_new(info: &'static str) -> GSet<String> { GSet::new(info) }
pub fn gset_int_new(info: &'static str) -> GSet<i32> { GSet::new(info) }
pub fn gset_pair_new<A: Hash + Eq, B: Hash + Eq>(info: &'static str) -> GSet<GHashPair<A, B>> {
    GSet::new(info)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ghash_ops() {
        let mut gh = GHash::new("test");
        gh.insert("a", 1);
        assert!(gh.reinsert("b", 2));
        assert!(!gh.reinsert("b", 3));
        assert_eq!(gh.lookup(&"b"), Some(&3));
        assert_eq!(gh.lookup_default(&"z", &9), &9);
        let (existed, v) = gh.ensure_p("c", 4);
        assert!(!existed);
        *v = 5;
        assert_eq!(gh.popkey(&"c"), Some(5));
        assert_eq!(gh.len(), 2);
    }
    #[test]
    fn gset_ops() {
        let mut gs = GSet::new("test");
        assert!(gs.add(1));
        assert!(!gs.add(1));
        assert!(gs.haskey(&1));
        assert_eq!(gs.pop_key(&1), Some(1));
        assert!(gs.is_empty());
        assert_ne!(ghashutil_strhash_p("abc"), ghashutil_strhash_p("abd"));
    }
}

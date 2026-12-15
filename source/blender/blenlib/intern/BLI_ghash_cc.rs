//! Conversion of `source/blender/blenlib/intern/BLI_ghash.cc`.
//! Original: C-style `GHash`/`GSet` — chained hash table over `void*`
//! keys/values with caller hash/compare/free/copy callbacks, prime bucket
//! counts (`hashsizes`), expand/contract, flags `GHASH_FLAG_ALLOW_DUPES` /
//! `GHASH_FLAG_ALLOW_SHRINK`, iterators, `BLI_ghash_calc_quality`.
//! Rust: generic `GHash<K, V>` / `GSet<K>` backed by `HashMap`/`HashSet`;
//! callbacks become `Hash + Eq` bounds and ownership (free callbacks are
//! `Drop`); `*_p` pointer-out APIs become `Option<&mut V>` / entry results.
//! Omissions (written-partial): prime-size bucket table + chaining layout,
//! duplicate keys under `ALLOW_DUPES` (debug-only upstream; insert asserts),
//! exact `calc_quality` bucket-chain statistics (load-based approximation),
//! `void*` type erasure.

use std::borrow::Borrow;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hash};

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_ghash.cc";
pub const ORIGINAL_LINES: u32 = 1223;
pub const STATUS: &str = "written-partial";

/// Original: `GHASH_FLAG_ALLOW_DUPES`.
pub const GHASH_FLAG_ALLOW_DUPES: u32 = 1 << 0;
/// Original: `GHASH_FLAG_ALLOW_SHRINK`.
pub const GHASH_FLAG_ALLOW_SHRINK: u32 = 1 << 1;

/// Original: `struct GHash` (generic, owning).
#[derive(Clone)]
pub struct GHash<K, V, S = std::collections::hash_map::RandomState> {
    map: HashMap<K, V, S>,
    flag: u32,
    info: &'static str,
}

impl<K: Eq + Hash, V> GHash<K, V> {
    /// Original: `BLI_ghash_new(hashfp, cmpfp, info)`.
    pub fn new(info: &'static str) -> Self {
        Self::new_ex(info, 0)
    }
    /// Original: `BLI_ghash_new_ex(..., nentries_reserve)`.
    pub fn new_ex(info: &'static str, nentries_reserve: u32) -> Self {
        Self {
            map: HashMap::with_capacity(nentries_reserve as usize),
            flag: 0,
            info,
        }
    }
}

impl<K: Eq + Hash, V, S: BuildHasher> GHash<K, V, S> {
    pub fn info(&self) -> &'static str {
        self.info
    }
    /// Original: `BLI_ghash_copy(gh, keycopyfp, valcopyfp)` — closures copy.
    pub fn copy_with<K2: Eq + Hash, V2>(
        &self,
        mut key_copy: impl FnMut(&K) -> K2,
        mut val_copy: impl FnMut(&V) -> V2,
    ) -> GHash<K2, V2> {
        GHash {
            map: self.map.iter().map(|(k, v)| (key_copy(k), val_copy(v))).collect(),
            flag: self.flag,
            info: self.info,
        }
    }
    /// Original: `BLI_ghash_reserve(gh, nentries_reserve)`.
    pub fn reserve(&mut self, nentries_reserve: u32) {
        let want = nentries_reserve as usize;
        if want > self.map.len() {
            self.map.reserve(want - self.map.len());
        }
    }
    /// Original: `BLI_ghash_len`.
    pub fn len(&self) -> u32 {
        self.map.len() as u32
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// Original: `BLI_ghash_insert` — key must not already exist.
    pub fn insert(&mut self, key: K, val: V) {
        assert!(!self.map.contains_key(&key), "BLI_ghash_insert: duplicate key");
        self.map.insert(key, val);
    }
    /// Original: `BLI_ghash_reinsert` — insert or replace (freeing old
    /// key/value via Drop); returns true if an existing entry was replaced.
    pub fn reinsert(&mut self, key: K, val: V) -> bool {
        self.map.insert(key, val).is_some()
    }
    /// Original: `BLI_ghash_replace_key` — swap stored key for an equal one,
    /// returning the previous key (`None` if absent).
    pub fn replace_key(&mut self, key: K) -> Option<K> {
        match self.map.remove_entry(&key) {
            Some((old_key, val)) => {
                self.map.insert(key, val);
                Some(old_key)
            }
            None => None,
        }
    }
    /// Original: `BLI_ghash_lookup`.
    pub fn lookup<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.map.get(key)
    }
    /// Original: `BLI_ghash_lookup_default`.
    pub fn lookup_default<'a, Q: Eq + Hash + ?Sized>(&'a self, key: &Q, val_default: &'a V) -> &'a V
    where
        K: Borrow<Q>,
    {
        self.map.get(key).unwrap_or(val_default)
    }
    /// Original: `BLI_ghash_lookup_p`.
    pub fn lookup_p<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        self.map.get_mut(key)
    }
    /// Original: `BLI_ghash_ensure_p(gh, key, &r_val)` — returns
    /// `(value_ref, haskey)`; a missing entry is created with
    /// `V::default()` for the caller to fill (upstream leaves it unset).
    pub fn ensure_p(&mut self, key: K) -> (&mut V, bool)
    where
        V: Default,
    {
        match self.map.entry(key) {
            Entry::Occupied(e) => (e.into_mut(), true),
            Entry::Vacant(e) => (e.insert(V::default()), false),
        }
    }
    /// Original: `BLI_ghash_ensure_p_ex` — also exposes the stored key.
    /// Returns `(stored_key_clone, value_ref, haskey)`; the key is cloned
    /// because safe Rust cannot lend key and value mutably at once here.
    pub fn ensure_p_ex(&mut self, key: K) -> (K, &mut V, bool)
    where
        K: Clone,
        V: Default,
    {
        let existed = self.map.contains_key(&key);
        let stored = if existed {
            self.map.get_key_value(&key).unwrap().0.clone()
        } else {
            key.clone()
        };
        let value = self.map.entry(key).or_default();
        (stored, value, existed)
    }
    /// Original: `BLI_ghash_remove(gh, key, keyfreefp, valfreefp)`.
    pub fn remove<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.map.remove(key).is_some()
    }
    /// Original: `BLI_ghash_popkey(gh, key, keyfreefp)` — returns value.
    pub fn popkey<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        self.map.remove(key)
    }
    /// Original: `BLI_ghash_haskey`.
    pub fn haskey<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.map.contains_key(key)
    }
    /// Original: `BLI_ghash_pop(gh, state, &r_key, &r_val)` — removes an
    /// arbitrary entry; iteration state is unnecessary here.
    pub fn pop(&mut self) -> Option<(K, V)>
    where
        K: Clone,
    {
        let key = self.map.keys().next()?.clone_key();
        self.map.remove_entry(&key)
    }
    /// Original: `BLI_ghash_clear_ex(gh, keyfree, valfree, nentries_reserve)`.
    pub fn clear_ex(&mut self, nentries_reserve: u32) {
        self.map.clear();
        if self.flag & GHASH_FLAG_ALLOW_SHRINK != 0 {
            self.map.shrink_to(nentries_reserve as usize);
        }
        self.reserve(nentries_reserve);
    }
    /// Original: `BLI_ghash_clear` / `BLI_ghash_free` (Drop frees).
    pub fn clear(&mut self) {
        self.clear_ex(0);
    }
    /// Original: `BLI_ghash_flag_set` / `BLI_ghash_flag_clear`.
    pub fn flag_set(&mut self, flag: u32) {
        self.flag |= flag;
    }
    pub fn flag_clear(&mut self, flag: u32) {
        self.flag &= !flag;
    }
    pub fn flag(&self) -> u32 {
        self.flag
    }
    /// Original: `GHashIterator` (`BLI_ghashIterator_*`, `GHASH_ITER`).
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.map.iter()
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.map.iter_mut()
    }
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.map.keys()
    }
    /// Original: `BLI_ghash_buckets_len`.
    pub fn buckets_len(&self) -> i32 {
        self.map.capacity() as i32
    }
    /// Original: `BLI_ghash_calc_quality(_ex)` — 1.0 is ideal upstream
    /// (uniform chains); approximated from load factor.
    pub fn calc_quality(&self) -> f64 {
        if self.map.is_empty() || self.map.capacity() == 0 {
            return 1.0;
        }
        let load = self.map.len() as f64 / self.map.capacity() as f64;
        (1.0 - (load - 0.5).abs()).clamp(0.0, 1.0)
    }
}

/// Helper so `pop` need not bound `K: Clone` at the impl level.
trait CloneKey {
    fn clone_key(&self) -> Self;
}
impl<K: Clone> CloneKey for K {
    fn clone_key(&self) -> Self {
        self.clone()
    }
}

/// Original: `struct GSet` (a `GHash` with `GHASH_FLAG_IS_GSET` upstream).
#[derive(Clone)]
pub struct GSet<K, S = std::collections::hash_map::RandomState> {
    set: HashSet<K, S>,
    flag: u32,
    info: &'static str,
}
impl<K: Eq + Hash> GSet<K> {
    /// Original: `BLI_gset_new(hashfp, cmpfp, info)`.
    pub fn new(info: &'static str) -> Self {
        Self::new_ex(info, 0)
    }
    /// Original: `BLI_gset_new_ex(..., nentries_reserve)`.
    pub fn new_ex(info: &'static str, nentries_reserve: u32) -> Self {
        Self { set: HashSet::with_capacity(nentries_reserve as usize), flag: 0, info }
    }
}
impl<K: Eq + Hash, S: BuildHasher> GSet<K, S> {
    pub fn info(&self) -> &'static str {
        self.info
    }
    /// Original: `BLI_gset_copy(gs, keycopyfp)`.
    pub fn copy_with<K2: Eq + Hash>(&self, mut key_copy: impl FnMut(&K) -> K2) -> GSet<K2> {
        GSet { set: self.set.iter().map(&mut key_copy).collect(), flag: self.flag, info: self.info }
    }
    /// Original: `BLI_gset_len`.
    pub fn len(&self) -> u32 {
        self.set.len() as u32
    }
    pub fn is_empty(&self) -> bool {
        self.set.is_empty()
    }
    /// Original: `BLI_gset_insert` — key must not exist.
    pub fn insert(&mut self, key: K) {
        assert!(self.set.insert(key), "BLI_gset_insert: duplicate key");
    }
    /// Original: `BLI_gset_add` — true if newly added.
    pub fn add(&mut self, key: K) -> bool {
        self.set.insert(key)
    }
    /// Original: `BLI_gset_ensure_p_ex(gs, key, &r_key)` — `(stored, existed)`.
    pub fn ensure_p_ex(&mut self, key: K) -> (&K, bool)
    where
        K: Clone,
    {
        if self.set.contains(&key) {
            (self.set.get(&key).unwrap(), true)
        } else {
            self.set.insert(key.clone_key());
            (self.set.get(&key).unwrap(), false)
        }
    }
    /// Original: `BLI_gset_reinsert(gs, key, keyfreefp)` — true if replaced.
    pub fn reinsert(&mut self, key: K) -> bool {
        self.set.replace(key).is_some()
    }
    /// Original: `BLI_gset_replace_key`.
    pub fn replace_key(&mut self, key: K) -> Option<K> {
        self.set.replace(key)
    }
    /// Original: `BLI_gset_remove(gs, key, keyfreefp)`.
    pub fn remove<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.set.remove(key)
    }
    /// Original: `BLI_gset_haskey`.
    pub fn haskey<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.set.contains(key)
    }
    /// Original: `BLI_gset_lookup` — the stored key equal to `key`.
    pub fn lookup<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<&K>
    where
        K: Borrow<Q>,
    {
        self.set.get(key)
    }
    /// Original: `BLI_gset_pop_key` — remove and return stored key.
    pub fn pop_key<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<K>
    where
        K: Borrow<Q>,
    {
        self.set.take(key)
    }
    /// Original: `BLI_gset_pop(gs, state, &r_key)` — arbitrary entry.
    pub fn pop(&mut self) -> Option<K>
    where
        K: Clone,
    {
        let key = self.set.iter().next()?.clone();
        self.set.take(&key)
    }
    /// Original: `BLI_gset_clear_ex(gs, keyfreefp, nentries_reserve)`.
    pub fn clear_ex(&mut self, nentries_reserve: u32) {
        self.set.clear();
        if self.flag & GHASH_FLAG_ALLOW_SHRINK != 0 {
            self.set.shrink_to(nentries_reserve as usize);
        }
        if (nentries_reserve as usize) > self.set.len() {
            self.set.reserve(nentries_reserve as usize - self.set.len());
        }
    }
    /// Original: `BLI_gset_clear` / `BLI_gset_free` (Drop frees).
    pub fn clear(&mut self) {
        self.clear_ex(0);
    }
    pub fn flag_set(&mut self, flag: u32) {
        self.flag |= flag;
    }
    pub fn flag_clear(&mut self, flag: u32) {
        self.flag &= !flag;
    }
    /// Original: `GSetIterator` (`BLI_gsetIterator_*`, `GSET_ITER`).
    pub fn iter(&self) -> impl Iterator<Item = &K> {
        self.set.iter()
    }
    /// Original: `BLI_gset_buckets_len`.
    pub fn buckets_len(&self) -> i32 {
        self.set.capacity() as i32
    }
    /// Original: `BLI_gset_calc_quality(_ex)` (approximated, see GHash).
    pub fn calc_quality(&self) -> f64 {
        if self.set.is_empty() || self.set.capacity() == 0 {
            return 1.0;
        }
        let load = self.set.len() as f64 / self.set.capacity() as f64;
        (1.0 - (load - 0.5).abs()).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ghash_ops() {
        let mut gh = GHash::new_ex("test", 16);
        gh.insert("a", 1);
        assert!(!gh.reinsert("b", 2));
        assert!(gh.reinsert("b", 3));
        assert_eq!(gh.lookup(&"b"), Some(&3));
        assert_eq!(gh.lookup_default(&"z", &9), &9);
        let (v, existed) = gh.ensure_p("c");
        assert!(!existed);
        *v = 4;
        let (_, existed) = gh.ensure_p("c");
        assert!(existed);
        assert_eq!(gh.len(), 3);
        assert_eq!(gh.popkey(&"a"), Some(1));
        assert!(gh.remove(&"b") && !gh.remove(&"b"));
        assert_eq!(gh.replace_key("c"), Some("c"));
        gh.flag_set(GHASH_FLAG_ALLOW_SHRINK);
        gh.clear();
        assert!(gh.is_empty());
    }
    #[test]
    fn gset_ops() {
        let mut gs = GSet::new("test");
        gs.insert(1);
        assert!(!gs.add(1) && gs.add(2));
        assert!(gs.haskey(&2));
        assert_eq!(gs.lookup(&2), Some(&2));
        assert_eq!(gs.pop_key(&2), Some(2));
        assert_eq!(gs.len(), 1);
        let (stored, existed) = gs.ensure_p_ex(1);
        assert!(existed && *stored == 1);
        let (_, existed) = gs.ensure_p_ex(5);
        assert!(!existed);
    }
}

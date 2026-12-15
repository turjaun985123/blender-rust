//! Conversion of `source/blender/blenlib/BLI_map.hh`.
//! Original: `blender::Map<Key, Value, ...>`, open-addressing hash map
//! (load factor 1/2, inline buffer, custom hash/equality/probing).
//! Rust: `std::collections::HashMap`-backed; semantics/API shape preserved,
//! iteration order unspecified as upstream.
//! Omissions (written-partial): slot probing/`ProbingStrategy`, inline
//! buffer, custom Hash/IsEqual beyond `BuildHasher`, allocator parameter,
//! exact `removed_amount`/`count_collisions` (no tombstones; report 0),
//! `print_stats`, exact slot `size_per_element` (approximated).

use std::borrow::Borrow;
use std::collections::hash_map::{self, Entry, RandomState};
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_map.hh";
pub const ORIGINAL_LINES: u32 = 1383;
pub const STATUS: &str = "written-partial";

/// Original: `blender::MapItem<Key, Value>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapItem<'a, K, V> {
    pub key: &'a K,
    pub value: &'a V,
}
/// Original: `blender::MutableMapItem<Key, Value>`.
#[derive(Debug, PartialEq, Eq)]
pub struct MutableMapItem<'a, K, V> {
    pub key: &'a K,
    pub value: &'a mut V,
}
impl<'a, K, V> From<MutableMapItem<'a, K, V>> for MapItem<'a, K, V> {
    fn from(i: MutableMapItem<'a, K, V>) -> Self {
        MapItem { key: i.key, value: i.value }
    }
}

/// Original: `blender::Map<Key, Value>`.
#[derive(Clone)]
pub struct Map<K, V, S = RandomState> {
    inner: HashMap<K, V, S>,
}
impl<K, V> Map<K, V, RandomState> {
    /// Original: `Map(Allocator = {})`.
    pub fn new() -> Self {
        Self { inner: HashMap::new() }
    }
    /// Original: `Map(Span<pair>)` / initializer-list constructor (uses `add`).
    pub fn from_items(items: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Eq + Hash,
    {
        let mut m = Self::new();
        for (k, v) in items {
            m.add(k, v);
        }
        m
    }
}
impl<K, V, S: Default> Default for Map<K, V, S> {
    fn default() -> Self {
        Self { inner: HashMap::default() }
    }
}

impl<K: Eq + Hash, V, S: BuildHasher> Map<K, V, S> {
    pub fn with_hasher(hasher: S) -> Self {
        Self { inner: HashMap::with_hasher(hasher) }
    }
    /// Original: `add_new` — asserts key absent.
    pub fn add_new(&mut self, key: K, value: V) {
        assert!(!self.inner.contains_key(&key), "Map::add_new: key present");
        self.inner.insert(key, value);
    }
    /// Original: `add` — insert if absent; true if added.
    pub fn add(&mut self, key: K, value: V) -> bool {
        match self.inner.entry(key) {
            Entry::Vacant(e) => {
                e.insert(value);
                true
            }
            Entry::Occupied(_) => false,
        }
    }
    /// Original: `add_overwrite` — insert or replace; true if newly added.
    pub fn add_overwrite(&mut self, key: K, value: V) -> bool {
        self.inner.insert(key, value).is_none()
    }
    /// Original: `contains` / `contains_as`.
    pub fn contains<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.inner.contains_key(key)
    }
    /// Original: `remove`; true if removed.
    pub fn remove<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.inner.remove(key).is_some()
    }
    /// Original: `remove_contained` — asserts presence.
    pub fn remove_contained<Q: Eq + Hash + ?Sized>(&mut self, key: &Q)
    where
        K: Borrow<Q>,
    {
        assert!(self.remove(key), "Map::remove_contained: key absent");
    }
    /// Original: `pop` — asserts presence.
    pub fn pop<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> V
    where
        K: Borrow<Q>,
    {
        self.inner.remove(key).expect("Map::pop: key absent")
    }
    /// Original: `pop_try`.
    pub fn pop_try<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        self.inner.remove(key)
    }
    /// Original: `pop_default`.
    pub fn pop_default<Q: Eq + Hash + ?Sized>(&mut self, key: &Q, default_value: V) -> V
    where
        K: Borrow<Q>,
    {
        self.inner.remove(key).unwrap_or(default_value)
    }
    /// Original: `add_or_modify(key, create, modify)`; upstream constructs
    /// through a raw `Value*`, here `create` returns `(value, result)`.
    pub fn add_or_modify<R>(
        &mut self,
        key: K,
        create: impl FnOnce() -> (V, R),
        modify: impl FnOnce(&mut V) -> R,
    ) -> R {
        match self.inner.entry(key) {
            Entry::Vacant(e) => {
                let (v, r) = create();
                e.insert(v);
                r
            }
            Entry::Occupied(mut e) => modify(e.get_mut()),
        }
    }
    /// Original: `lookup_ptr` (const).
    pub fn lookup_ptr<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.inner.get(key)
    }
    /// Original: `lookup_ptr` (mutable).
    pub fn lookup_ptr_mut<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        self.inner.get_mut(key)
    }
    /// Original: `lookup_try` (copies value).
    pub fn lookup_try<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        V: Clone,
    {
        self.inner.get(key).cloned()
    }
    /// Original: `lookup` — asserts presence.
    pub fn lookup<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> &V
    where
        K: Borrow<Q>,
    {
        self.inner.get(key).expect("Map::lookup: key absent")
    }
    pub fn lookup_mut<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> &mut V
    where
        K: Borrow<Q>,
    {
        self.inner.get_mut(key).expect("Map::lookup: key absent")
    }
    /// Original: `lookup_default`.
    pub fn lookup_default<Q: Eq + Hash + ?Sized>(&self, key: &Q, default_value: V) -> V
    where
        K: Borrow<Q>,
        V: Clone,
    {
        self.inner.get(key).cloned().unwrap_or(default_value)
    }
    /// Original: `lookup_or_add`.
    pub fn lookup_or_add(&mut self, key: K, value: V) -> &mut V {
        self.inner.entry(key).or_insert(value)
    }
    /// Original: `lookup_or_add_cb`.
    pub fn lookup_or_add_cb(&mut self, key: K, create: impl FnOnce() -> V) -> &mut V {
        self.inner.entry(key).or_insert_with(create)
    }
    /// Original: `lookup_or_add_default`.
    pub fn lookup_or_add_default(&mut self, key: K) -> &mut V
    where
        V: Default,
    {
        self.inner.entry(key).or_default()
    }
    /// Original: `lookup_key` — stored key, asserts presence.
    pub fn lookup_key<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> &K
    where
        K: Borrow<Q>,
    {
        self.lookup_key_ptr(key).expect("Map::lookup_key: key absent")
    }
    /// Original: `lookup_key_ptr`.
    pub fn lookup_key_ptr<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<&K>
    where
        K: Borrow<Q>,
    {
        self.inner.get_key_value(key).map(|(k, _)| k)
    }
    /// Original: `foreach_item`.
    pub fn foreach_item(&self, mut func: impl FnMut(&K, &V)) {
        for (k, v) in &self.inner {
            func(k, v);
        }
    }
    /// Original: `keys()` / `KeyIterator`.
    pub fn keys(&self) -> hash_map::Keys<'_, K, V> {
        self.inner.keys()
    }
    /// Original: `values()` const / `ValueIterator`.
    pub fn values(&self) -> hash_map::Values<'_, K, V> {
        self.inner.values()
    }
    /// Original: `values()` mutable / `MutableValueIterator`.
    pub fn values_mut(&mut self) -> hash_map::ValuesMut<'_, K, V> {
        self.inner.values_mut()
    }
    /// Original: `items()` const / `ItemIterator`.
    pub fn items(&self) -> impl Iterator<Item = MapItem<'_, K, V>> {
        self.inner.iter().map(|(key, value)| MapItem { key, value })
    }
    /// Original: `items()` mutable / `MutableItemIterator`.
    pub fn items_mut(&mut self) -> impl Iterator<Item = MutableMapItem<'_, K, V>> {
        self.inner.iter_mut().map(|(key, value)| MutableMapItem { key, value })
    }
    /// Original: `remove_if`; returns count removed.
    pub fn remove_if(&mut self, mut pred: impl FnMut(MutableMapItem<'_, K, V>) -> bool) -> i64 {
        let prev = self.inner.len();
        self.inner.retain(|key, value| !pred(MutableMapItem { key, value }));
        (prev - self.inner.len()) as i64
    }
    /// Original: `size()`.
    pub fn size(&self) -> i64 {
        self.inner.len() as i64
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    /// Original: `capacity()` (total slots; approximated).
    pub fn capacity(&self) -> i64 {
        self.inner.capacity() as i64
    }
    /// Original: `removed_amount()` — 0, no tombstones (see header).
    pub fn removed_amount(&self) -> i64 {
        0
    }
    /// Original: `size_per_element()` (approximated).
    pub fn size_per_element(&self) -> i64 {
        (std::mem::size_of::<K>() + std::mem::size_of::<V>()) as i64
    }
    /// Original: `size_in_bytes()` (approximated).
    pub fn size_in_bytes(&self) -> i64 {
        self.size_per_element() * self.capacity()
    }
    /// Original: `reserve(n)` usable entries.
    pub fn reserve(&mut self, n: i64) {
        if n > self.inner.len() as i64 {
            self.inner.reserve(n as usize - self.inner.len());
        }
    }
    /// Original: `clear()` (drops capacity).
    pub fn clear(&mut self) {
        self.inner.clear();
        self.inner.shrink_to_fit();
    }
    /// Original: `clear_and_keep_capacity()`.
    pub fn clear_and_keep_capacity(&mut self) {
        self.inner.clear();
    }
    /// Original: `count_collisions(key)` — unobservable via HashMap; 0.
    pub fn count_collisions<Q: Eq + Hash + ?Sized>(&self, _key: &Q) -> i64
    where
        K: Borrow<Q>,
    {
        0
    }
}

impl<K: Eq + Hash, V: PartialEq, S: BuildHasher> PartialEq for Map<K, V, S> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}
impl<K: Eq + Hash, V: Eq, S: BuildHasher> Eq for Map<K, V, S> {}
impl<K: Eq + Hash, V, S: BuildHasher + Default> FromIterator<(K, V)> for Map<K, V, S> {
    fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self {
        let mut m = Self::default();
        m.extend(iter);
        m
    }
}
impl<K: Eq + Hash, V, S: BuildHasher> Extend<(K, V)> for Map<K, V, S> {
    fn extend<T: IntoIterator<Item = (K, V)>>(&mut self, iter: T) {
        for (k, v) in iter {
            self.add(k, v);
        }
    }
}
impl<K: std::fmt::Debug, V: std::fmt::Debug, S> std::fmt::Debug for Map<K, V, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.inner.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_semantics() {
        let mut m = Map::from_items([(1, "a"), (2, "b"), (1, "x")]);
        assert_eq!(m.size(), 2);
        assert!(!m.add(1, "y"));
        assert_eq!(m.lookup(&1), &"a");
        assert!(!m.add_overwrite(1, "y")); // existed
        assert!(m.add_overwrite(3, "c")); // new
        assert_eq!(m.lookup_try(&1), Some("y"));
        assert_eq!(m.lookup_default(&9, "d"), "d");
    }
    #[test]
    fn pop_remove_modify() {
        let mut m: Map<i32, i32> = Map::new();
        *m.lookup_or_add_default(3) += 5;
        assert_eq!(m.add_or_modify(3, || (0, "created"), |v| { *v += 1; "modified" }), "modified");
        assert_eq!(m.add_or_modify(4, || (7, "created"), |_| "modified"), "created");
        assert_eq!(m.pop(&3), 6);
        assert_eq!(m.pop_try(&3), None);
        assert_eq!(m.pop_default(&3, 42), 42);
        m.add_new(1, 10);
        m.add_new(2, 20);
        assert_eq!(m.remove_if(|i| *i.value > 15), 1);
        assert!(m.contains(&1) && !m.contains(&2));
        assert_eq!(m.items().count(), 2); // keys 4 and 1
    }
}

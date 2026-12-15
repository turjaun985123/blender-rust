//! Rust equivalent of upstream Blender file `source/blender/blenlib/BLI_vector_set.hh`
//! (upstream commit 7d892b4e): `blender::VectorSet<Key, ...>`, an ordered set whose
//! keys live in one contiguous array (insertion order until a removal swaps the last
//! key into the gap) with an open-addressing slot table of indices beside it.
//! Core operations are O(1) amortized expected; max load factor 1/2, as upstream.
//!
//! Omitted (hence `written-partial`): the `ProbingStrategy`, `Slot` and `Allocator`
//! template parameters and the inline key buffer (linear probing and a plain `Vec`
//! are used instead, so `is_inline` is nominal), and `print_stats` returns a string
//! instead of printing `HashTableStats`. Hash/equality customization is available
//! through the `S: BuildHasher` parameter and the borrowed `*_as` lookups.

use std::borrow::Borrow;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash, Hasher};
use std::ops::{Index, Range};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_vector_set.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1168;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Empty,
    Occupied(usize),
    Removed,
}

/// Ordered set with contiguous keys, original: `blender::VectorSet<Key>`.
#[derive(Debug, Clone)]
pub struct VectorSet<Key, S: BuildHasher = RandomState> {
    keys: Vec<Key>,
    slots: Vec<Slot>,
    removed_slots: usize,
    occupied_and_removed: usize,
    hash_builder: S,
}

impl<Key: Hash + Eq> Default for VectorSet<Key> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Key: Hash + Eq> VectorSet<Key> {
    /// Original: `VectorSet()` — cheap, no allocation until first insertion.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }

    /// Original: `VectorSet(Span<Key>)` / initializer-list constructor (dedupes).
    pub fn from_slice(keys: &[Key]) -> Self
    where
        Key: Clone,
    {
        let mut set = Self::new();
        set.add_multiple(keys);
        set
    }
}

impl<Key: Hash + Eq, S: BuildHasher> VectorSet<Key, S> {
    /// Original: `VectorSet(Hash, IsEqual)` — custom hash state.
    pub fn with_hasher(hash_builder: S) -> Self {
        Self {
            keys: Vec::new(),
            slots: vec![Slot::Empty],
            removed_slots: 0,
            occupied_and_removed: 0,
            hash_builder,
        }
    }

    fn hash_of<Q: Hash + ?Sized>(&self, key: &Q) -> u64 {
        let mut hasher = self.hash_builder.build_hasher();
        key.hash(&mut hasher);
        hasher.finish()
    }

    /// Probe for `key`; returns (slot index, key index if present).
    /// Stops at the first empty slot; remembers the first tombstone for insertion.
    fn probe<Q>(&self, key: &Q) -> (usize, Option<usize>)
    where
        Key: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let mask = self.slots.len() - 1;
        let mut slot_index = (self.hash_of(key) as usize) & mask;
        let mut first_removed = None;
        loop {
            match self.slots[slot_index] {
                Slot::Empty => return (first_removed.unwrap_or(slot_index), None),
                Slot::Removed => {
                    if first_removed.is_none() {
                        first_removed = Some(slot_index);
                    }
                }
                Slot::Occupied(index) => {
                    if self.keys[index].borrow() == key {
                        return (slot_index, Some(index));
                    }
                }
            }
            slot_index = (slot_index + 1) & mask;
        }
    }

    fn usable_slots(&self) -> usize {
        self.slots.len() / 2
    }

    fn ensure_can_add(&mut self) {
        if self.occupied_and_removed >= self.usable_slots() {
            let needed = (self.size() + 1).max(4);
            self.realloc_and_reinsert(needed);
        }
    }

    /// Original: `realloc_and_reinsert(n)` — grow so `n` keys fit, dropping tombstones.
    fn realloc_and_reinsert(&mut self, n: usize) {
        let mut total = 8usize;
        while total / 2 < n {
            total *= 2;
        }
        self.slots = vec![Slot::Empty; total];
        self.removed_slots = 0;
        self.occupied_and_removed = self.keys.len();
        for index in 0..self.keys.len() {
            let mask = total - 1;
            let mut slot_index = (self.hash_of(&self.keys[index]) as usize) & mask;
            while self.slots[slot_index] != Slot::Empty {
                slot_index = (slot_index + 1) & mask;
            }
            self.slots[slot_index] = Slot::Occupied(index);
        }
    }

    /// Original: `size()`.
    pub fn size(&self) -> usize {
        self.keys.len()
    }
    /// Original: `is_empty()`.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
    /// Original: `capacity()` — number of slots (debugging).
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }
    /// Original: `removed_amount()` (debugging).
    pub fn removed_amount(&self) -> usize {
        self.removed_slots
    }
    /// Original: `is_inline()` (nominal; see module docs).
    pub fn is_inline(&self) -> bool {
        self.keys.capacity() == 0
    }
    /// Original: `index_range()`.
    pub fn index_range(&self) -> Range<usize> {
        0..self.size()
    }
    /// Original: `as_span()` / `operator Span<Key>()`.
    pub fn as_span(&self) -> &[Key] {
        &self.keys
    }
    /// Original: `data()` / `begin()`/`end()` as an iterator.
    pub fn data(&self) -> *const Key {
        self.keys.as_ptr()
    }
    pub fn iter(&self) -> std::slice::Iter<'_, Key> {
        self.keys.iter()
    }
    /// Original: `size_per_element()` / `size_in_bytes()` (debugging).
    pub fn size_per_element(&self) -> usize {
        std::mem::size_of::<Slot>() + std::mem::size_of::<Key>()
    }
    pub fn size_in_bytes(&self) -> usize {
        std::mem::size_of::<Slot>() * self.slots.len()
            + std::mem::size_of::<Key>() * self.usable_slots()
    }

    /// Original: `reserve(n)` — hold `n` keys without another grow.
    pub fn reserve(&mut self, n: usize) {
        if self.usable_slots() < n {
            self.realloc_and_reinsert(n);
        }
    }

    /// Original: `add_new(key)` — caller guarantees absence.
    pub fn add_new(&mut self, key: Key) {
        debug_assert!(!self.contains(&key));
        self.ensure_can_add();
        let (slot_index, _) = self.probe(&key);
        if self.slots[slot_index] == Slot::Removed {
            self.removed_slots -= 1;
        } else {
            self.occupied_and_removed += 1;
        }
        self.slots[slot_index] = Slot::Occupied(self.keys.len());
        self.keys.push(key);
    }

    /// Original: `add(key)` — true if newly added.
    pub fn add(&mut self, key: Key) -> bool {
        if self.contains(&key) {
            false
        } else {
            self.add_new(key);
            true
        }
    }

    /// Original: `add_overwrite(key)` — replace in place if present (index kept).
    /// True if newly added.
    pub fn add_overwrite(&mut self, key: Key) -> bool {
        match self.index_of_try(&key) {
            Some(index) => {
                self.keys[index] = key;
                false
            }
            None => {
                self.add_new(key);
                true
            }
        }
    }

    /// Original: `add_multiple(Span<Key>)`.
    pub fn add_multiple(&mut self, keys: &[Key])
    where
        Key: Clone,
    {
        for key in keys {
            self.add(key.clone());
        }
    }

    /// Original: `contains(key)` / `contains_as<Q>(key)` (borrowed lookup).
    pub fn contains(&self, key: &Key) -> bool {
        self.contains_as(key)
    }
    pub fn contains_as<Q>(&self, key: &Q) -> bool
    where
        Key: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.probe(key).1.is_some()
    }

    /// Original: `index_of_try(key)` (`-1` becomes `None`) / `index_of_try_as`.
    pub fn index_of_try(&self, key: &Key) -> Option<usize> {
        self.index_of_try_as(key)
    }
    pub fn index_of_try_as<Q>(&self, key: &Q) -> Option<usize>
    where
        Key: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.probe(key).1
    }

    /// Original: `index_of(key)` — asserts presence.
    pub fn index_of(&self, key: &Key) -> usize {
        self.index_of_try(key)
            .expect("index_of: key not in VectorSet")
    }

    /// Original: `index_of_or_add(key)`.
    pub fn index_of_or_add(&mut self, key: Key) -> usize {
        if let Some(index) = self.index_of_try(&key) {
            index
        } else {
            let index = self.size();
            self.add_new(key);
            index
        }
    }

    /// Original: `lookup_key_ptr(key)` / `lookup_key(key)` / `lookup_key_default`.
    pub fn lookup_key_ptr(&self, key: &Key) -> Option<&Key> {
        self.index_of_try(key).map(|i| &self.keys[i])
    }
    pub fn lookup_key(&self, key: &Key) -> &Key {
        self.lookup_key_ptr(key)
            .expect("lookup_key: key not in VectorSet")
    }
    pub fn lookup_key_default(&self, key: &Key, default_value: Key) -> Key
    where
        Key: Clone,
    {
        self.lookup_key_ptr(key).cloned().unwrap_or(default_value)
    }

    fn remove_at(&mut self, slot_index: usize, key_index: usize) {
        self.slots[slot_index] = Slot::Removed;
        self.removed_slots += 1;
        let last = self.keys.len() - 1;
        self.keys.swap_remove(key_index);
        if key_index != last {
            // The last key moved into the gap; point its slot at the new index.
            let moved = &self.keys[key_index];
            let mask = self.slots.len() - 1;
            let mut i = (self.hash_of(moved) as usize) & mask;
            loop {
                if self.slots[i] == Slot::Occupied(last) {
                    self.slots[i] = Slot::Occupied(key_index);
                    break;
                }
                i = (i + 1) & mask;
            }
        }
    }

    /// Original: `remove(key)` — true if it existed. May reorder (last key fills gap).
    pub fn remove(&mut self, key: &Key) -> bool {
        let (slot_index, found) = self.probe(key);
        match found {
            Some(key_index) => {
                self.remove_at(slot_index, key_index);
                true
            }
            None => false,
        }
    }

    /// Original: `remove_contained(key)` — asserts presence.
    pub fn remove_contained(&mut self, key: &Key) {
        assert!(self.remove(key), "remove_contained: key not in VectorSet");
    }

    /// Original: `remove_if(predicate)` — returns how many were removed.
    pub fn remove_if<F: FnMut(&Key) -> bool>(&mut self, mut predicate: F) -> usize {
        let before = self.size();
        let mut i = 0;
        while i < self.keys.len() {
            if predicate(&self.keys[i]) {
                // Clone-free removal by index: find this key's slot by probing
                // with a raw pointer read is unsafe; instead probe via index scan
                // of slots (remove_if is not the hot path upstream either).
                let slot_index = self
                    .slots
                    .iter()
                    .position(|s| *s == Slot::Occupied(i))
                    .expect("slot for key");
                self.remove_at(slot_index, i);
            } else {
                i += 1;
            }
        }
        before - self.size()
    }

    /// Original: `pop()` — remove and return the last key; order of the rest kept.
    pub fn pop(&mut self) -> Key {
        let last = self.size() - 1;
        let slot_index = self
            .slots
            .iter()
            .position(|s| *s == Slot::Occupied(last))
            .expect("slot for last key");
        self.slots[slot_index] = Slot::Removed;
        self.removed_slots += 1;
        self.keys.pop().expect("pop on empty VectorSet")
    }

    /// Original: `clear()` — empty, memory freed.
    pub fn clear(&mut self) {
        self.keys = Vec::new();
        self.slots = vec![Slot::Empty];
        self.removed_slots = 0;
        self.occupied_and_removed = 0;
    }

    /// Original: `clear_and_keep_capacity()`.
    pub fn clear_and_keep_capacity(&mut self) {
        self.keys.clear();
        for slot in &mut self.slots {
            *slot = Slot::Empty;
        }
        self.removed_slots = 0;
        self.occupied_and_removed = 0;
    }

    /// Original: `count_collisions(key)` — probes needed to resolve the lookup.
    pub fn count_collisions(&self, key: &Key) -> usize {
        let mask = self.slots.len() - 1;
        let mut slot_index = (self.hash_of(key) as usize) & mask;
        let mut collisions = 0;
        loop {
            match self.slots[slot_index] {
                Slot::Empty => return collisions,
                Slot::Occupied(index) if &self.keys[index] == key => return collisions,
                _ => collisions += 1,
            }
            slot_index = (slot_index + 1) & mask;
        }
    }

    /// Original: `extract_vector()` — take the keys out as a plain vector, set emptied.
    pub fn extract_vector(&mut self) -> Vec<Key> {
        let keys = std::mem::take(&mut self.keys);
        self.clear();
        keys
    }

    /// Original: `print_stats(name)` — here returns the report instead of printing it.
    pub fn print_stats(&self, name: &str) -> String {
        format!(
            "VectorSet {name}: size={}, slots={}, removed={}, bytes={}",
            self.size(),
            self.capacity(),
            self.removed_amount(),
            self.size_in_bytes()
        )
    }
}

impl<Key: Hash + Eq, S: BuildHasher> Index<usize> for VectorSet<Key, S> {
    type Output = Key;
    fn index(&self, index: usize) -> &Key {
        &self.keys[index]
    }
}
impl<Key: Hash + Eq + PartialEq, S: BuildHasher> PartialEq for VectorSet<Key, S> {
    /// Original: `operator==` — compares the key spans (order-sensitive).
    fn eq(&self, other: &Self) -> bool {
        self.as_span() == other.as_span()
    }
}
impl<Key: Hash + Eq, S: BuildHasher> FromIterator<Key> for VectorSet<Key, S>
where
    S: Default,
{
    fn from_iter<I: IntoIterator<Item = Key>>(iter: I) -> Self {
        let mut set = Self::with_hasher(S::default());
        for key in iter {
            set.add(key);
        }
        set
    }
}
impl<'a, Key: Hash + Eq, S: BuildHasher> IntoIterator for &'a VectorSet<Key, S> {
    type Item = &'a Key;
    type IntoIter = std::slice::Iter<'a, Key>;
    fn into_iter(self) -> Self::IntoIter {
        self.keys.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_contains_index_order() {
        let mut set: VectorSet<i32> = VectorSet::from_slice(&[5, 3, 5, 9, 3]);
        assert_eq!(set.as_span(), &[5, 3, 9]);
        assert!(set.contains(&3) && !set.contains(&4));
        assert_eq!(set.index_of(&9), 2);
        assert_eq!(set.index_of_or_add(7), 3);
        assert_eq!(set.index_of_or_add(7), 3);
        assert!(!set.add(7));
        assert!(set.add(11));
    }

    #[test]
    fn remove_swaps_last_and_keeps_lookups() {
        let mut set: VectorSet<i32> = (0..100).collect();
        assert!(set.remove(&0));
        assert!(!set.remove(&0));
        assert_eq!(set.size(), 99);
        for k in 1..100 {
            assert!(set.contains(&k), "missing {k}");
            assert_eq!(set[set.index_of(&k)], k);
        }
        assert_eq!(set.remove_if(|k| k % 2 == 0), 49);
        let last = *set.as_span().last().unwrap();
        assert_eq!(set.pop(), last);
    }

    #[test]
    fn borrowed_lookup_and_overwrite() {
        let mut set: VectorSet<String> = VectorSet::new();
        set.add("alpha".to_string());
        assert!(set.contains_as("alpha"));
        assert_eq!(set.index_of_try_as("beta"), None);
        assert!(!set.add_overwrite("alpha".to_string()));
        assert_eq!(set.lookup_key_default(&"beta".to_string(), "d".into()), "d");
        set.clear_and_keep_capacity();
        assert!(set.is_empty());
        set.add_new("x".into());
        assert_eq!(set.extract_vector(), vec!["x".to_string()]);
        assert!(set.is_empty());
    }
}

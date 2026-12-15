// Rust port of `source/blender/blenlib/BLI_set.hh` (commit 7d892b4e).
// `blender::Set<Key, InlineBufferCapacity, ProbingStrategy, Hash, IsEqual,
// Slot, Allocator>`: open-addressing hash set with tombstones. This port
// implements the same slot/probing model (power-of-two table, quadratic
// probing, grow at the load factor) with `Hash + Eq` keys.
// Omitted: custom hash/equality/probing/slot/allocator template parameters,
// heterogeneous `*_as` lookups (use `Borrow` via `contains_borrowed`), and
// inline-buffer storage (table is heap allocated, minimum 1 slot upstream
// becomes 8 here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_set.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 996;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::borrow::Borrow;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Load factor numerator/denominator (upstream `LoadFactor`, default 1/2 usable
/// slots target with growth when occupied+removed exceeds it).
const LOAD_NUM: usize = 1;
const LOAD_DEN: usize = 2;

#[derive(Clone, Debug)]
enum Slot<K> {
    Empty,
    Removed,
    Occupied { key: K, hash: u64 },
}

/// `blender::Set<Key>`.
#[derive(Clone, Debug)]
pub struct Set<K> {
    slots: Vec<Slot<K>>,
    occupied: usize,
    removed: usize,
}

fn hash_of<K: Hash + ?Sized>(key: &K) -> u64 {
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    h.finish()
}

impl<K: Hash + Eq> Set<K> {
    pub fn new() -> Self {
        // Build slot-by-slot: `vec![Slot::Empty; n]` would require
        // `Slot<K>: Clone`, i.e. `K: Clone`, which `Set` does not assume.
        Self { slots: (0..8).map(|_| Slot::Empty).collect(), occupied: 0, removed: 0 }
    }
    pub fn from_slice(values: &[K]) -> Self where K: Clone {
        let mut s = Self::new();
        s.reserve(values.len());
        for v in values { s.add(v.clone()); }
        s
    }
    fn mask(&self) -> usize { self.slots.len() - 1 }
    fn usable_slots(&self) -> usize { self.slots.len() * LOAD_NUM / LOAD_DEN }
    pub fn size(&self) -> usize { self.occupied }
    pub fn is_empty(&self) -> bool { self.occupied == 0 }
    /// `Set::capacity` — usable slots before growth.
    pub fn capacity(&self) -> usize { self.usable_slots() }
    pub fn removed_amount(&self) -> usize { self.removed }
    pub fn size_per_element(&self) -> usize { std::mem::size_of::<Slot<K>>() }
    pub fn size_in_bytes(&self) -> usize { self.size_per_element() * self.slots.len() }

    /// Probe sequence (quadratic): yields slot indices for `hash`.
    fn probe(&self, hash: u64) -> impl Iterator<Item = usize> {
        let mask = self.mask();
        let start = (hash as usize) & mask;
        (0..self.slots.len()).map(move |i| (start + i * (i + 1) / 2) & mask)
    }
    fn find_slot<Q>(&self, key: &Q, hash: u64) -> Option<usize>
    where K: Borrow<Q>, Q: Hash + Eq + ?Sized {
        for i in self.probe(hash) {
            match &self.slots[i] {
                Slot::Empty => return None,
                Slot::Removed => {}
                Slot::Occupied { key: k, hash: h } => {
                    if *h == hash && k.borrow() == key { return Some(i); }
                }
            }
        }
        None
    }
    pub fn contains(&self, key: &K) -> bool { self.find_slot(key, hash_of(key)).is_some() }
    /// Heterogeneous lookup (`contains_as`).
    pub fn contains_borrowed<Q>(&self, key: &Q) -> bool
    where K: Borrow<Q>, Q: Hash + Eq + ?Sized {
        self.find_slot(key, hash_of(key)).is_some()
    }
    pub fn lookup_key(&self, key: &K) -> &K {
        self.lookup_key_ptr(key).expect("key not in set")
    }
    pub fn lookup_key_ptr(&self, key: &K) -> Option<&K> {
        self.find_slot(key, hash_of(key)).map(|i| match &self.slots[i] {
            Slot::Occupied { key, .. } => key,
            _ => unreachable!(),
        })
    }
    pub fn lookup_key_default<'a>(&'a self, key: &K, default: &'a K) -> &'a K {
        self.lookup_key_ptr(key).unwrap_or(default)
    }

    fn grow_if_needed(&mut self, extra: usize) {
        if self.occupied + self.removed + extra > self.usable_slots() {
            let need = self.occupied + extra;
            let mut total = self.slots.len();
            while total * LOAD_NUM / LOAD_DEN < need.max(1) { total *= 2; }
            if total == self.slots.len() && self.removed > 0 {
                // Rehash in place to clear tombstones.
            } else if total == self.slots.len() {
                total *= 2;
            }
            self.realloc_and_reinsert(total);
        }
    }
    fn realloc_and_reinsert(&mut self, total: usize) {
        let old = std::mem::replace(
            &mut self.slots,
            (0..total).map(|_| Slot::Empty).collect(),
        );
        self.removed = 0;
        for slot in old {
            if let Slot::Occupied { key, hash } = slot {
                for i in self.probe(hash) {
                    if matches!(self.slots[i], Slot::Empty) {
                        self.slots[i] = Slot::Occupied { key, hash };
                        break;
                    }
                }
            }
        }
    }
    /// `Set::reserve`.
    pub fn reserve(&mut self, n: usize) {
        if self.usable_slots() < self.occupied + n {
            self.grow_if_needed(n);
        }
    }
    /// `Set::rehash` — rebuild without tombstones.
    pub fn rehash(&mut self) {
        let total = self.slots.len();
        self.realloc_and_reinsert(total);
    }

    /// `Set::add`: returns true when newly inserted.
    pub fn add(&mut self, key: K) -> bool {
        let hash = hash_of(&key);
        if self.find_slot(&key, hash).is_some() { return false; }
        self.grow_if_needed(1);
        let mut first_removed = None;
        for i in self.probe(hash) {
            match &self.slots[i] {
                Slot::Empty => {
                    let at = first_removed.unwrap_or(i);
                    if first_removed.is_some() { self.removed -= 1; }
                    self.slots[at] = Slot::Occupied { key, hash };
                    self.occupied += 1;
                    return true;
                }
                Slot::Removed => { first_removed.get_or_insert(i); }
                Slot::Occupied { .. } => {}
            }
        }
        unreachable!("table full despite growth policy")
    }
    /// `Set::add_new`: key must not be present.
    pub fn add_new(&mut self, key: K) {
        assert!(self.add(key), "add_new: key already present");
    }
    /// `Set::add_overwrite`: replaces an equal existing key; true if new.
    pub fn add_overwrite(&mut self, key: K) -> bool {
        let hash = hash_of(&key);
        if let Some(i) = self.find_slot(&key, hash) {
            self.slots[i] = Slot::Occupied { key, hash };
            false
        } else {
            self.add(key)
        }
    }
    pub fn add_multiple(&mut self, keys: &[K]) where K: Clone {
        self.reserve(keys.len());
        for k in keys { self.add(k.clone()); }
    }
    pub fn add_multiple_new(&mut self, keys: &[K]) where K: Clone {
        for k in keys { self.add_new(k.clone()); }
    }
    /// `Set::lookup_key_or_add`.
    pub fn lookup_key_or_add(&mut self, key: K) -> &K where K: Clone {
        if !self.contains(&key) { self.add(key.clone_key()); }
        self.lookup_key(&key)
    }
    /// `Set::lookup_key_or_add_cb`.
    pub fn lookup_key_or_add_cb(&mut self, key: K, create: impl FnOnce() -> K) -> &K {
        if !self.contains(&key) { self.add(create()); }
        self.lookup_key(&key)
    }

    /// `Set::remove`: true when removed.
    pub fn remove(&mut self, key: &K) -> bool {
        match self.find_slot(key, hash_of(key)) {
            Some(i) => {
                self.slots[i] = Slot::Removed;
                self.occupied -= 1;
                self.removed += 1;
                true
            }
            None => false,
        }
    }
    pub fn remove_contained(&mut self, key: &K) {
        assert!(self.remove(key), "remove_contained: key not present");
    }
    /// `Set::remove_if`: returns number removed.
    pub fn remove_if(&mut self, mut predicate: impl FnMut(&K) -> bool) -> usize {
        let mut n = 0;
        for slot in &mut self.slots {
            let hit = matches!(slot, Slot::Occupied { key, .. } if predicate(key));
            if hit {
                *slot = Slot::Removed;
                n += 1;
            }
        }
        self.occupied -= n;
        self.removed += n;
        n
    }
    pub fn clear(&mut self) { *self = Self::new(); }
    pub fn clear_and_keep_capacity(&mut self) {
        for slot in &mut self.slots { *slot = Slot::Empty; }
        self.occupied = 0;
        self.removed = 0;
    }
    /// `Set::count_collisions`.
    pub fn count_collisions(&self, key: &K) -> usize {
        let hash = hash_of(key);
        let mut n = 0;
        for i in self.probe(hash) {
            match &self.slots[i] {
                Slot::Empty => break,
                Slot::Occupied { key: k, .. } if k == key => break,
                _ => n += 1,
            }
        }
        n
    }
    pub fn iter(&self) -> impl Iterator<Item = &K> {
        self.slots.iter().filter_map(|s| match s {
            Slot::Occupied { key, .. } => Some(key),
            _ => None,
        })
    }
    /// `Set::Intersects` / `Set::Disjoint`.
    pub fn intersects(a: &Self, b: &Self) -> bool {
        let (small, big) = if a.size() > b.size() { (b, a) } else { (a, b) };
        small.iter().any(|k| big.contains(k))
    }
    pub fn disjoint(a: &Self, b: &Self) -> bool { !Self::intersects(a, b) }
    pub fn print_stats(&self, name: &str) {
        eprintln!("Set {name}: size={} capacity={} removed={} bytes={}",
                  self.size(), self.capacity(), self.removed, self.size_in_bytes());
    }
}

// Helper so `lookup_key_or_add` does not require K: Clone in its signature
// upstream-style; implemented via a trait extension below.
trait CloneKey { fn clone_key(&self) -> Self where Self: Sized; }
impl<K: Clone> CloneKey for K {
    fn clone_key(&self) -> Self { self.clone() }
}

impl<K: Hash + Eq> Default for Set<K> {
    fn default() -> Self { Self::new() }
}
impl<K: Hash + Eq> FromIterator<K> for Set<K> {
    fn from_iter<I: IntoIterator<Item = K>>(iter: I) -> Self {
        let mut s = Self::new();
        for k in iter { s.add(k); }
        s
    }
}
impl<'a, K: Hash + Eq> IntoIterator for &'a Set<K> {
    type Item = &'a K;
    type IntoIter = Box<dyn Iterator<Item = &'a K> + 'a>;
    fn into_iter(self) -> Self::IntoIter { Box::new(self.iter()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_contains_remove() {
        let mut s: Set<i32> = (0..100).collect();
        assert_eq!(s.size(), 100);
        assert!(!s.add(42));
        assert!(s.contains(&42));
        assert!(s.remove(&42));
        assert!(!s.contains(&42));
        assert!(s.add(42));
        assert_eq!(s.iter().count(), 100);
    }
    #[test]
    fn overwrite_and_intersects() {
        let mut a = Set::from_slice(&[1, 2, 3]);
        assert!(!a.add_overwrite(2));
        assert!(a.add_overwrite(4));
        let b = Set::from_slice(&[9, 3]);
        assert!(Set::intersects(&a, &b));
        assert_eq!(a.remove_if(|k| *k % 2 == 0), 2);
    }
}

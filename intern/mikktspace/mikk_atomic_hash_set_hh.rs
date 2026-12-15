//! Insert-only open-addressing hash set with atomic cells.
//!
//! Own-word Rust mirror of `intern/mikktspace/mikk_atomic_hash_set.hh`
//! (SPDX: Apache-2.0; 2012-2021 Meta Platforms, 2022 Blender
//! Authors). The original is a simplified Folly `AtomicHashArray`:
//! set semantics only, no erase/find, no growth — the caller sizes
//! it in advance for the known maximum element count.
//!
//! Rust shape: keys are stored in `AtomicU64` cells through the
//! [`AtomicKey`] bit encoding (the C++ `isAtomic=false` plain-cell
//! variant maps to relaxed loads/stores on the same cells, so one
//! storage serves both; `IS_ATOMIC` selects CAS vs plain update in
//! `try_update_cell`, exactly as the two C++ overloads do).

use std::sync::atomic::{AtomicU64, Ordering};

pub const ORIGINAL_PATH: &str = "intern/mikktspace/mikk_atomic_hash_set.hh";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written";

/// Probe strategy: given current index, probes so far and capacity,
/// returns the next index. Implementations avoid modulo.
pub trait ProbeFcn {
    fn probe(idx: usize, num_probes: usize, capacity: usize) -> usize;
}

pub struct AtomicHashSetLinearProbeFcn;
impl ProbeFcn for AtomicHashSetLinearProbeFcn {
    fn probe(idx: usize, _num_probes: usize, capacity: usize) -> usize {
        let idx = idx + 1;
        if idx < capacity {
            idx
        } else {
            idx - capacity
        }
    }
}

pub struct AtomicHashSetQuadraticProbeFcn;
impl ProbeFcn for AtomicHashSetQuadraticProbeFcn {
    fn probe(idx: usize, num_probes: usize, capacity: usize) -> usize {
        let idx = idx + num_probes;
        if idx < capacity {
            idx
        } else {
            idx - capacity
        }
    }
}

/// Keys must be atomically compare-and-swappable integers (the
/// original static-asserts convertibility to i32/i64/pointer).
/// `EMPTY` is the sentinel for a vacant cell (`KeyT(-1)` default);
/// a real key equal to it cannot be stored.
pub trait AtomicKey: Copy + PartialEq {
    const EMPTY: Self;
    fn to_bits(self) -> u64;
    fn from_bits(bits: u64) -> Self;
}

macro_rules! impl_atomic_key {
    ($t:ty, $empty:expr) => {
        impl AtomicKey for $t {
            const EMPTY: Self = $empty;
            fn to_bits(self) -> u64 {
                self as u64
            }
            fn from_bits(bits: u64) -> Self {
                bits as $t
            }
        }
    };
}
impl_atomic_key!(u32, u32::MAX);
impl_atomic_key!(i32, -1);
impl_atomic_key!(u64, u64::MAX);
impl_atomic_key!(i64, -1);
impl_atomic_key!(usize, usize::MAX);

/// Construction options, mirroring the original `Config`.
/// Note, faithfully: the original constructor ignores `capacity`
/// and `growth_factor` when sizing (capacity is always
/// `max_size / max_load_factor + 1`); they are kept for parity.
#[derive(Clone, Copy, Debug)]
pub struct Config<KeyT> {
    pub empty_key: KeyT,
    pub max_load_factor: f64,
    pub growth_factor: f64,
    pub capacity: usize,
}

impl<KeyT: AtomicKey> Default for Config<KeyT> {
    fn default() -> Self {
        Self {
            empty_key: KeyT::EMPTY,
            max_load_factor: 0.8,
            growth_factor: -1.0,
            capacity: 0,
        }
    }
}

/// Default hasher: identity for integer keys, standing in for
/// `std::hash<KeyT>` (also identity for integers in libstdc++).
pub fn default_hash<KeyT: AtomicKey>(key: KeyT) -> usize {
    key.to_bits() as usize
}

pub struct AtomicHashSet<KeyT, const IS_ATOMIC: bool, KeyHash, KeyEqual, Probe = AtomicHashSetLinearProbeFcn>
where
    KeyT: AtomicKey,
    KeyHash: Fn(KeyT) -> usize,
    KeyEqual: Fn(KeyT, KeyT) -> bool,
    Probe: ProbeFcn,
{
    pub capacity: usize,
    pub empty_key: KeyT,
    pub hasher: KeyHash,
    pub equality_checker: KeyEqual,
    anchor_mask: usize,
    cells: Vec<AtomicU64>,
    _probe: std::marker::PhantomData<Probe>,
}

impl<KeyT, const IS_ATOMIC: bool, KeyHash, KeyEqual, Probe>
    AtomicHashSet<KeyT, IS_ATOMIC, KeyHash, KeyEqual, Probe>
where
    KeyT: AtomicKey,
    KeyHash: Fn(KeyT) -> usize,
    KeyEqual: Fn(KeyT, KeyT) -> bool,
    Probe: ProbeFcn,
{
    /// Sizes for `max_size` elements at the configured load factor.
    /// Non-copyable in C++; Rust move semantics give the same.
    pub fn new(max_size: usize, hasher: KeyHash, equality_checker: KeyEqual, config: Config<KeyT>) -> Self {
        let capacity = (max_size as f64 / config.max_load_factor) as usize + 1;
        // Next power of two at or above capacity, minus one: mask
        // for the low bits of the hash.
        let mut anchor_mask = 1usize;
        while anchor_mask < capacity {
            anchor_mask *= 2;
        }
        anchor_mask -= 1;
        let cells = (0..capacity)
            .map(|_| AtomicU64::new(config.empty_key.to_bits()))
            .collect();
        Self {
            capacity,
            empty_key: config.empty_key,
            hasher,
            equality_checker,
            anchor_mask,
            cells,
            _probe: std::marker::PhantomData,
        }
    }

    /// Sequential update: succeeds only if the cell still holds
    /// `existing_key`; on failure `existing_key` receives the
    /// cell's actual content. Atomic variant: acq-rel CAS.
    fn try_update_cell(&self, cell: &AtomicU64, existing_key: &mut KeyT, new_key: KeyT) -> bool {
        if IS_ATOMIC {
            match cell.compare_exchange_strong(
                existing_key.to_bits(),
                new_key.to_bits(),
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => true,
                Err(actual) => {
                    *existing_key = KeyT::from_bits(actual);
                    false
                }
            }
        } else {
            let current = KeyT::from_bits(cell.load(Ordering::Relaxed));
            if current == *existing_key {
                cell.store(new_key.to_bits(), Ordering::Relaxed);
                true
            } else {
                *existing_key = current;
                false
            }
        }
    }

    /// Inserts `key` if no equal key is present. Returns
    /// `(stored_key, inserted)`: on a duplicate, the pre-existing
    /// equal key and `false` — the mikktspace weld relies on this
    /// to canonicalize identical vertices. Probing the whole table
    /// without success means the caller undersized it: the original
    /// asserts; here a debug assert plus `(empty_key, false)`.
    pub fn emplace(&self, key: KeyT) -> (KeyT, bool) {
        let mut idx = self.key_to_anchor_idx(key);
        let mut num_probes = 0usize;
        loop {
            let cell = &self.cells[idx];
            let mut existing_key = self.empty_key;
            if self.try_update_cell(cell, &mut existing_key, key) {
                return (key, true);
            }
            if (self.equality_checker)(existing_key, key) {
                return (existing_key, false);
            }
            num_probes += 1;
            if num_probes >= self.capacity {
                debug_assert!(false, "AtomicHashSet probed every cell");
                return (self.empty_key, false);
            }
            idx = Probe::probe(idx, num_probes, self.capacity);
        }
    }

    fn key_to_anchor_idx(&self, key: KeyT) -> usize {
        let hash_val = (self.hasher)(key);
        let probe = hash_val & self.anchor_mask;
        if probe < self.capacity {
            probe
        } else {
            hash_val % self.capacity
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_set<const A: bool>(max: usize) -> AtomicHashSet<u32, A, fn(u32) -> usize, fn(u32, u32) -> bool> {
        AtomicHashSet::new(max, default_hash, |a, b| a == b, Config::default())
    }

    #[test]
    fn capacity_from_load_factor() {
        // 100 / 0.8 + 1 = 126, anchor mask = 127.
        let set = make_set::<false>(100);
        assert_eq!(set.capacity, 126);
        assert_eq!(set.empty_key, u32::MAX);
    }

    #[test]
    fn insert_and_duplicate() {
        let seq = make_set::<false>(16);
        assert_eq!(seq.emplace(7), (7, true));
        assert_eq!(seq.emplace(9), (9, true));
        assert_eq!(seq.emplace(7), (7, false));
        let atomic = make_set::<true>(16);
        assert_eq!(atomic.emplace(7), (7, true));
        assert_eq!(atomic.emplace(7), (7, false));
    }

    #[test]
    fn collisions_probe_and_equality_is_custom() {
        // Constant hash forces every key into one probe chain;
        // equality by low byte makes 0x101 a duplicate of 0x001,
        // and the stored representative is returned.
        let set: AtomicHashSet<u32, false, _, _> =
            AtomicHashSet::new(16, |_| 0, |a, b| (a & 0xff) == (b & 0xff), Config::default());
        assert_eq!(set.emplace(0x001), (0x001, true));
        assert_eq!(set.emplace(0x002), (0x002, true));
        assert_eq!(set.emplace(0x101), (0x001, false));
    }

    #[test]
    fn quadratic_probe_wraps() {
        assert_eq!(AtomicHashSetLinearProbeFcn::probe(4, 1, 5), 0);
        assert_eq!(AtomicHashSetQuadraticProbeFcn::probe(3, 1, 10), 4);
        assert_eq!(AtomicHashSetQuadraticProbeFcn::probe(8, 3, 10), 1);
    }
}

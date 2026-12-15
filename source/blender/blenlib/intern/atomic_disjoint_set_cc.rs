//! Rust port of upstream Blender file `source/blender/blenlib/intern/atomic_disjoint_set.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/atomic_disjoint_set.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 113;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Construction, `calc_reduced_ids` and `count_sets` for
//! `AtomicDisjointSet` (core operations in the header port). Upstream
//! parallelizes init/reduction with `parallel_for`/`parallel_reduce` and
//! per-thread first-occurrence maps; results here are identical.

//! Thread-safe disjoint set (union-find), after Anderson & Woll's
//! wait-free parallel union-find. Each item packs parent+rank into one
//! atomic word so it updates atomically (upstream `std::atomic<Item>`).

use std::sync::atomic::{AtomicU64, Ordering};

const RELAXED: Ordering = Ordering::Relaxed;

fn pack(parent: i32, rank: i32) -> u64 {
    ((parent as u32 as u64) << 32) | (rank as u32 as u64)
}
fn parent_of(v: u64) -> i32 {
    (v >> 32) as u32 as i32
}
fn rank_of(v: u64) -> i32 {
    v as u32 as i32
}

pub struct AtomicDisjointSet {
    items: Vec<AtomicU64>,
}

impl AtomicDisjointSet {
    /// Every element starts in its own set. (Upstream parallelizes the
    /// init above grain 4096; sequential init is equivalent.)
    pub fn new(size: i32) -> Self {
        Self {
            items: (0..size).map(|i| AtomicU64::new(pack(i, 0))).collect(),
        }
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Join the sets containing `x` and `y` (union by rank, ties broken
    /// consistently by index).
    pub fn join(&self, mut x: i32, mut y: i32) {
        loop {
            x = self.find_root(x);
            y = self.find_root(y);
            if x == y {
                return;
            }
            let mut x_rank = rank_of(self.items[x as usize].load(RELAXED));
            let mut y_rank = rank_of(self.items[y as usize].load(RELAXED));
            if x_rank > y_rank || (x_rank == y_rank && x < y) {
                std::mem::swap(&mut x_rank, &mut y_rank);
                std::mem::swap(&mut x, &mut y);
            }
            if self.items[x as usize]
                .compare_exchange(pack(x, x_rank), pack(y, x_rank), RELAXED, RELAXED)
                .is_err()
            {
                continue; // another thread updated x; retry
            }
            if x_rank == y_rank {
                // Best-effort rank bump; failure only hurts the heuristic.
                let _ = self.items[y as usize].compare_exchange_weak(
                    pack(y, y_rank),
                    pack(y, y_rank + 1),
                    RELAXED,
                    RELAXED,
                );
            }
            return;
        }
    }

    pub fn in_same_set(&self, mut x: i32, mut y: i32) -> bool {
        loop {
            x = self.find_root(x);
            y = self.find_root(y);
            if x == y {
                return true;
            }
            if parent_of(self.items[x as usize].load(RELAXED)) == x {
                return false;
            }
        }
    }

    /// Representative of `x`'s set, with path halving.
    pub fn find_root(&self, mut x: i32) -> i32 {
        loop {
            let item = self.items[x as usize].load(RELAXED);
            let parent = parent_of(item);
            if x == parent {
                return x;
            }
            let new_parent = parent_of(self.items[parent as usize].load(RELAXED));
            if parent != new_parent {
                let _ = self.items[x as usize].compare_exchange_weak(
                    item,
                    pack(new_parent, rank_of(item)),
                    RELAXED,
                    RELAXED,
                );
            }
            x = new_parent;
        }
    }

    pub fn is_root(&self, x: i32) -> bool {
        parent_of(self.items[x as usize].load(RELAXED)) == x
    }

    /// Deterministic reduced ids ordered by first occurrence
    /// (`result[0] == 0` when non-empty); returns the number of sets.
    /// Upstream parallelizes with per-thread first-occurrence maps; the
    /// result is identical computed sequentially.
    pub fn calc_reduced_ids(&self, result: &mut [i32]) -> i32 {
        assert_eq!(result.len(), self.items.len());
        use std::collections::HashMap;
        let mut first_occurrence: HashMap<i32, i32> = HashMap::new();
        for i in 0..result.len() {
            let root = self.find_root(i as i32);
            result[i] = root;
            let e = first_occurrence.entry(root).or_insert(i as i32);
            *e = (*e).min(i as i32);
        }
        let mut roots: Vec<(i32, i32)> = first_occurrence.into_iter().collect();
        roots.sort_by_key(|&(_, first)| first);
        let id_by_root: HashMap<i32, i32> =
            roots.iter().enumerate().map(|(i, &(root, _))| (root, i as i32)).collect();
        for r in result.iter_mut() {
            *r = id_by_root[r];
        }
        id_by_root.len() as i32
    }

    pub fn count_sets(&self) -> i32 {
        (0..self.items.len() as i32).filter(|&i| self.is_root(i)).count() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn union_find() {
        let ds = AtomicDisjointSet::new(6);
        ds.join(0, 1);
        ds.join(1, 2);
        ds.join(4, 5);
        assert!(ds.in_same_set(0, 2));
        assert!(!ds.in_same_set(0, 3));
        assert_eq!(ds.count_sets(), 3);
        let mut ids = [0; 6];
        assert_eq!(ds.calc_reduced_ids(&mut ids), 3);
        assert_eq!(ids, [0, 0, 0, 1, 2, 2]);
    }
    #[test]
    fn concurrent_joins() {
        let ds = AtomicDisjointSet::new(100);
        std::thread::scope(|s| {
            for t in 0..4 {
                let ds = &ds;
                s.spawn(move || {
                    for i in (t..99).step_by(4) {
                        ds.join(i, i + 1);
                    }
                });
            }
        });
        assert_eq!(ds.count_sets(), 1);
    }
}

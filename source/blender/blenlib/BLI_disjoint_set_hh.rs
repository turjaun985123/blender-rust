//! Rust port of upstream Blender file `source/blender/blenlib/BLI_disjoint_set.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_disjoint_set.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 110;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Index type usable in [`DisjointSet`] (upstream template parameter, default `i64`).
pub trait DisjointIndex: Copy + PartialEq {
    fn to_usize(self) -> usize;
    fn from_usize(v: usize) -> Self;
}
macro_rules! impl_idx { ($($t:ty),*) => { $(impl DisjointIndex for $t {
    fn to_usize(self) -> usize { self as usize }
    fn from_usize(v: usize) -> Self { v as $t }
})* } }
impl_idx!(i64, i32, usize, u32, u64);

/// Disjoint-set (union-find) with path compression and union by rank.
/// Initially every element is in its own set.
#[derive(Clone, Debug)]
pub struct DisjointSet<T: DisjointIndex = i64> {
    parents: Vec<T>,
    ranks: Vec<T>,
}
impl<T: DisjointIndex> DisjointSet<T> {
    pub fn new(size: i64) -> Self {
        assert!(size >= 0);
        Self { parents: (0..size as usize).map(T::from_usize).collect(),
               ranks: vec![T::from_usize(0); size as usize] }
    }
    pub fn len(&self) -> usize { self.parents.len() }
    pub fn is_empty(&self) -> bool { self.parents.is_empty() }
    /// Join the sets containing `x` and `y`; returns the shared root.
    pub fn join(&mut self, x: T, y: T) -> T {
        let (mut r1, mut r2) = (self.find_root(x), self.find_root(y));
        if r1 == r2 { return r1; }
        if self.ranks[r1.to_usize()].to_usize() < self.ranks[r2.to_usize()].to_usize() {
            std::mem::swap(&mut r1, &mut r2);
        }
        self.parents[r2.to_usize()] = r1;
        if self.ranks[r1.to_usize()] == self.ranks[r2.to_usize()] {
            let v = self.ranks[r1.to_usize()].to_usize() + 1;
            self.ranks[r1.to_usize()] = T::from_usize(v);
        }
        r1
    }
    pub fn in_same_set(&mut self, x: T, y: T) -> bool { self.find_root(x) == self.find_root(y) }
    /// Representative of `x`'s set, compressing the path.
    pub fn find_root(&mut self, x: T) -> T {
        let root = self.find_root_ref(x);
        let mut cur = x;
        while self.parents[cur.to_usize()] != root {
            let parent = self.parents[cur.to_usize()];
            self.parents[cur.to_usize()] = root;
            cur = parent;
        }
        root
    }
    /// Thread-safe (non-compressing) root lookup; upstream `const` overload.
    pub fn find_root_ref(&self, x: T) -> T {
        let mut root = x;
        while self.parents[root.to_usize()] != root { root = self.parents[root.to_usize()]; }
        root
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn unions() {
        let mut d = DisjointSet::<i64>::new(5);
        assert!(!d.in_same_set(0, 1));
        d.join(0, 1); d.join(1, 2);
        assert!(d.in_same_set(0, 2));
        assert_eq!(d.find_root(2), d.find_root_ref(0));
        assert_eq!(DisjointSet::<usize>::new(0).len(), 0);
    }
}

//! Rust port of upstream Blender file `intern/cycles/util/concurrent_vector.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/concurrent_vector.h";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: TBB concurrent_vector replaced by RwLock<Vec> (growth invalidates no references here, indices instead)";

//! Upstream re-exports tbb::concurrent_vector. Local stand-in: appends and
//! indexed reads under a lock; callers keep indices, not references.
use std::sync::RwLock;
#[derive(Debug, Default)]
pub struct ConcurrentVector<T> { inner: RwLock<Vec<T>> }
impl<T: Clone> ConcurrentVector<T> {
    pub fn new() -> Self { Self { inner: RwLock::new(Vec::new()) } }
    pub fn push_back(&self, v: T) -> usize {
        let mut g = self.inner.write().unwrap(); g.push(v); g.len() - 1
    }
    pub fn get(&self, i: usize) -> Option<T> { self.inner.read().unwrap().get(i).cloned() }
    pub fn len(&self) -> usize { self.inner.read().unwrap().len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn clear(&self) { self.inner.write().unwrap().clear(); }
    pub fn snapshot(&self) -> Vec<T> { self.inner.read().unwrap().clone() }
    pub fn grow_by(&self, n: usize, fill: T) -> usize {
        let mut g = self.inner.write().unwrap();
        let start = g.len();
        g.resize(start + n, fill);
        start
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn basic() {
        let v = ConcurrentVector::new();
        assert_eq!(v.push_back(10), 0);
        assert_eq!(v.grow_by(2, 7), 1);
        assert_eq!(v.snapshot(), [10, 7, 7]);
    }
}

//! Rust port of upstream Blender file `intern/cycles/util/concurrent_set.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/concurrent_set.h";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: TBB concurrent_set replaced by RwLock<HashSet> (no lock-free bucket semantics)";

//! Upstream re-exports tbb::concurrent_set. Local stand-in with the same
//! insert/contains/erase surface, guarded by a reader-writer lock.
use std::collections::HashSet;
use std::hash::Hash;
use std::sync::RwLock;
#[derive(Debug, Default)]
pub struct ConcurrentSet<T> { inner: RwLock<HashSet<T>> }
impl<T: Eq + Hash + Clone> ConcurrentSet<T> {
    pub fn new() -> Self { Self { inner: RwLock::new(HashSet::new()) } }
    /// Returns true when the value was newly inserted.
    pub fn insert(&self, v: T) -> bool { self.inner.write().unwrap().insert(v) }
    pub fn contains(&self, v: &T) -> bool { self.inner.read().unwrap().contains(v) }
    pub fn erase(&self, v: &T) -> bool { self.inner.write().unwrap().remove(v) }
    pub fn len(&self) -> usize { self.inner.read().unwrap().len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn clear(&self) { self.inner.write().unwrap().clear(); }
    pub fn snapshot(&self) -> Vec<T> { self.inner.read().unwrap().iter().cloned().collect() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn basic() {
        let s = ConcurrentSet::new();
        assert!(s.insert(1)); assert!(!s.insert(1));
        assert!(s.contains(&1)); assert!(s.erase(&1)); assert!(s.is_empty());
    }
}

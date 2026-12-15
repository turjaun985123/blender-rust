//! Rust port of upstream Blender file `source/blender/blenlib/BLI_heap_simple.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_heap_simple.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Simple min-heap: insert and pop-from-top only.
use std::cmp::Ordering;
use std::collections::BinaryHeap;

struct Entry<T> { value: f32, seq: u64, payload: T }
impl<T> PartialEq for Entry<T> { fn eq(&self, o: &Self) -> bool { self.cmp(o) == Ordering::Equal } }
impl<T> Eq for Entry<T> {}
impl<T> PartialOrd for Entry<T> { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
impl<T> Ord for Entry<T> {
    // Reverse for min-heap behaviour; seq keeps duplicates stable.
    fn cmp(&self, o: &Self) -> Ordering {
        o.value.partial_cmp(&self.value).unwrap_or(Ordering::Equal)
            .then(o.seq.cmp(&self.seq))
    }
}
pub struct HeapSimple<T> { heap: BinaryHeap<Entry<T>>, next_seq: u64 }
impl<T> Default for HeapSimple<T> { fn default() -> Self { Self::new() } }
impl<T> HeapSimple<T> {
    pub fn new() -> Self { Self::new_ex(0) }
    pub fn new_ex(reserve_num: usize) -> Self {
        Self { heap: BinaryHeap::with_capacity(reserve_num), next_seq: 0 }
    }
    pub fn insert(&mut self, value: f32, payload: T) {
        self.heap.push(Entry { value, seq: self.next_seq, payload });
        self.next_seq += 1;
    }
    pub fn is_empty(&self) -> bool { self.heap.is_empty() }
    pub fn len(&self) -> usize { self.heap.len() }
    pub fn top_value(&self) -> Option<f32> { self.heap.peek().map(|e| e.value) }
    pub fn pop_min(&mut self) -> Option<T> { self.heap.pop().map(|e| e.payload) }
    pub fn clear(&mut self, mut ptr_free: impl FnMut(T)) {
        for entry in self.heap.drain() { ptr_free(entry.payload); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pops_in_order() {
        let mut h = HeapSimple::new_ex(4);
        h.insert(2.0, "b"); h.insert(1.0, "a"); h.insert(2.0, "c");
        assert_eq!(h.top_value(), Some(1.0));
        assert_eq!(h.pop_min(), Some("a"));
        assert_eq!(h.pop_min(), Some("b"));
        assert_eq!(h.len(), 1);
    }
}

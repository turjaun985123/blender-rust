//! Rust port of upstream Blender file `source/blender/blenlib/BLI_heap.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_heap.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 79;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Min-heap / priority queue with stable node handles supporting removal
//! and value updates (upstream `Heap`/`HeapNode`, pointer payload typed).

/// Stable handle to a heap node (recycled slots bump the generation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HeapNode { slot: usize, generation: u64 }
struct Slot<T> { value: f32, payload: Option<T>, generation: u64, heap_index: Option<usize> }

pub struct Heap<T> {
    slots: Vec<Slot<T>>,
    free_slots: Vec<usize>,
    order: Vec<usize>, // slot ids in heap order
}
impl<T> Default for Heap<T> { fn default() -> Self { Self::new() } }
impl<T> Heap<T> {
    pub fn new() -> Self { Self::new_ex(0) }
    pub fn new_ex(reserve_num: usize) -> Self {
        Self { slots: Vec::with_capacity(reserve_num), free_slots: Vec::new(),
               order: Vec::with_capacity(reserve_num) }
    }
    fn valid(&self, node: HeapNode) -> bool {
        self.slots.get(node.slot).is_some_and(|s| {
            s.generation == node.generation && s.heap_index.is_some()
        })
    }
    fn value_at(&self, heap_index: usize) -> f32 { self.slots[self.order[heap_index]].value }
    fn swap_at(&mut self, a: usize, b: usize) {
        self.order.swap(a, b);
        self.slots[self.order[a]].heap_index = Some(a);
        self.slots[self.order[b]].heap_index = Some(b);
    }
    fn sift_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.value_at(i) < self.value_at(parent) { self.swap_at(i, parent); i = parent; }
            else { break; }
        }
    }
    fn sift_down(&mut self, mut i: usize) {
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut smallest = i;
            if l < self.order.len() && self.value_at(l) < self.value_at(smallest) { smallest = l; }
            if r < self.order.len() && self.value_at(r) < self.value_at(smallest) { smallest = r; }
            if smallest == i { break; }
            self.swap_at(i, smallest); i = smallest;
        }
    }
    pub fn insert(&mut self, value: f32, payload: T) -> HeapNode {
        let slot_id = match self.free_slots.pop() {
            Some(id) => {
                let s = &mut self.slots[id];
                s.value = value; s.payload = Some(payload);
                id
            }
            None => {
                self.slots.push(Slot { value, payload: Some(payload),
                                       generation: 0, heap_index: None });
                self.slots.len() - 1
            }
        };
        let heap_index = self.order.len();
        self.order.push(slot_id);
        self.slots[slot_id].heap_index = Some(heap_index);
        self.sift_up(heap_index);
        HeapNode { slot: slot_id, generation: self.slots[slot_id].generation }
    }
    /// Insert, or update the existing node in place when still valid.
    pub fn insert_or_update(&mut self, node: &mut Option<HeapNode>, value: f32, payload: T) {
        match *node {
            Some(n) if self.valid(n) => self.node_value_update_ptr(n, value, payload),
            _ => *node = Some(self.insert(value, payload)),
        }
    }
    fn detach(&mut self, heap_index: usize) -> usize {
        let slot_id = self.order[heap_index];
        let last = self.order.pop().expect("non-empty");
        if heap_index < self.order.len() {
            self.order[heap_index] = last;
            self.slots[last].heap_index = Some(heap_index);
            self.sift_up(heap_index);
            let i = self.slots[last].heap_index.expect("set");
            self.sift_down(i);
        }
        self.slots[slot_id].heap_index = None;
        self.slots[slot_id].generation += 1;
        self.free_slots.push(slot_id);
        slot_id
    }
    pub fn remove(&mut self, node: HeapNode) -> Option<T> {
        if !self.valid(node) { return None; }
        let i = self.slots[node.slot].heap_index.expect("valid");
        let slot = self.detach(i);
        self.slots[slot].payload.take()
    }
    pub fn is_empty(&self) -> bool { self.order.is_empty() }
    pub fn len(&self) -> usize { self.order.len() }
    pub fn top(&self) -> Option<HeapNode> {
        self.order.first().map(|&s| HeapNode { slot: s, generation: self.slots[s].generation })
    }
    pub fn top_value(&self) -> Option<f32> { self.order.first().map(|&s| self.slots[s].value) }
    /// Pop the lowest-value node and return its payload.
    pub fn pop_min(&mut self) -> Option<T> {
        if self.order.is_empty() { return None; }
        let slot = self.detach(0);
        self.slots[slot].payload.take()
    }
    pub fn node_value_update(&mut self, node: HeapNode, value: f32) {
        if !self.valid(node) { return; }
        self.slots[node.slot].value = value;
        let i = self.slots[node.slot].heap_index.expect("valid");
        self.sift_up(i);
        let i = self.slots[node.slot].heap_index.expect("valid");
        self.sift_down(i);
    }
    pub fn node_value_update_ptr(&mut self, node: HeapNode, value: f32, payload: T) {
        if self.valid(node) { self.slots[node.slot].payload = Some(payload); }
        self.node_value_update(node, value);
    }
    pub fn node_value(&self, node: HeapNode) -> Option<f32> {
        self.valid(node).then(|| self.slots[node.slot].value)
    }
    pub fn node_payload(&self, node: HeapNode) -> Option<&T> {
        if self.valid(node) { self.slots[node.slot].payload.as_ref() } else { None }
    }
    /// Drop all nodes, optionally running `ptr_free` on each payload.
    pub fn clear(&mut self, mut ptr_free: impl FnMut(T)) {
        for &s in &self.order {
            if let Some(p) = self.slots[s].payload.take() { ptr_free(p); }
            self.slots[s].heap_index = None;
            self.slots[s].generation += 1;
            self.free_slots.push(s);
        }
        self.order.clear();
    }
    /// Internal consistency check (upstream gtest helper).
    pub fn is_valid(&self) -> bool {
        self.order.iter().enumerate().all(|(i, &s)| {
            self.slots[s].heap_index == Some(i)
                && (i == 0 || self.value_at((i - 1) / 2) <= self.value_at(i))
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn heap_ops() {
        let mut h = Heap::new();
        let a = h.insert(3.0, "a");
        h.insert(1.0, "b");
        let c = h.insert(2.0, "c");
        assert!(h.is_valid());
        assert_eq!(h.top_value(), Some(1.0));
        h.node_value_update(a, 0.5);
        assert_eq!(h.pop_min(), Some("a"));
        assert_eq!(h.remove(c), Some("c"));
        assert_eq!(h.pop_min(), Some("b"));
        assert!(h.is_empty());
    }
}

//! Rust mirror of `extern/curve_fit_nd/intern/generic_heap.c`.
//! Upstream: Curve-Fit-nD, BSD-3-Clause, Copyright (c) 2016 Blender
//! Foundation. Binary min-heap keyed by `f64`; equal values order by
//! insertion index (deterministic tie-break, as in C `HEAP_COMPARE`).
//! Payload `void*` becomes generic `T`, `HeapNode*` a stable id, and
//! the `HeapMemPool` node pool becomes an id-indexed slab with a free
//! list. Buffer doubles when full, as in `HEAP_insert`.
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/generic_heap.c";
pub const ORIGINAL_LINES: u32 = 311;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HeapNodeId(pub u64);
pub type HeapFreeFn<T> = fn(T);

struct HeapNode<T> { ptr: Option<T>, value: f64, index: usize, seq: u64 }
/// Heap struct: `size`/`bufsize`/`tree` + node pool (slab + free list).
pub struct Heap<T> {
    tree: Vec<usize>,            // slab indices in heap order
    bufsize: usize,
    nodes: Vec<Option<HeapNode<T>>>,
    free_slots: Vec<usize>,
    next_seq: u64,
}
impl<T> Heap<T> {
    /// `HEAP_new(tot_reserve)` — at least one slot so doubling works.
    pub fn heap_new(tot_reserve: u32) -> Self {
        let bufsize = if tot_reserve == 0 { 1 } else { tot_reserve as usize };
        Self { tree: Vec::with_capacity(bufsize), bufsize,
               nodes: Vec::new(), free_slots: Vec::new(), next_seq: 0 }
    }
    pub fn heap_is_empty(&self) -> bool { self.tree.is_empty() }
    pub fn heap_size(&self) -> u32 { self.tree.len() as u32 }
    pub fn bufsize(&self) -> usize { self.bufsize }

    fn compare(&self, a: usize, b: usize) -> bool {
        let (na, nb) = (self.nodes[a].as_ref().unwrap(), self.nodes[b].as_ref().unwrap());
        na.value < nb.value || (na.value == nb.value && na.seq < nb.seq)
    }
    fn heap_swap(&mut self, i: usize, j: usize) {
        self.tree.swap(i, j);
        let (a, b) = (self.tree[i], self.tree[j]);
        self.nodes[a].as_mut().unwrap().index = i;
        self.nodes[b].as_mut().unwrap().index = j;
    }
    fn heap_down(&mut self, mut i: usize) {
        let size = self.tree.len();
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut smallest = if l < size && self.compare(self.tree[l], self.tree[i]) { l } else { i };
            if r < size && self.compare(self.tree[r], self.tree[smallest]) { smallest = r; }
            if smallest == i { break; }
            self.heap_swap(i, smallest);
            i = smallest;
        }
    }
    fn heap_up(&mut self, mut i: usize) {
        while i > 0 {
            let p = (i - 1) >> 1;
            if self.compare(self.tree[p], self.tree[i]) { break; }
            self.heap_swap(p, i);
            i = p;
        }
    }
    fn alloc_node(&mut self, value: f64, ptr: T) -> usize {
        let node = HeapNode { ptr: Some(ptr), value, index: self.tree.len(), seq: self.next_seq };
        self.next_seq += 1;
        if let Some(slot) = self.free_slots.pop() {
            self.nodes[slot] = Some(node); slot
        } else { self.nodes.push(Some(node)); self.nodes.len() - 1 }
    }
    /// `HEAP_insert`.
    pub fn heap_insert(&mut self, value: f64, ptr: T) -> HeapNodeId {
        if self.tree.len() >= self.bufsize { self.bufsize *= 2; }
        let slot = self.alloc_node(value, ptr);
        self.tree.push(slot);
        let idx = self.tree.len() - 1;
        self.heap_up(idx);
        HeapNodeId(slot as u64)
    }
    /// `HEAP_insert_or_update`.
    pub fn heap_insert_or_update(&mut self, node: &mut Option<HeapNodeId>, value: f64, ptr: T) {
        match *node {
            None => *node = Some(self.heap_insert(value, ptr)),
            Some(id) => self.heap_node_value_update_ptr(id, value, ptr),
        }
    }
    pub fn heap_top(&self) -> Option<HeapNodeId> {
        self.tree.first().map(|&s| HeapNodeId(s as u64)) }
    pub fn heap_top_value(&self) -> Option<f64> {
        self.tree.first().map(|&s| self.nodes[s].as_ref().unwrap().value) }
    /// `HEAP_popmin`: returns payload of the minimum node.
    pub fn heap_popmin(&mut self) -> Option<T> {
        if self.tree.is_empty() { return None; }
        let top = self.tree[0];
        let ptr = self.nodes[top].as_mut().unwrap().ptr.take();
        let last = self.tree.pop().unwrap();
        if !self.tree.is_empty() {
            self.tree[0] = last;
            self.nodes[last].as_mut().unwrap().index = 0;
            self.heap_down(0);
        }
        self.nodes[top] = None;
        self.free_slots.push(top);
        ptr
    }
    /// `HEAP_remove`: bubble node to root, then pop it.
    pub fn heap_remove(&mut self, node: HeapNodeId) -> Option<T> {
        let slot = node.0 as usize;
        let mut i = self.nodes.get(slot)?.as_ref()?.index;
        while i > 0 { let p = (i - 1) >> 1; self.heap_swap(p, i); i = p; }
        self.heap_popmin()
    }
    pub fn heap_node_value(&self, node: HeapNodeId) -> Option<f64> {
        self.nodes.get(node.0 as usize)?.as_ref().map(|n| n.value) }
    pub fn heap_node_ptr(&self, node: HeapNodeId) -> Option<&T> {
        self.nodes.get(node.0 as usize)?.as_ref()?.ptr.as_ref() }
    /// `HEAP_node_value_update`: re-sift both ways (order irrelevant).
    pub fn heap_node_value_update(&mut self, node: HeapNodeId, value: f64) {
        let slot = node.0 as usize;
        let Some(n) = self.nodes.get_mut(slot).and_then(|n| n.as_mut()) else { return };
        if n.value == value { return; }
        n.value = value;
        let idx = n.index;
        self.heap_up(idx);
        let idx = self.nodes[slot].as_ref().unwrap().index;
        self.heap_down(idx);
    }
    pub fn heap_node_value_update_ptr(&mut self, node: HeapNodeId, value: f64, ptr: T) {
        let slot = node.0 as usize;
        if let Some(n) = self.nodes.get_mut(slot).and_then(|n| n.as_mut()) { n.ptr = Some(ptr); }
        self.heap_node_value_update(node, value);
    }
    /// `HEAP_clear`: optional payload destructor, keeps capacity/pool.
    pub fn heap_clear(&mut self, ptr_free: Option<HeapFreeFn<T>>) {
        for &slot in &self.tree {
            if let Some(mut n) = self.nodes[slot].take() {
                if let (Some(f), Some(p)) = (ptr_free, n.ptr.take()) { f(p); }
            }
            self.free_slots.push(slot);
        }
        self.tree.clear();
    }
    /// `HEAP_free`: clear + release all storage.
    pub fn heap_free(&mut self, ptr_free: Option<HeapFreeFn<T>>) {
        self.heap_clear(ptr_free);
        self.nodes.clear(); self.free_slots.clear(); self.bufsize = 1;
    }
}
impl<T> Default for Heap<T> { fn default() -> Self { Self::heap_new(0) } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn popmin_order_and_ties() {
        let mut h = Heap::heap_new(2);
        h.heap_insert(2.0, "b"); h.heap_insert(1.0, "a1"); h.heap_insert(1.0, "a2");
        assert_eq!(h.heap_size(), 3); assert_eq!(h.heap_top_value(), Some(1.0));
        assert_eq!(h.heap_popmin(), Some("a1"));
        assert_eq!(h.heap_popmin(), Some("a2"));
        assert_eq!(h.heap_popmin(), Some("b"));
        assert!(h.heap_is_empty()); }
    #[test] fn update_remove_insert_or_update() {
        let mut h = Heap::heap_new(0);
        let mut node = None;
        h.heap_insert_or_update(&mut node, 5.0, 50);
        h.heap_insert(3.0, 30);
        h.heap_insert_or_update(&mut node, 1.0, 10);
        assert_eq!(h.heap_node_value(node.unwrap()), Some(1.0));
        assert_eq!(h.heap_popmin(), Some(10));
        let x = h.heap_insert(9.0, 90);
        assert_eq!(h.heap_remove(x), Some(90));
        h.heap_clear(None); assert!(h.heap_is_empty()); } }

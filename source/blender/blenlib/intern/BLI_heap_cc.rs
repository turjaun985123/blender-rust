// Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_heap.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_heap.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 383;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Min-heap / priority queue (`BLI_heap_*`). Nodes are stable handles:
// each knows its index in the heap tree, so values can be updated or
// removed in O(log n). Payloads are generic here instead of `void *`.

/// Nodes per chunk when no reserve is given (~64 KiB of nodes).
/// Node is (f32 value, u32 index, pointer) = 16 bytes upstream.
pub const HEAP_CHUNK_DEFAULT_NUM: u32 = ((1 << 16) - 16 - 8) / 16;

struct HeapNode<T> {
    value: f32,
    index: u32,
    ptr: Option<T>,
}

/// Stable handle to a heap node (`HeapNode *` upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HeapNodeId(pub usize);

pub struct Heap<T> {
    size: u32,
    /// Heap-ordered node ids; only the first `size` are used, capacity
    /// doubles on growth like upstream's tree vector.
    tree: Vec<HeapNodeId>,
    /// Node pool (chunked upstream); freed slots are reused via `free`.
    nodes: Vec<Option<HeapNode<T>>>,
    free: Vec<usize>,
    chunk_capacity: usize,
}

impl<T> Heap<T> {
    pub fn new() -> Self { Self::new_ex(1) }
    pub fn new_ex(reserve_num: u32) -> Self {
        Self {
            size: 0,
            tree: vec![HeapNodeId(usize::MAX); reserve_num.max(1) as usize],
            nodes: Vec::new(),
            free: Vec::new(),
            chunk_capacity: if reserve_num > 1 { reserve_num as usize }
                            else { HEAP_CHUNK_DEFAULT_NUM as usize },
        }
    }
    fn node(&self, id: HeapNodeId) -> &HeapNode<T> {
        self.nodes[id.0].as_ref().expect("live node")
    }
    fn node_mut(&mut self, id: HeapNodeId) -> &mut HeapNode<T> {
        self.nodes[id.0].as_mut().expect("live node")
    }
    fn alloc_node(&mut self, value: f32, ptr: T, index: u32) -> HeapNodeId {
        let node = HeapNode { value, index, ptr: Some(ptr) };
        if let Some(slot) = self.free.pop() {
            self.nodes[slot] = Some(node);
            HeapNodeId(slot)
        } else {
            // Grow the pool in chunk-sized steps.
            if self.nodes.len() % self.chunk_capacity == 0 {
                self.nodes.reserve(self.chunk_capacity);
            }
            self.nodes.push(Some(node));
            HeapNodeId(self.nodes.len() - 1)
        }
    }
    fn free_node(&mut self, id: HeapNodeId) -> Option<T> {
        let node = self.nodes[id.0].take().expect("live node");
        self.free.push(id.0);
        node.ptr
    }
    fn swap(&mut self, i: u32, j: u32) {
        let (pi, pj) = (self.tree[i as usize], self.tree[j as usize]);
        self.node_mut(pi).index = j;
        self.tree[j as usize] = pi;
        self.node_mut(pj).index = i;
        self.tree[i as usize] = pj;
    }
    fn down(&mut self, mut i: u32) {
        loop {
            let left = i * 2 + 1;
            let right = i * 2 + 2;
            let mut smallest = i;
            if left < self.size
                && self.node(self.tree[left as usize]).value
                    < self.node(self.tree[smallest as usize]).value {
                smallest = left;
            }
            if right < self.size
                && self.node(self.tree[right as usize]).value
                    < self.node(self.tree[smallest as usize]).value {
                smallest = right;
            }
            if smallest == i { break; }
            self.swap(i, smallest);
            i = smallest;
        }
    }
    fn up(&mut self, mut i: u32) {
        while i > 0 {
            let parent = (i - 1) >> 1;
            // Equal values bubble up: upstream breaks only when the
            // parent is strictly smaller.
            if self.node(self.tree[parent as usize]).value
                < self.node(self.tree[i as usize]).value {
                break;
            }
            self.swap(parent, i);
            i = parent;
        }
    }
    pub fn insert(&mut self, value: f32, ptr: T) -> HeapNodeId {
        if self.size as usize >= self.tree.len() {
            self.tree.resize(self.tree.len() * 2, HeapNodeId(usize::MAX));
        }
        let index = self.size;
        let node = self.alloc_node(value, ptr, index);
        self.tree[index as usize] = node;
        self.size += 1;
        self.up(index);
        node
    }
    pub fn insert_or_update(&mut self, node: &mut Option<HeapNodeId>, value: f32, ptr: T) {
        match *node {
            None => *node = Some(self.insert(value, ptr)),
            Some(id) => self.node_value_update_ptr(id, value, ptr),
        }
    }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn len(&self) -> u32 { self.size }
    pub fn top(&self) -> Option<HeapNodeId> {
        if self.size == 0 { None } else { Some(self.tree[0]) }
    }
    pub fn top_value(&self) -> f32 {
        assert!(self.size != 0);
        self.node(self.tree[0]).value
    }
    pub fn pop_min(&mut self) -> T {
        assert!(self.size != 0);
        let top = self.tree[0];
        self.size -= 1;
        if self.size > 0 {
            // Upstream frees the node before heap_swap, relying on the
            // chunk memory staying valid; here the pool slot becomes
            // `None`, so swap/down must run while the node is live.
            self.swap(0, self.size);
            self.down(0);
        }
        self.free_node(top).expect("payload")
    }
    pub fn remove(&mut self, node: HeapNodeId) {
        assert!(self.size != 0);
        let mut i = self.node(node).index;
        while i > 0 {
            let parent = (i - 1) >> 1;
            self.swap(parent, i);
            i = parent;
        }
        let _ = self.pop_min();
    }
    pub fn node_value_update(&mut self, node: HeapNodeId, value: f32) {
        let old = self.node(node).value;
        if value < old {
            self.node_mut(node).value = value;
            let index = self.node(node).index;
            self.up(index);
        } else if value > old {
            self.node_mut(node).value = value;
            let index = self.node(node).index;
            self.down(index);
        }
    }
    pub fn node_value_update_ptr(&mut self, node: HeapNodeId, value: f32, ptr: T) {
        self.node_mut(node).ptr = Some(ptr);
        self.node_value_update(node, value);
    }
    pub fn node_value(&self, node: HeapNodeId) -> f32 { self.node(node).value }
    pub fn node_ptr(&self, node: HeapNodeId) -> Option<&T> {
        self.node(node).ptr.as_ref()
    }
    /// Free all payloads via `ptr_free` (when given) and reset. The first
    /// node chunk is kept upstream; here the pool capacity is retained.
    pub fn clear(&mut self, mut ptr_free: Option<&mut dyn FnMut(T)>) {
        for i in 0..self.size {
            let id = self.tree[i as usize];
            if let Some(payload) = self.free_node(id) {
                if let Some(free) = ptr_free.as_deref_mut() {
                    free(payload);
                }
            }
        }
        self.size = 0;
    }
    pub fn is_valid(&self) -> bool { self.is_minheap(0) }
    fn is_minheap(&self, root: u32) -> bool {
        if root >= self.size { return true; }
        if self.node(self.tree[root as usize]).index != root { return false; }
        for child in [root * 2 + 1, root * 2 + 2] {
            if child < self.size {
                if self.node(self.tree[child as usize]).value
                    < self.node(self.tree[root as usize]).value
                    || !self.is_minheap(child) {
                    return false;
                }
            }
        }
        true
    }
}
impl<T> Default for Heap<T> { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heap_order_and_update() {
        let mut heap = Heap::new();
        let a = heap.insert(3.0, "a");
        heap.insert(1.0, "b");
        let c = heap.insert(2.0, "c");
        assert!(heap.is_valid());
        assert_eq!(heap.top_value(), 1.0);
        heap.node_value_update(a, 0.5);
        assert_eq!(heap.pop_min(), "a");
        heap.remove(c);
        assert_eq!(heap.pop_min(), "b");
        assert!(heap.is_empty());
    }
    #[test]
    fn insert_or_update_and_clear() {
        let mut heap = Heap::new_ex(4);
        let mut node = None;
        heap.insert_or_update(&mut node, 5.0, 50);
        heap.insert_or_update(&mut node, 1.0, 10);
        assert_eq!(heap.len(), 1);
        assert_eq!(heap.node_ptr(node.unwrap()), Some(&10));
        let mut freed = Vec::new();
        heap.clear(Some(&mut |v| freed.push(v)));
        assert_eq!(freed, vec![10]);
        assert!(heap.is_empty());
    }
}

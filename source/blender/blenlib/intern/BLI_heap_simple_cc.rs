//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_heap_simple.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_heap_simple.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 218;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Simplified min-heap (`BLI_heapsimple_*`): insertion and pop-min only,
//! nodes stored inline in the tree array. Payloads are generic here.

struct HeapSimpleNode<T> {
    value: f32,
    ptr: Option<T>,
}

pub struct HeapSimple<T> {
    size: u32,
    /// Allocated nodes; only the first `size` are used. Capacity doubles.
    tree: Vec<HeapSimpleNode<T>>,
}

impl<T> HeapSimple<T> {
    pub fn new() -> Self { Self::new_ex(1) }
    pub fn new_ex(reserve_num: u32) -> Self {
        Self {
            size: 0,
            tree: (0..reserve_num.max(1))
                .map(|_| HeapSimpleNode { value: 0.0, ptr: None })
                .collect(),
        }
    }
    fn down(&mut self, start_i: u32, init_value: f32, init_ptr: Option<T>) {
        let size = self.size;
        let active_val = init_value;
        let mut active_ptr = init_ptr;
        let mut i = start_i;
        self.tree[i as usize].value = active_val;
        loop {
            let left = i * 2 + 1;
            let right = left + 1;
            let mut smallest = i;
            if left < size && self.tree[left as usize].value < active_val {
                smallest = left;
            }
            if right < size
                && self.tree[right as usize].value < self.tree[smallest as usize].value {
                smallest = right;
            }
            if smallest == i { break; }
            self.tree[i as usize].value = self.tree[smallest as usize].value;
            self.tree[i as usize].ptr = self.tree[smallest as usize].ptr.take();
            i = smallest;
            self.tree[i as usize].value = active_val;
        }
        self.tree[i as usize].ptr = active_ptr.take();
    }
    fn up(&mut self, mut i: u32, active_val: f32, active_ptr: T) {
        while i > 0 {
            let parent = (i - 1) >> 1;
            if active_val >= self.tree[parent as usize].value {
                break;
            }
            self.tree[i as usize].value = self.tree[parent as usize].value;
            self.tree[i as usize].ptr = self.tree[parent as usize].ptr.take();
            i = parent;
        }
        self.tree[i as usize].value = active_val;
        self.tree[i as usize].ptr = Some(active_ptr);
    }
    pub fn insert(&mut self, value: f32, ptr: T) {
        if self.size as usize >= self.tree.len() {
            let new_len = self.tree.len() * 2;
            self.tree.resize_with(new_len, || HeapSimpleNode { value: 0.0, ptr: None });
        }
        let index = self.size;
        self.size += 1;
        self.up(index, value, ptr);
    }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn len(&self) -> u32 { self.size }
    pub fn top_value(&self) -> f32 {
        assert!(self.size != 0);
        self.tree[0].value
    }
    pub fn pop_min(&mut self) -> T {
        assert!(self.size != 0);
        let ptr = self.tree[0].ptr.take().expect("payload");
        self.size -= 1;
        if self.size > 0 {
            let last = self.size as usize;
            let init_value = self.tree[last].value;
            let init_ptr = self.tree[last].ptr.take();
            self.down(0, init_value, init_ptr);
        }
        ptr
    }
    pub fn clear(&mut self, mut ptr_free: Option<&mut dyn FnMut(T)>) {
        for i in 0..self.size as usize {
            if let Some(payload) = self.tree[i].ptr.take() {
                if let Some(free) = ptr_free.as_deref_mut() {
                    free(payload);
                }
            }
        }
        self.size = 0;
    }
}
impl<T> Default for HeapSimple<T> { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pops_sorted() {
        let mut heap = HeapSimple::new();
        for (value, name) in [(3.0, "c"), (1.0, "a"), (2.0, "b"), (1.5, "ab"), (0.5, "z")] {
            heap.insert(value, name);
        }
        assert_eq!(heap.len(), 5);
        assert_eq!(heap.top_value(), 0.5);
        let order: Vec<_> = (0..5).map(|_| heap.pop_min()).collect();
        assert_eq!(order, vec!["z", "a", "ab", "b", "c"]);
        assert!(heap.is_empty());
    }
}

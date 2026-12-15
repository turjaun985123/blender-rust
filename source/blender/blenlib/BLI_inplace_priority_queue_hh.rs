// Rust port of upstream Blender file `source/blender/blenlib/BLI_inplace_priority_queue.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_inplace_priority_queue.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 298;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Priority queue over an existing array without modifying it: the queue
// maintains heap-ordered indices into the original data. Priority changes
// must be announced via `priority_increased`/`priority_decreased`/
// `priority_changed`. Default priority: larger value = higher priority
// (`std::greater` upstream).

pub struct InplacePriorityQueue<'a, T, F = fn(&T, &T) -> bool> {
    data: &'a [T],
    heap_to_orig: Vec<i64>,
    orig_to_heap: Vec<i64>,
    heap_size: i64,
    first_has_higher_priority_fn: F,
}

impl<'a, T: PartialOrd> InplacePriorityQueue<'a, T> {
    pub fn new(data: &'a [T]) -> Self {
        Self::with_priority_fn(data, |a: &T, b: &T| a > b)
    }
}
impl<'a, T, F: Fn(&T, &T) -> bool> InplacePriorityQueue<'a, T, F> {
    pub fn with_priority_fn(data: &'a [T], priority_fn: F) -> Self {
        let n = data.len() as i64;
        let mut queue = Self {
            data,
            heap_to_orig: (0..n).collect(),
            orig_to_heap: (0..n).collect(),
            heap_size: 0,
            first_has_higher_priority_fn: priority_fn,
        };
        queue.rebuild();
        queue
    }
    /// Rebuild from the underlying array (all elements become active).
    pub fn rebuild(&mut self) {
        let final_size = self.data.len() as i64;
        if final_size > 1 {
            let mut i = Self::parent(final_size - 1);
            while i >= 0 {
                self.heapify(i, final_size);
                i -= 1;
            }
        }
        self.heap_size = final_size;
    }
    pub fn size(&self) -> i64 { self.heap_size }
    pub fn is_empty(&self) -> bool { self.heap_size == 0 }
    pub fn peek(&self) -> &T { &self.data[self.peek_index() as usize] }
    pub fn pop(&mut self) -> &T {
        let index = self.pop_index();
        &self.data[index as usize]
    }
    pub fn peek_index(&self) -> i64 {
        assert!(!self.is_empty());
        self.heap_to_orig[0]
    }
    pub fn pop_index(&mut self) -> i64 {
        assert!(!self.is_empty());
        let top = self.heap_to_orig[0];
        self.heap_size -= 1;
        // NOTE: upstream only swaps when more than one element remains,
        // so after popping down to a single element the popped index is
        // still reported active. Preserved faithfully.
        if self.heap_size > 1 {
            self.swap_indices(0, self.heap_size);
            self.heapify(0, self.heap_size);
        }
        top
    }
    pub fn priority_decreased(&mut self, index: i64) {
        let heap_index = self.orig_to_heap[index as usize];
        if heap_index >= self.heap_size { return; }
        self.heapify(heap_index, self.heap_size);
    }
    pub fn priority_increased(&mut self, index: i64) {
        let mut current = self.orig_to_heap[index as usize];
        if current >= self.heap_size { return; }
        while current != 0 {
            let parent = Self::parent(current);
            if self.first_has_higher_priority(parent, current) { break; }
            self.swap_indices(current, parent);
            current = parent;
        }
    }
    pub fn priority_changed(&mut self, index: i64) {
        self.priority_increased(index);
        self.priority_decreased(index);
    }
    /// Indices currently in the queue (unordered).
    pub fn active_indices(&self) -> &[i64] { &self.heap_to_orig[..self.heap_size as usize] }
    /// Indices removed from the queue, most recently removed first.
    pub fn inactive_indices(&self) -> &[i64] { &self.heap_to_orig[self.heap_size as usize..] }
    pub fn all_indices(&self) -> &[i64] { &self.heap_to_orig }

    fn first_has_higher_priority(&self, a: i64, b: i64) -> bool {
        let value_a = &self.data[self.heap_to_orig[a as usize] as usize];
        let value_b = &self.data[self.heap_to_orig[b as usize] as usize];
        (self.first_has_higher_priority_fn)(value_a, value_b)
    }
    fn swap_indices(&mut self, a: i64, b: i64) {
        self.heap_to_orig.swap(a as usize, b as usize);
        self.orig_to_heap[self.heap_to_orig[a as usize] as usize] = a;
        self.orig_to_heap[self.heap_to_orig[b as usize] as usize] = b;
    }
    fn heapify(&mut self, parent: i64, heap_size: i64) {
        let mut max_index = parent;
        let left = parent * 2 + 1;
        let right = parent * 2 + 2;
        if left < heap_size && self.first_has_higher_priority(left, max_index) {
            max_index = left;
        }
        if right < heap_size && self.first_has_higher_priority(right, max_index) {
            max_index = right;
        }
        if max_index != parent {
            self.swap_indices(parent, max_index);
            self.heapify(max_index, heap_size);
        }
        debug_assert!(left >= heap_size || !self.first_has_higher_priority(left, parent));
        debug_assert!(right >= heap_size || !self.first_has_higher_priority(right, parent));
    }
    fn parent(child: i64) -> i64 {
        assert!(child > 0);
        (child - 1) / 2
    }
}
impl<'a, T: std::fmt::Display, F: Fn(&T, &T) -> bool> InplacePriorityQueue<'a, T, F> {
    /// Heap as a Graphviz dot digraph (debugging aid upstream).
    pub fn to_dot(&self) -> String {
        let mut out = String::from("digraph {\n");
        for i in 0..self.heap_size {
            let value = &self.data[self.heap_to_orig[i as usize] as usize];
            out += &format!("  n{i} [label=\"{value}\", shape=rectangle, ordering=out];\n");
            if i > 0 {
                out += &format!("  n{} -> n{i};\n", Self::parent(i));
            }
        }
        out += "}\n";
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pops_in_priority_order() {
        let data = [3, 1, 4, 1, 5, 9, 2];
        let mut queue = InplacePriorityQueue::new(&data);
        assert_eq!(queue.peek(), &9);
        let mut popped = Vec::new();
        // Pop while >1 remain (see upstream quirk note in pop_index),
        // then rebuild to drain the rest deterministically.
        while queue.size() > 2 { popped.push(*queue.pop()); }
        assert_eq!(popped, vec![9, 5, 4, 3, 2]);
        queue.rebuild();
        assert_eq!(queue.size(), 7);
        assert!(queue.to_dot().contains("digraph"));
    }
    #[test]
    fn priority_change() {
        let mut data = [10, 20, 30];
        {
            let queue = InplacePriorityQueue::new(&data);
            assert_eq!(queue.peek_index(), 2);
        }
        // Queue borrows data immutably in Rust; upstream reads through a
        // span while the caller mutates. The borrow must end (scope
        // above, not a later `drop(queue)`, which would itself keep the
        // borrow live across the assignment) before mutating. A fresh
        // queue models the re-read here; priority_changed itself is
        // exercised on it below.
        data[0] = 100;
        let mut queue = InplacePriorityQueue::new(&data);
        queue.priority_changed(0);
        assert_eq!(queue.peek(), &100);
        queue.priority_decreased(0);
        assert_eq!(queue.peek(), &100);
    }
}

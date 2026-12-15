//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/solver_bits.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! VarIndex: bidirectional map between external solver indices (idx)
//! and dense internal slots (fdx), kept as a doubly linked list with a
//! free-list, exactly the original structure over plain i32 indices.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/solver_bits.h";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written";
#[derive(Debug, Clone, Copy)]
struct ItemT { idx: i32, prev: i32, next: i32 }
impl Default for ItemT { fn default() -> Self { Self { idx: -1, prev: -1, next: -1 } } }
#[derive(Debug, Clone, Default)]
pub struct VarIndex {
    items: Vec<ItemT>,
    cross: Vec<i32>, // idx -> fdx, -1 absent
    first_item: i32,
    last_item: i32,
    first_free_item: i32,
}
impl VarIndex {
    pub fn new() -> Self { Self { items: vec![], cross: vec![], first_item: -1, last_item: -1, first_free_item: -1 } }
    pub fn clear(&mut self) { *self = Self::new(); }
    fn trim_cross(&mut self) { while self.cross.last() == Some(&-1) { self.cross.pop(); } }
    fn link_last(&mut self, n: i32) {
        self.items[n as usize].prev = self.last_item;
        self.items[n as usize].next = -1;
        if self.last_item != -1 { self.items[self.last_item as usize].next = n; } else { self.first_item = n; }
        self.last_item = n;
    }
    fn unlink(&mut self, n: i32) {
        let (p, q) = (self.items[n as usize].prev, self.items[n as usize].next);
        if p != -1 { self.items[p as usize].next = q; } else { self.first_item = q; }
        if q != -1 { self.items[q as usize].prev = p; } else { self.last_item = p; }
    }
    /// Add external idx, return internal slot (reusing free slots).
    pub fn add_index(&mut self, idx: i32) -> i32 {
        assert!(idx >= 0);
        if self.get(idx) >= 0 { return self.get(idx); }
        let n = if self.first_free_item != -1 {
            let n = self.first_free_item;
            self.first_free_item = self.items[n as usize].next;
            n
        } else {
            let n = self.items.len() as i32;
            self.items.push(ItemT::default());
            n
        };
        self.items[n as usize].idx = idx;
        if self.cross.len() <= idx as usize { self.cross.resize(idx as usize + 1, -1); }
        self.cross[idx as usize] = n;
        self.link_last(n);
        n
    }
    /// Add idx at a requested slot n (growing with free slots as needed).
    pub fn add_index_at(&mut self, idx: i32, n: i32) -> i32 {
        assert!(idx >= 0 && n >= 0);
        while n as usize >= self.items.len() {
            let k = self.items.len() as i32;
            self.items.push(ItemT::default());
            self.items[k as usize].next = self.first_free_item;
            self.first_free_item = k;
        }
        if self.items[n as usize].idx != -1 { self.erase_index(self.items[n as usize].idx); }
        // remove n from free list if present
        let mut cur = self.first_free_item; let mut prev = -1;
        while cur != -1 {
            if cur == n {
                let nxt = self.items[cur as usize].next;
                if prev == -1 { self.first_free_item = nxt; } else { self.items[prev as usize].next = nxt; }
                break;
            }
            prev = cur; cur = self.items[cur as usize].next;
        }
        self.items[n as usize].idx = idx;
        if self.cross.len() <= idx as usize { self.cross.resize(idx as usize + 1, -1); }
        self.cross[idx as usize] = n;
        self.link_last(n);
        n
    }
    pub fn erase_index(&mut self, idx: i32) {
        let n = self.get(idx);
        if n == -1 { return; }
        self.unlink(n);
        self.items[n as usize].idx = -1;
        self.items[n as usize].prev = -1;
        self.items[n as usize].next = self.first_free_item;
        self.first_free_item = n;
        self.cross[idx as usize] = -1;
        self.trim_cross();
    }
    pub fn max_index(&self) -> i32 { self.cross.len() as i32 - 1 }
    /// Remove idx and shift higher external indices down by one.
    pub fn shift_indices(&mut self, idx: i32) {
        self.erase_index(idx);
        for i in (idx + 1)..self.cross.len() as i32 {
            let n = self.cross[i as usize];
            if n != -1 {
                self.items[n as usize].idx = i - 1;
                self.cross[(i - 1) as usize] = n;
            }
        }
        if !self.cross.is_empty() { self.cross.pop(); }
        self.trim_cross();
    }
    /// Move external idx to jdx (jdx must be free/absent).
    pub fn relocate_index(&mut self, idx: i32, jdx: i32) {
        let n = self.get(idx);
        if n == -1 { return; }
        self.cross[idx as usize] = -1;
        if self.cross.len() <= jdx as usize { self.cross.resize(jdx as usize + 1, -1); }
        self.cross[jdx as usize] = n;
        self.items[n as usize].idx = jdx;
        self.trim_cross();
    }
    /// idx -> fdx (-1 absent). Original `operator[]`.
    pub fn get(&self, idx: i32) -> i32 {
        if idx < 0 || idx as usize >= self.cross.len() { -1 } else { self.cross[idx as usize] }
    }
    /// fdx -> idx (-1 free). Original `operator()`.
    pub fn index_of(&self, fdx: i32) -> i32 {
        if fdx < 0 || fdx as usize >= self.items.len() { -1 } else { self.items[fdx as usize].idx }
    }
    pub fn first_item(&self) -> i32 { self.first_item }
    pub fn next_item(&self, fdx: i32) -> i32 {
        if fdx < 0 || fdx as usize >= self.items.len() { -1 } else { self.items[fdx as usize].next }
    }
    pub fn iter_slots(&self) -> Vec<i32> {
        let mut out = Vec::new(); let mut cur = self.first_item;
        while cur != -1 { out.push(cur); cur = self.items[cur as usize].next; }
        out
    }
    pub fn len(&self) -> usize { self.iter_slots().len() }
    pub fn is_empty(&self) -> bool { self.first_item == -1 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn var_index_ops() {
        let mut v = VarIndex::new();
        let a = v.add_index(5); let b = v.add_index(2); let c = v.add_index(9);
        assert_eq!((v.get(5), v.get(2), v.get(9)), (a, b, c));
        assert_eq!(v.index_of(b), 2);
        assert_eq!(v.max_index(), 9);
        v.erase_index(2);
        assert_eq!(v.get(2), -1);
        let d = v.add_index(7);
        assert_eq!(d, b); // free slot reused
        v.relocate_index(9, 3);
        assert_eq!(v.get(3), c);
        v.shift_indices(3); // 5->4, 7->6
        assert_eq!(v.get(4), a);
        assert_eq!(v.get(6), d);
        assert_eq!(v.len(), 2);
        assert_eq!(v.iter_slots().len(), 2);
    }
}

//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bin_heap.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Indexed binary (min-)heap over plain item ids: cross-reference map
//! tracks each item's heap position / PRE_HEAP / POST_HEAP state.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bin_heap.h";
pub const ORIGINAL_LINES: u32 = 347;
pub const STATUS: &str = "written-partial: comparator functor template replaced by Ord priorities (min-heap); external cross-reference map owned internally";
/// Item state; discriminants match the original enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum State { InHeap = 0, PreHeap = -1, PostHeap = -2 }
#[derive(Debug, Clone)]
pub struct BinHeap<P: Ord + Clone> {
    data: Vec<(usize, P)>,
    /// position in `data`, or State discriminant when absent.
    index: Vec<i32>,
}
impl<P: Ord + Clone> BinHeap<P> {
    pub fn new() -> Self { Self { data: Vec::new(), index: Vec::new() } }
    pub fn with_capacity(items: usize) -> Self {
        Self { data: Vec::new(), index: vec![State::PreHeap as i32; items] }
    }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn empty(&self) -> bool { self.data.is_empty() }
    /// Original `clear` only empties the array; cross-refs of items
    /// that were in the heap become POST_HEAP here so `state` stays
    /// truthful (callers then reset to PRE_HEAP to reuse, as documented).
    pub fn clear(&mut self) {
        for (item, _) in self.data.drain(..) { self.index[item] = State::PostHeap as i32; }
    }
    fn ensure(&mut self, item: usize) {
        if item >= self.index.len() {
            self.index.resize(item + 1, State::PreHeap as i32);
        }
    }
    pub fn state(&self, item: usize) -> State {
        match self.index.get(item) {
            Some(&i) if i >= 0 => State::InHeap,
            Some(&i) if i == State::PostHeap as i32 => State::PostHeap,
            _ => State::PreHeap,
        }
    }
    fn move_to(&mut self, pos: usize, pair: (usize, P)) {
        self.index[pair.0] = pos as i32;
        self.data[pos] = pair;
    }
    fn bubble_up(&mut self, mut pos: usize, pair: (usize, P)) {
        while pos > 0 {
            let parent = (pos - 1) / 2;
            if self.data[parent].1 <= pair.1 { break; }
            let p = self.data[parent].clone();
            self.move_to(pos, p);
            pos = parent;
        }
        self.move_to(pos, pair);
    }
    fn bubble_down(&mut self, mut pos: usize, pair: (usize, P)) {
        let n = self.data.len();
        loop {
            let left = 2 * pos + 1;
            if left >= n { break; }
            let right = left + 1;
            let child = if right < n && self.data[right].1 < self.data[left].1 { right } else { left };
            if pair.1 <= self.data[child].1 { break; }
            let c = self.data[child].clone();
            self.move_to(pos, c);
            pos = child;
        }
        self.move_to(pos, pair);
    }
    pub fn push(&mut self, item: usize, prio: P) {
        self.ensure(item);
        let n = self.data.len();
        self.data.push((item, prio.clone()));
        self.bubble_up(n, (item, prio));
    }
    pub fn top(&self) -> usize { self.data[0].0 }
    pub fn prio(&self) -> P { self.data[0].1.clone() }
    pub fn pop(&mut self) {
        let last = self.data.pop().expect("pop on empty heap");
        self.index[self.data.first().map(|p| p.0).unwrap_or(last.0)] = State::PostHeap as i32;
        if !self.data.is_empty() {
            // top item was overwritten below; mark it post-heap first
            let top_item = self.data[0].0;
            self.index[top_item] = State::PostHeap as i32;
            self.bubble_down(0, last);
        } else {
            self.index[last.0] = State::PostHeap as i32;
        }
    }
    pub fn erase(&mut self, item: usize) {
        let pos = self.index[item] as usize;
        let last = self.data.pop().expect("erase from empty heap");
        self.index[item] = State::PostHeap as i32;
        if pos < self.data.len() {
            if last.1 < self.data.get((pos.saturating_sub(1)) / 2).map(|p| p.1.clone()).unwrap_or_else(|| last.1.clone()) && pos > 0 {
                self.bubble_up(pos, last);
            } else {
                self.bubble_down(pos, last);
            }
        }
    }
    /// Priority of an item currently in the heap.
    pub fn priority(&self, item: usize) -> P {
        self.data[self.index[item] as usize].1.clone()
    }
    /// Set priority, inserting if not present (original `set`).
    pub fn set(&mut self, item: usize, prio: P) {
        self.ensure(item);
        match self.state(item) {
            State::InHeap => {
                let pos = self.index[item] as usize;
                if prio < self.data[pos].1 { self.bubble_up(pos, (item, prio)); }
                else { self.bubble_down(pos, (item, prio)); }
            }
            _ => self.push(item, prio),
        }
    }
    pub fn decrease(&mut self, item: usize, prio: P) {
        let pos = self.index[item] as usize;
        debug_assert!(prio <= self.data[pos].1);
        self.bubble_up(pos, (item, prio));
    }
    pub fn increase(&mut self, item: usize, prio: P) {
        let pos = self.index[item] as usize;
        debug_assert!(prio >= self.data[pos].1);
        self.bubble_down(pos, (item, prio));
    }
    /// Force an item's state to PRE/POST_HEAP, erasing if present.
    pub fn set_state(&mut self, item: usize, st: State) {
        self.ensure(item);
        match st {
            State::InHeap => panic!("set_state: IN_HEAP not allowed"),
            State::PreHeap | State::PostHeap => {
                if self.state(item) == State::InHeap { self.erase(item); }
                self.index[item] = st as i32;
            }
        }
    }
    /// Replace item `i` by `j` keeping its priority (original `replace`).
    pub fn replace(&mut self, i: usize, j: usize) {
        self.ensure(j);
        let pos = self.index[i] as usize;
        let prio = self.data[pos].1.clone();
        self.index[i] = State::PostHeap as i32;
        self.move_to(pos, (j, prio));
    }
    pub fn iter(&self) -> impl Iterator<Item = &(usize, P)> { self.data.iter() }
}
impl<P: Ord + Clone> Default for BinHeap<P> { fn default() -> Self { Self::new() } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heap_ops() {
        let mut h = BinHeap::new();
        for (i, p) in [(0, 5), (1, 3), (2, 8), (3, 1), (4, 4)] { h.push(i, p); }
        assert_eq!((h.size(), h.top(), h.prio()), (5, 3, 1));
        assert_eq!(h.state(3), State::InHeap);
        assert_eq!(h.state(99), State::PreHeap);
        h.decrease(2, 0);
        assert_eq!(h.top(), 2);
        h.increase(2, 9);
        assert_eq!(h.top(), 3);
        h.set(4, 0);
        assert_eq!(h.top(), 4);
        h.set(7, 2); // insert via set
        assert_eq!(h.priority(7), 2);
        h.erase(7);
        assert_eq!(h.state(7), State::PostHeap);
        let mut order = Vec::new();
        while !h.empty() { order.push(h.prio()); h.pop(); }
        assert_eq!(order, vec![0, 1, 3, 5, 8, 9]);
        assert_eq!(h.state(3), State::PostHeap);
        h.set_state(3, State::PreHeap);
        h.push(3, 7);
        h.replace(3, 10);
        assert_eq!(h.top(), 10);
        h.clear();
        assert!(h.empty() && h.state(10) == State::PostHeap);
    }
}

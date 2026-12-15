//! D-ary heap — Rust port of LEMON 1.3.1 `lemon/dheap.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/dheap.h";
pub const ORIGINAL_LINES: u32 = 352;
pub const STATUS: &str = "written-partial: ItemIntMap/comparator template parameters replaced by internal cross-reference vector and Ord priorities";

/// Heap membership state, mirroring LEMON's cross-reference convention:
/// in-heap items store their index (>= 0) in the cross-reference map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { InHeap, PreHeap, PostHeap }
impl State {
    pub fn code(self) -> i32 { match self { State::InHeap => 0, State::PreHeap => -1, State::PostHeap => -2 } }
}

/// Port of `lemon::DHeap<D, ...>`: D-ary min-heap over item ids with
/// decrease/increase-key and erase via a cross-reference array.
#[derive(Clone, Debug)]
pub struct DHeap<const D: usize, P: Clone + Ord> {
    data: Vec<(usize, P)>, cross_ref: Vec<i32>,
}
impl<const D: usize, P: Clone + Ord> DHeap<D, P> {
    pub fn new(item_count: usize) -> Self {
        assert!(D >= 2);
        Self { data: Vec::new(), cross_ref: vec![State::PreHeap.code(); item_count] }
    }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn empty(&self) -> bool { self.data.is_empty() }
    pub fn clear(&mut self) {
        for &(item, _) in &self.data { self.cross_ref[item] = State::PreHeap.code(); }
        self.data.clear();
    }
    fn parent(i: usize) -> usize { (i - 1) / D }
    fn first_child(i: usize) -> usize { D * i + 1 }
    fn place(&mut self, pair: (usize, P), i: usize) {
        self.cross_ref[pair.0] = i as i32; self.data[i] = pair;
    }
    fn bubble_up(&mut self, mut hole: usize, pair: (usize, P)) {
        while hole > 0 {
            let p = Self::parent(hole);
            if self.data[p].1 <= pair.1 { break; }
            let moved = self.data[p].clone(); self.place(moved, hole); hole = p;
        }
        self.place(pair, hole);
    }
    fn bubble_down(&mut self, mut hole: usize, pair: (usize, P)) {
        let len = self.data.len();
        loop {
            let first = Self::first_child(hole);
            if first >= len { break; }
            let mut best = first;
            for c in first + 1..usize::min(first + D, len) {
                if self.data[c].1 < self.data[best].1 { best = c; }
            }
            if self.data[best].1 >= pair.1 { break; }
            let moved = self.data[best].clone(); self.place(moved, hole); hole = best;
        }
        self.place(pair, hole);
    }
    pub fn push(&mut self, item: usize, prio: P) {
        self.data.push((item, prio.clone()));
        let hole = self.data.len() - 1;
        self.bubble_up(hole, (item, prio));
    }
    pub fn top(&self) -> Option<(usize, &P)> { self.data.first().map(|(i, p)| (*i, p)) }
    pub fn prio(&self, item: usize) -> Option<&P> {
        let i = self.cross_ref[item];
        if i >= 0 { Some(&self.data[i as usize].1) } else { None }
    }
    pub fn pop(&mut self) -> Option<(usize, P)> {
        if self.data.is_empty() { return None; }
        let top = self.data[0].clone();
        self.cross_ref[top.0] = State::PostHeap.code();
        let last = self.data.pop().unwrap();
        if !self.data.is_empty() { self.bubble_down(0, last); }
        Some(top)
    }
    pub fn erase(&mut self, item: usize) {
        let i = self.cross_ref[item];
        if i < 0 { return; }
        let i = i as usize;
        self.cross_ref[item] = State::PostHeap.code();
        let last = self.data.pop().unwrap();
        if i < self.data.len() {
            // Reinsert the displaced last element at the hole.
            if i > 0 && last.1 < self.data[Self::parent(i)].1 { self.bubble_up(i, last); }
            else { self.bubble_down(i, last); }
        }
    }
    pub fn set(&mut self, item: usize, prio: P) {
        match self.state(item) {
            State::InHeap => {
                let i = self.cross_ref[item] as usize;
                if prio < self.data[i].1 { self.bubble_up(i, (item, prio)); }
                else { self.bubble_down(i, (item, prio)); }
            }
            _ => self.push(item, prio),
        }
    }
    pub fn decrease(&mut self, item: usize, prio: P) {
        let i = self.cross_ref[item];
        if i >= 0 && prio < self.data[i as usize].1 { self.bubble_up(i as usize, (item, prio)); }
    }
    pub fn increase(&mut self, item: usize, prio: P) {
        let i = self.cross_ref[item];
        if i >= 0 && prio > self.data[i as usize].1 { self.bubble_down(i as usize, (item, prio)); }
    }
    pub fn state(&self, item: usize) -> State {
        match self.cross_ref[item] { -1 => State::PreHeap, -2 => State::PostHeap, _ => State::InHeap }
    }
    pub fn set_state(&mut self, item: usize, st: State) {
        if st != State::InHeap { self.cross_ref[item] = st.code(); }
    }
    /// Replace item `i` by item `j` keeping the priority (LEMON `replace`).
    pub fn replace(&mut self, i: usize, j: usize) {
        let idx = self.cross_ref[i];
        if idx >= 0 {
            self.cross_ref[i] = State::PostHeap.code();
            self.data[idx as usize].0 = j;
            self.cross_ref[j] = idx;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn orders_and_decreases() {
        let mut h = DHeap::<3, i64>::new(6);
        for (i, p) in [(0, 5), (1, 3), (2, 8), (3, 1), (4, 9)] { h.push(i, p); }
        h.decrease(4, 0);
        let order: Vec<usize> = std::iter::from_fn(|| h.pop().map(|x| x.0)).collect();
        assert_eq!(order, vec![4, 3, 1, 0, 2]);
        assert_eq!(h.state(4), State::PostHeap);
    }
    #[test] fn erase_and_set() {
        let mut h = DHeap::<2, i64>::new(4);
        h.push(0, 1); h.push(1, 2); h.push(2, 3); h.erase(0); h.set(2, 0);
        assert_eq!(h.top().map(|x| x.0), Some(2)); assert_eq!(h.size(), 2);
    }
}

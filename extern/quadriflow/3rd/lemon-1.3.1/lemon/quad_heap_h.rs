//! QuadHeap: 4-ary heap priority queue with decrease/increase/erase.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/quad_heap.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention. Items are
//! `usize` ids; priorities are generic, smallest on top.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/quad_heap.h";
pub const ORIGINAL_LINES: u32 = 343;
pub const STATUS: &str = "written";

use std::cmp::Ordering;
use std::collections::HashMap;

/// Lifecycle of an item, mirroring the upstream `State` enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    PreHeap,
    InHeap,
    PostHeap,
}

/// 4-ary heap stored in a flat array: children of slot `i` are
/// `4i+1 ..= 4i+4`, parent of slot `i` is `(i-1)/4`. The wider fan-out
/// makes decrease-key (bubble up) cheaper than a binary heap at the
/// cost of scanning four children on bubble down, as upstream.
#[derive(Clone, Debug)]
pub struct QuadHeap<P: Clone + Ord> {
    data: Vec<(usize, P)>,
    index: HashMap<usize, usize>,
    states: HashMap<usize, State>,
}

impl<P: Clone + Ord> Default for QuadHeap<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P: Clone + Ord> QuadHeap<P> {
    pub fn new() -> Self {
        QuadHeap {
            data: Vec::new(),
            index: HashMap::new(),
            states: HashMap::new(),
        }
    }

    pub fn clear(&mut self) {
        self.data.clear();
        self.index.clear();
        self.states.clear();
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }

    pub fn empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn state(&self, item: usize) -> State {
        self.states.get(&item).copied().unwrap_or(State::PreHeap)
    }

    fn parent(i: usize) -> usize {
        (i - 1) / 4
    }

    fn first_child(i: usize) -> usize {
        4 * i + 1
    }

    fn swap_slots(&mut self, a: usize, b: usize) {
        self.data.swap(a, b);
        self.index.insert(self.data[a].0, a);
        self.index.insert(self.data[b].0, b);
    }

    fn bubble_up(&mut self, mut i: usize) {
        while i > 0 {
            let p = Self::parent(i);
            if self.data[i].1 < self.data[p].1 {
                self.swap_slots(i, p);
                i = p;
            } else {
                break;
            }
        }
    }

    fn bubble_down(&mut self, mut i: usize) {
        loop {
            let first = Self::first_child(i);
            if first >= self.data.len() {
                break;
            }
            let last = (first + 4).min(self.data.len());
            let mut best = first;
            for c in first + 1..last {
                if self.data[c].1 < self.data[best].1 {
                    best = c;
                }
            }
            if self.data[best].1 < self.data[i].1 {
                self.swap_slots(i, best);
                i = best;
            } else {
                break;
            }
        }
    }

    pub fn push(&mut self, item: usize, prio: P) {
        debug_assert!(self.state(item) != State::InHeap);
        let i = self.data.len();
        self.data.push((item, prio));
        self.index.insert(item, i);
        self.states.insert(item, State::InHeap);
        self.bubble_up(i);
    }

    pub fn top(&self) -> Option<usize> {
        self.data.first().map(|e| e.0)
    }

    pub fn prio(&self, item: usize) -> P {
        self.data[self.index[&item]].1.clone()
    }

    pub fn pop(&mut self) -> Option<usize> {
        let item = self.top()?;
        self.erase(item);
        Some(item)
    }

    pub fn decrease(&mut self, item: usize, prio: P) {
        let i = self.index[&item];
        debug_assert!(prio <= self.data[i].1);
        self.data[i].1 = prio;
        self.bubble_up(i);
    }

    pub fn increase(&mut self, item: usize, prio: P) {
        let i = self.index[&item];
        debug_assert!(prio >= self.data[i].1);
        self.data[i].1 = prio;
        self.bubble_down(i);
    }

    /// Set the priority: push if absent, decrease/increase if present.
    pub fn set(&mut self, item: usize, prio: P) {
        match self.state(item) {
            State::InHeap => match prio.cmp(&self.prio(item)) {
                Ordering::Less => self.decrease(item, prio),
                Ordering::Greater => self.increase(item, prio),
                Ordering::Equal => {}
            },
            _ => self.push(item, prio),
        }
    }

    pub fn erase(&mut self, item: usize) {
        if self.state(item) != State::InHeap {
            return;
        }
        let i = self.index.remove(&item).unwrap();
        let last = self.data.len() - 1;
        if i != last {
            self.swap_slots(i, last);
        }
        self.data.pop();
        self.states.insert(item, State::PostHeap);
        if i < self.data.len() {
            // The moved element may need to go either way.
            if i > 0 && self.data[i].1 < self.data[Self::parent(i)].1 {
                self.bubble_up(i);
            } else {
                self.bubble_down(i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pops_sorted() {
        let mut h = QuadHeap::<i64>::new();
        let mut expect = Vec::new();
        for i in 0..100usize {
            let p = ((i * 53) % 97) as i64;
            h.push(i, p);
            expect.push(p);
        }
        expect.sort();
        let mut got = Vec::new();
        while let Some(it) = h.top() {
            got.push(h.prio(it));
            h.pop();
        }
        assert_eq!(got, expect);
    }

    #[test]
    fn decrease_increase_erase() {
        let mut h = QuadHeap::<i64>::new();
        for i in 0..30usize {
            h.push(i, i as i64);
        }
        h.decrease(29, -1);
        assert_eq!(h.top(), Some(29));
        h.increase(29, 1000);
        h.erase(0);
        assert_eq!(h.top(), Some(1));
        assert_eq!(h.size(), 29);
        h.set(50, -5);
        assert_eq!(h.top(), Some(50));
        h.clear();
        assert!(h.empty());
    }
}

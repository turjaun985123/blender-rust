//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/heap.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! The heap concept: items carry priorities, each item is in one of
//! three states (pre/in/post heap), priorities can be raised or lowered
//! in place. [`BinaryHeap`] is a concrete min-heap over plain indices.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/heap.h";
pub const ORIGINAL_LINES: u32 = 324;
pub const STATUS: &str =
    "written-partial: C++ concept-check template machinery (Constraints/checkConcept) replaced by Rust traits";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum State {
    InHeap = 0,
    PreHeap = -1,
    PostHeap = -2,
}

pub trait HeapConcept {
    type Prio: PartialOrd + Copy;
    fn size(&self) -> usize;
    fn empty(&self) -> bool {
        self.size() == 0
    }
    fn clear(&mut self);
    fn push(&mut self, item: usize, prio: Self::Prio);
    fn top(&self) -> Option<usize>;
    fn prio(&self, item: usize) -> Self::Prio;
    fn pop(&mut self) -> Option<usize>;
    fn erase(&mut self, item: usize);
    fn set(&mut self, item: usize, prio: Self::Prio);
    fn decrease(&mut self, item: usize, prio: Self::Prio);
    fn increase(&mut self, item: usize, prio: Self::Prio);
    fn state(&self, item: usize) -> State;
    fn set_state(&mut self, item: usize, state: State);
}

/// Binary min-heap with a position map (logarithmic updates).
#[derive(Clone, Debug)]
pub struct BinaryHeap<P: PartialOrd + Copy> {
    heap: Vec<usize>,
    prios: Vec<Option<P>>,
    pos: Vec<i64>,
}
impl<P: PartialOrd + Copy> BinaryHeap<P> {
    pub fn new(capacity: usize) -> Self {
        Self {
            heap: Vec::new(),
            prios: vec![None; capacity],
            pos: vec![State::PreHeap as i64; capacity],
        }
    }
    fn ensure(&mut self, item: usize) {
        if item >= self.pos.len() {
            self.pos.resize(item + 1, State::PreHeap as i64);
            self.prios.resize(item + 1, None);
        }
    }
    fn swap_at(&mut self, i: usize, j: usize) {
        self.heap.swap(i, j);
        self.pos[self.heap[i]] = i as i64;
        self.pos[self.heap[j]] = j as i64;
    }
    fn bubble_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.prios[self.heap[i]] < self.prios[self.heap[parent]] {
                self.swap_at(i, parent);
                i = parent;
            } else {
                break;
            }
        }
    }
    fn bubble_down(&mut self, mut i: usize) {
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut smallest = i;
            if l < self.heap.len()
                && self.prios[self.heap[l]] < self.prios[self.heap[smallest]]
            {
                smallest = l;
            }
            if r < self.heap.len()
                && self.prios[self.heap[r]] < self.prios[self.heap[smallest]]
            {
                smallest = r;
            }
            if smallest == i {
                break;
            }
            self.swap_at(i, smallest);
            i = smallest;
        }
    }
    fn fix(&mut self, item: usize) {
        self.bubble_up(self.pos[item] as usize);
        self.bubble_down(self.pos[item] as usize);
    }
    pub fn check_constraints(&self) -> bool {
        for (i, &item) in self.heap.iter().enumerate() {
            if self.pos[item] != i as i64 {
                return false;
            }
            for child in [2 * i + 1, 2 * i + 2] {
                if child < self.heap.len()
                    && self.prios[self.heap[child]] < self.prios[item]
                {
                    return false;
                }
            }
        }
        true
    }
}
impl<P: PartialOrd + Copy> HeapConcept for BinaryHeap<P> {
    type Prio = P;
    fn size(&self) -> usize {
        self.heap.len()
    }
    fn clear(&mut self) {
        for &item in &self.heap {
            self.pos[item] = State::PreHeap as i64;
        }
        self.heap.clear();
    }
    fn push(&mut self, item: usize, prio: P) {
        self.ensure(item);
        assert!(self.pos[item] < 0, "item already in heap");
        self.prios[item] = Some(prio);
        self.pos[item] = self.heap.len() as i64;
        self.heap.push(item);
        self.bubble_up(self.heap.len() - 1);
    }
    fn top(&self) -> Option<usize> {
        self.heap.first().copied()
    }
    fn prio(&self, item: usize) -> P {
        self.prios[item].expect("item has no priority")
    }
    fn pop(&mut self) -> Option<usize> {
        let top = self.top()?;
        self.erase(top);
        Some(top)
    }
    fn erase(&mut self, item: usize) {
        if item >= self.pos.len() || self.pos[item] < 0 {
            return;
        }
        let i = self.pos[item] as usize;
        let last = self.heap.pop().expect("non-empty");
        self.pos[item] = State::PostHeap as i64;
        if i < self.heap.len() {
            self.heap[i] = last;
            self.pos[last] = i as i64;
            self.fix(last);
        }
    }
    fn set(&mut self, item: usize, prio: P) {
        self.ensure(item);
        if self.pos[item] >= 0 {
            self.prios[item] = Some(prio);
            self.fix(item);
        } else {
            self.push(item, prio);
        }
    }
    fn decrease(&mut self, item: usize, prio: P) {
        if self.state(item) == State::InHeap {
            self.prios[item] = Some(prio);
            self.bubble_up(self.pos[item] as usize);
        } else {
            self.push(item, prio);
        }
    }
    fn increase(&mut self, item: usize, prio: P) {
        if self.state(item) == State::InHeap {
            self.prios[item] = Some(prio);
            self.bubble_down(self.pos[item] as usize);
        } else {
            self.push(item, prio);
        }
    }
    fn state(&self, item: usize) -> State {
        match self.pos.get(item) {
            Some(&p) if p >= 0 => State::InHeap,
            Some(&p) if p == State::PostHeap as i64 => State::PostHeap,
            _ => State::PreHeap,
        }
    }
    fn set_state(&mut self, item: usize, state: State) {
        assert!(state != State::InHeap, "cannot force in-heap state");
        self.ensure(item);
        if self.pos[item] >= 0 {
            self.erase(item);
        }
        self.pos[item] = state as i64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heap_orders_and_updates() {
        let mut h: BinaryHeap<i64> = BinaryHeap::new(5);
        for (item, p) in [(0, 30), (1, 10), (2, 20), (3, 40)] {
            h.push(item, p);
        }
        assert_eq!(h.top(), Some(1));
        h.decrease(3, 5);
        assert_eq!(h.pop(), Some(3));
        assert_eq!(h.state(3), State::PostHeap);
        assert_eq!(h.state(4), State::PreHeap);
        h.increase(1, 25);
        assert_eq!(h.top(), Some(2));
        h.set(4, 1);
        assert_eq!(h.pop(), Some(4));
        assert!(h.check_constraints());
        h.clear();
        assert!(h.empty());
    }
}

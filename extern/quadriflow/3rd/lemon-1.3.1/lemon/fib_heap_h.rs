//! Fibonacci heap — Rust port of LEMON 1.3.1 `lemon/fib_heap.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/fib_heap.h";
pub const ORIGINAL_LINES: u32 = 475;
pub const STATUS: &str = "written-partial: ItemIntMap/comparator template parameters replaced by internal cross-reference vector and Ord priorities; Store node layout re-expressed with indices";

/// Heap membership state (LEMON cross-reference convention).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { InHeap, PreHeap, PostHeap }

/// Internal node store (`FibHeap::Store`): forest of heap-ordered trees
/// linked by indices instead of pointers.
#[derive(Clone, Debug)]
struct Store<P> {
    item: usize, prio: P, degree: usize, marked: bool,
    parent: Option<usize>, child: Option<usize>,
    left: usize, right: usize,
}

/// Port of `lemon::FibHeap`: Fibonacci heap with lazy insert, decrease-key
/// by cut/cascading-cut, and consolidation on pop.
#[derive(Clone, Debug)]
pub struct FibHeap<P: Clone + Ord> {
    nodes: Vec<Option<Store<P>>>, // indexed by item id
    min_root: Option<usize>, num: usize,
    state: Vec<State>,
}
impl<P: Clone + Ord> FibHeap<P> {
    pub fn new(item_count: usize) -> Self {
        Self { nodes: (0..item_count).map(|_| None).collect(),
               min_root: None, num: 0, state: vec![State::PreHeap; item_count] }
    }
    pub fn size(&self) -> usize { self.num }
    pub fn empty(&self) -> bool { self.num == 0 }
    pub fn clear(&mut self) {
        for n in self.nodes.iter_mut() { *n = None; }
        for s in self.state.iter_mut() { *s = State::PreHeap; }
        self.min_root = None; self.num = 0;
    }
    fn prio_of(&self, item: usize) -> &P { &self.nodes[item].as_ref().unwrap().prio }
    /// Splice `item` into the root list next to the current minimum.
    fn add_root(&mut self, item: usize) {
        match self.min_root {
            None => {
                let n = self.nodes[item].as_mut().unwrap();
                n.left = item; n.right = item; n.parent = None;
                self.min_root = Some(item);
            }
            Some(m) => {
                let r = self.nodes[m].as_ref().unwrap().right;
                { let n = self.nodes[item].as_mut().unwrap();
                  n.left = m; n.right = r; n.parent = None; }
                self.nodes[m].as_mut().unwrap().right = item;
                self.nodes[r].as_mut().unwrap().left = item;
                if self.prio_of(item) < self.prio_of(m) { self.min_root = Some(item); }
            }
        }
    }
    fn unlink(&mut self, item: usize) {
        let (l, r) = { let n = self.nodes[item].as_ref().unwrap(); (n.left, n.right) };
        self.nodes[l].as_mut().unwrap().right = r;
        self.nodes[r].as_mut().unwrap().left = l;
    }
    pub fn push(&mut self, item: usize, prio: P) {
        self.nodes[item] = Some(Store { item, prio, degree: 0, marked: false,
            parent: None, child: None, left: item, right: item });
        self.state[item] = State::InHeap;
        self.add_root(item); self.num += 1;
    }
    pub fn top(&self) -> Option<(usize, &P)> {
        self.min_root.map(|m| (m, self.prio_of(m)))
    }
    pub fn prio(&self, item: usize) -> Option<&P> {
        self.nodes[item].as_ref().map(|n| &n.prio)
    }
    fn link(&mut self, child: usize, parent: usize) {
        self.unlink(child);
        { let c = self.nodes[child].as_mut().unwrap();
          c.parent = Some(parent); c.marked = false; }
        let existing = self.nodes[parent].as_ref().unwrap().child;
        match existing {
            None => { let c = self.nodes[child].as_mut().unwrap();
                      c.left = child; c.right = child; }
            Some(e) => {
                let r = self.nodes[e].as_ref().unwrap().right;
                { let c = self.nodes[child].as_mut().unwrap(); c.left = e; c.right = r; }
                self.nodes[e].as_mut().unwrap().right = child;
                self.nodes[r].as_mut().unwrap().left = child;
            }
        }
        let p = self.nodes[parent].as_mut().unwrap();
        p.child = Some(child); p.degree += 1;
    }
    fn consolidate(&mut self) {
        let start = match self.min_root { Some(m) => m, None => return };
        let mut roots = Vec::new(); let mut cur = start;
        loop { roots.push(cur); cur = self.nodes[cur].as_ref().unwrap().right;
               if cur == start { break; } }
        let mut by_degree: Vec<Option<usize>> = vec![None; 64];
        for root in roots {
            let mut x = root;
            loop {
                let d = self.nodes[x].as_ref().unwrap().degree;
                match by_degree[d] {
                    None => { by_degree[d] = Some(x); break; }
                    Some(y) => {
                        by_degree[d] = None;
                        let (winner, loser) = if self.prio_of(x) <= self.prio_of(y) { (x, y) } else { (y, x) };
                        self.link(loser, winner); x = winner;
                    }
                }
            }
        }
        self.min_root = None;
        for slot in by_degree.into_iter().flatten() { self.add_root(slot); }
    }
    pub fn pop(&mut self) -> Option<(usize, P)> {
        let m = self.min_root?;
        let prio = self.prio_of(m).clone();
        // Promote children to roots.
        if let Some(child) = self.nodes[m].as_ref().unwrap().child {
            let mut children = Vec::new(); let mut cur = child;
            loop { children.push(cur); cur = self.nodes[cur].as_ref().unwrap().right;
                   if cur == child { break; } }
            for c in children { self.nodes[c].as_mut().unwrap().parent = None; self.add_root(c); }
        }
        let next = self.nodes[m].as_ref().unwrap().right;
        self.unlink(m);
        self.nodes[m] = None; self.state[m] = State::PostHeap; self.num -= 1;
        if self.num == 0 { self.min_root = None; }
        else { self.min_root = Some(next); self.consolidate(); }
        Some((m, prio))
    }
    fn cut(&mut self, item: usize) {
        if let Some(parent) = self.nodes[item].as_ref().unwrap().parent {
            let (l, r) = { let n = self.nodes[item].as_ref().unwrap(); (n.left, n.right) };
            if l == item { self.nodes[parent].as_mut().unwrap().child = None; }
            else {
                self.unlink(item);
                if self.nodes[parent].as_ref().unwrap().child == Some(item) {
                    self.nodes[parent].as_mut().unwrap().child = Some(r);
                }
            }
            self.nodes[parent].as_mut().unwrap().degree -= 1;
            self.nodes[item].as_mut().unwrap().marked = false;
            self.add_root(item);
        }
    }
    fn cascade(&mut self, item: usize) {
        if let Some(parent) = self.nodes[item].as_ref().unwrap().parent {
            if self.nodes[parent].as_ref().unwrap().marked {
                self.cut(parent); self.cascade(parent);
            } else {
                self.nodes[parent].as_mut().unwrap().marked = true;
            }
        }
    }
    pub fn decrease(&mut self, item: usize, prio: P) {
        if self.nodes[item].is_none() || prio >= *self.prio_of(item) { return; }
        self.nodes[item].as_mut().unwrap().prio = prio;
        if let Some(parent) = self.nodes[item].as_ref().unwrap().parent {
            if self.prio_of(item) < self.prio_of(parent) {
                self.cut(item); self.cascade(item);
            }
        }
        if let Some(m) = self.min_root {
            if self.prio_of(item) < self.prio_of(m) { self.min_root = Some(item); }
        }
    }
    pub fn increase(&mut self, item: usize, prio: P) {
        // Via erase + push, as LEMON does for increase.
        if self.nodes[item].is_some() && prio > *self.prio_of(item) {
            self.erase(item); self.push(item, prio);
        }
    }
    pub fn set(&mut self, item: usize, prio: P) {
        match self.state[item] {
            State::InHeap => {
                if prio < *self.prio_of(item) { self.decrease(item, prio); }
                else { self.increase(item, prio); }
            }
            _ => self.push(item, prio),
        }
    }
    pub fn erase(&mut self, item: usize) {
        if self.nodes[item].is_none() { return; }
        // Cut to root, force minimum, pop.
        if self.nodes[item].as_ref().unwrap().parent.is_some() { self.cut(item); }
        self.min_root = Some(item);
        let _ = self.pop();
    }
    pub fn state(&self, item: usize) -> State { self.state[item] }
    pub fn set_state(&mut self, item: usize, st: State) {
        if st != State::InHeap { self.state[item] = st; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn order_decrease_erase() {
        let mut h = FibHeap::<i64>::new(10);
        for i in 0..10 { h.push(i, (i * 7 % 13) as i64); }
        h.decrease(9, -5);
        assert_eq!(h.top().map(|x| x.0), Some(9));
        h.erase(9);
        let mut prev = i64::MIN; let mut count = 0;
        while let Some((_, p)) = h.pop() { assert!(p >= prev); prev = p; count += 1; }
        assert_eq!(count, 9); assert!(h.empty());
    }
    #[test] fn interleaved() {
        let mut h = FibHeap::<i64>::new(6);
        h.push(0, 4); h.push(1, 2); h.push(2, 9);
        assert_eq!(h.pop().map(|x| x.0), Some(1));
        h.push(3, 1); h.decrease(2, 0);
        assert_eq!(h.pop().map(|x| x.0), Some(2));
        assert_eq!(h.pop().map(|x| x.0), Some(3));
    }
}

//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/binomial_heap.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Indexed binomial (min-)heap over plain item ids: forest of binomial
//! trees (one root per degree), merge by linking equal-degree trees.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/binomial_heap.h";
pub const ORIGINAL_LINES: u32 = 445;
pub const STATUS: &str = "written-partial: comparator functor template replaced by Ord priorities (min-heap); external cross-reference map owned internally; intrusive sibling links replaced by arena indices";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum State { InHeap = 0, PreHeap = -1, PostHeap = -2 }
#[derive(Debug, Clone)]
struct Node<P> {
    item: usize,
    prio: P,
    parent: Option<usize>,
    children: Vec<usize>, // degrees 0..children.len(), as linked
}
#[derive(Debug, Clone)]
pub struct BinomialHeap<P: Ord + Clone> {
    nodes: Vec<Option<Node<P>>>,
    roots: Vec<Option<usize>>, // roots[d] = tree of degree d
    index: Vec<i32>,           // item -> node id, or State discriminant
    len: usize,
}
impl<P: Ord + Clone> BinomialHeap<P> {
    pub fn new() -> Self {
        Self { nodes: Vec::new(), roots: Vec::new(), index: Vec::new(), len: 0 }
    }
    pub fn size(&self) -> usize { self.len }
    pub fn empty(&self) -> bool { self.len == 0 }
    pub fn clear(&mut self) {
        for slot in self.nodes.drain(..) {
            if let Some(n) = slot { self.index[n.item] = State::PostHeap as i32; }
        }
        self.roots.clear();
        self.len = 0;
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
    fn node(&self, id: usize) -> &Node<P> { self.nodes[id].as_ref().unwrap() }
    fn degree(&self, id: usize) -> usize { self.node(id).children.len() }
    /// Link two equal-degree roots; smaller priority becomes parent.
    fn link(&mut self, a: usize, b: usize) -> usize {
        let (parent, child) =
            if self.node(a).prio <= self.node(b).prio { (a, b) } else { (b, a) };
        self.nodes[child].as_mut().unwrap().parent = Some(parent);
        self.nodes[parent].as_mut().unwrap().children.push(child);
        parent
    }
    /// Insert a root tree into the forest, fusing equal degrees.
    fn insert_root(&mut self, mut tree: usize) {
        self.nodes[tree].as_mut().unwrap().parent = None;
        loop {
            let d = self.degree(tree);
            if d >= self.roots.len() { self.roots.resize(d + 1, None); }
            match self.roots[d].take() {
                None => { self.roots[d] = Some(tree); return; }
                Some(other) => { tree = self.link(tree, other); }
            }
        }
    }
    pub fn push(&mut self, item: usize, prio: P) {
        self.ensure(item);
        let id = self.nodes.len();
        self.nodes.push(Some(Node { item, prio, parent: None, children: Vec::new() }));
        self.index[item] = id as i32;
        self.len += 1;
        self.insert_root(id);
    }
    fn min_root(&self) -> Option<usize> {
        self.roots.iter().flatten().copied()
            .min_by(|&a, &b| self.node(a).prio.cmp(&self.node(b).prio))
    }
    pub fn top(&self) -> usize { self.node(self.min_root().expect("top of empty heap")).item }
    pub fn prio(&self) -> P { self.node(self.min_root().expect("prio of empty heap")).prio.clone() }
    /// Remove a root node, reinserting its children as trees.
    fn remove_root(&mut self, root: usize) {
        let d = self.degree(root);
        debug_assert_eq!(self.roots[d], Some(root));
        self.roots[d] = None;
        let node = self.nodes[root].take().unwrap();
        self.index[node.item] = State::PostHeap as i32;
        self.len -= 1;
        for child in node.children { self.insert_root(child); }
    }
    pub fn pop(&mut self) {
        let root = self.min_root().expect("pop on empty heap");
        self.remove_root(root);
    }
    fn swap_with_parent(&mut self, id: usize) {
        let parent = self.node(id).parent.unwrap();
        let (item_a, prio_a) = (self.node(id).item, self.node(id).prio.clone());
        let (item_b, prio_b) = (self.node(parent).item, self.node(parent).prio.clone());
        let na = self.nodes[id].as_mut().unwrap();
        na.item = item_b; na.prio = prio_b;
        let nb = self.nodes[parent].as_mut().unwrap();
        nb.item = item_a; nb.prio = prio_a;
        self.index[item_a] = parent as i32;
        self.index[item_b] = id as i32;
    }
    fn bubble_up(&mut self, mut id: usize) {
        while let Some(parent) = self.node(id).parent {
            if self.node(parent).prio <= self.node(id).prio { break; }
            self.swap_with_parent(id);
            id = parent;
        }
    }
    pub fn decrease(&mut self, item: usize, prio: P) {
        let id = self.index[item] as usize;
        debug_assert!(prio <= self.node(id).prio);
        self.nodes[id].as_mut().unwrap().prio = prio;
        self.bubble_up(id);
    }
    /// Increase: demote by swapping with the smallest child repeatedly.
    pub fn increase(&mut self, item: usize, prio: P) {
        let mut id = self.index[item] as usize;
        debug_assert!(prio >= self.node(id).prio);
        self.nodes[id].as_mut().unwrap().prio = prio;
        loop {
            let smallest = self.node(id).children.iter().copied()
                .min_by(|&a, &b| self.node(a).prio.cmp(&self.node(b).prio));
            match smallest {
                Some(child) if self.node(child).prio < self.node(id).prio => {
                    self.swap_with_parent(child);
                    id = child;
                }
                _ => break,
            }
        }
    }
    pub fn set(&mut self, item: usize, prio: P) {
        self.ensure(item);
        match self.state(item) {
            State::InHeap => {
                let id = self.index[item] as usize;
                if prio < self.node(id).prio { self.decrease(item, prio); }
                else { self.increase(item, prio); }
            }
            _ => self.push(item, prio),
        }
    }
    pub fn erase(&mut self, item: usize) {
        let mut id = self.index[item] as usize;
        // Promote to a root, then remove that root.
        while self.node(id).parent.is_some() {
            let parent = self.node(id).parent.unwrap();
            self.swap_with_parent(id);
            id = parent;
        }
        self.remove_root(id);
    }
    pub fn priority(&self, item: usize) -> P {
        self.node(self.index[item] as usize).prio.clone()
    }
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
    /// Merge another heap into this one (original tree merge).
    pub fn merge(&mut self, other: BinomialHeap<P>) {
        // Re-push is O(n log n); tree-level merge would need arena
        // relocation, which the index-based port does not share.
        for slot in other.nodes.into_iter().flatten() {
            self.push(slot.item, slot.prio);
        }
    }
}
impl<P: Ord + Clone> Default for BinomialHeap<P> { fn default() -> Self { Self::new() } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heap_ops() {
        let mut h = BinomialHeap::new();
        for (i, p) in [(0, 5), (1, 3), (2, 8), (3, 1), (4, 4), (5, 7), (6, 2), (7, 6)] {
            h.push(i, p);
        }
        assert_eq!((h.size(), h.top(), h.prio()), (8, 3, 1));
        h.decrease(2, 0);
        assert_eq!(h.top(), 2);
        h.increase(2, 9);
        assert_eq!(h.top(), 3);
        h.set(5, 0);
        assert_eq!(h.top(), 5);
        h.set(9, 2);
        assert_eq!(h.priority(9), 2);
        h.erase(9);
        assert_eq!(h.state(9), State::PostHeap);
        let mut order = Vec::new();
        while !h.empty() { order.push(h.prio()); h.pop(); }
        assert_eq!(order, vec![0, 1, 2, 3, 4, 5, 6, 9]);
        let mut a = BinomialHeap::new();
        a.push(0, 4); a.push(1, 1);
        let mut b = BinomialHeap::new();
        b.push(2, 3); b.push(3, 2);
        a.merge(b);
        let mut order = Vec::new();
        while !a.empty() { order.push(a.prio()); a.pop(); }
        assert_eq!(order, vec![1, 2, 3, 4]);
        a.push(0, 1);
        a.clear();
        assert!(a.empty() && a.state(0) == State::PostHeap);
    }
}

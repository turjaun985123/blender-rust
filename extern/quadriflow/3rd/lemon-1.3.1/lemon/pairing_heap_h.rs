//! PairingHeap: meldable priority queue with decrease/increase/erase.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/pairing_heap.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention. Items are
//! `usize` ids (the upstream item->index map becomes a hash map here);
//! priorities are generic and ordered ascending (smallest on top).

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/pairing_heap.h";
pub const ORIGINAL_LINES: u32 = 474;
pub const STATUS: &str = "written";

use std::cmp::Ordering;
use std::collections::HashMap;

/// Lifecycle of an item, mirroring the upstream `State` enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Not yet inserted.
    PreHeap,
    /// Currently in the heap.
    InHeap,
    /// Removed from the heap.
    PostHeap,
}

#[derive(Clone, Debug)]
struct Node<P> {
    item: usize,
    prio: P,
    child: Option<usize>,
    sibling: Option<usize>,
    parent: Option<usize>,
}

/// Pairing heap: a heap-ordered multiway tree; `meld` links the larger
/// root under the smaller, `pop` re-links the root's children with the
/// two-pass pairing scheme. Amortized O(1) push/decrease, O(log n) pop.
#[derive(Clone, Debug)]
pub struct PairingHeap<P: Clone + Ord> {
    nodes: Vec<Option<Node<P>>>,
    index: HashMap<usize, usize>,
    states: HashMap<usize, State>,
    root: Option<usize>,
    len: usize,
}

impl<P: Clone + Ord> Default for PairingHeap<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P: Clone + Ord> PairingHeap<P> {
    pub fn new() -> Self {
        PairingHeap {
            nodes: Vec::new(),
            index: HashMap::new(),
            states: HashMap::new(),
            root: None,
            len: 0,
        }
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.index.clear();
        self.states.clear();
        self.root = None;
        self.len = 0;
    }

    pub fn size(&self) -> usize {
        self.len
    }

    pub fn empty(&self) -> bool {
        self.len == 0
    }

    pub fn state(&self, item: usize) -> State {
        self.states.get(&item).copied().unwrap_or(State::PreHeap)
    }

    fn prio_of(&self, node: usize) -> &P {
        &self.nodes[node].as_ref().unwrap().prio
    }

    /// Link two roots; the smaller priority wins, loser becomes its
    /// first child. Returns the new root.
    fn meld(&mut self, a: Option<usize>, b: Option<usize>) -> Option<usize> {
        let (a, b) = match (a, b) {
            (None, x) => return x,
            (x, None) => return x,
            (Some(a), Some(b)) => (a, b),
        };
        let (win, lose) = if self.prio_of(a) <= self.prio_of(b) {
            (a, b)
        } else {
            (b, a)
        };
        let old_child = self.nodes[win].as_ref().unwrap().child;
        {
            let l = self.nodes[lose].as_mut().unwrap();
            l.parent = Some(win);
            l.sibling = old_child;
        }
        let w = self.nodes[win].as_mut().unwrap();
        w.child = Some(lose);
        w.parent = None;
        w.sibling = None;
        Some(win)
    }

    /// Two-pass pairing merge of a sibling chain.
    fn merge_pairs(&mut self, first: Option<usize>) -> Option<usize> {
        let mut chain: Vec<usize> = Vec::new();
        let mut cur = first;
        while let Some(n) = cur {
            let next = self.nodes[n].as_ref().unwrap().sibling;
            let node = self.nodes[n].as_mut().unwrap();
            node.sibling = None;
            node.parent = None;
            chain.push(n);
            cur = next;
        }
        // First pass: meld adjacent pairs.
        let mut paired: Vec<usize> = Vec::new();
        let mut i = 0;
        while i + 1 < chain.len() {
            paired.push(self.meld(Some(chain[i]), Some(chain[i + 1])).unwrap());
            i += 2;
        }
        if i < chain.len() {
            paired.push(chain[i]);
        }
        // Second pass: fold right to left.
        let mut acc: Option<usize> = None;
        for n in paired.into_iter().rev() {
            acc = self.meld(Some(n), acc);
        }
        acc
    }

    /// Detach `node` from its parent/sibling chain, melding its
    /// children back into the heap. Afterwards `node` is a lone tree.
    fn cut(&mut self, node: usize) {
        let (parent, sibling, child) = {
            let n = self.nodes[node].as_ref().unwrap();
            (n.parent, n.sibling, n.child)
        };
        if self.root == Some(node) {
            self.root = None;
        } else if let Some(p) = parent {
            // Unlink from the parent's child chain.
            let mut cur = self.nodes[p].as_ref().unwrap().child;
            if cur == Some(node) {
                self.nodes[p].as_mut().unwrap().child = sibling;
            } else {
                while let Some(c) = cur {
                    let next = self.nodes[c].as_ref().unwrap().sibling;
                    if next == Some(node) {
                        self.nodes[c].as_mut().unwrap().sibling = sibling;
                        break;
                    }
                    cur = next;
                }
            }
        }
        let n = self.nodes[node].as_mut().unwrap();
        n.parent = None;
        n.sibling = None;
        n.child = None;
        let merged = self.merge_pairs(child);
        self.root = self.meld(self.root, merged);
    }

    /// Insert `item` with priority `prio`. The item must not be in
    /// the heap already (upstream precondition).
    pub fn push(&mut self, item: usize, prio: P) {
        debug_assert!(self.state(item) != State::InHeap);
        let id = self.nodes.len();
        self.nodes.push(Some(Node {
            item,
            prio,
            child: None,
            sibling: None,
            parent: None,
        }));
        self.index.insert(item, id);
        self.states.insert(item, State::InHeap);
        self.root = self.meld(self.root, Some(id));
        self.len += 1;
    }

    /// The smallest-priority item, if any.
    pub fn top(&self) -> Option<usize> {
        self.root.map(|r| self.nodes[r].as_ref().unwrap().item)
    }

    pub fn prio(&self, item: usize) -> P {
        let id = self.index[&item];
        self.prio_of(id).clone()
    }

    /// Remove and return the smallest-priority item.
    pub fn pop(&mut self) -> Option<usize> {
        let root = self.root?;
        let (item, child) = {
            let n = self.nodes[root].as_ref().unwrap();
            (n.item, n.child)
        };
        self.nodes[root] = None;
        self.index.remove(&item);
        self.states.insert(item, State::PostHeap);
        self.root = self.merge_pairs(child);
        self.len -= 1;
        Some(item)
    }

    /// Lower the priority of an item in the heap.
    pub fn decrease(&mut self, item: usize, prio: P) {
        let id = self.index[&item];
        debug_assert!(prio <= *self.prio_of(id));
        self.nodes[id].as_mut().unwrap().prio = prio;
        if self.root != Some(id) {
            self.cut(id);
            self.root = self.meld(self.root, Some(id));
        }
    }

    /// Raise the priority of an item in the heap.
    pub fn increase(&mut self, item: usize, prio: P) {
        let id = self.index[&item];
        debug_assert!(prio >= *self.prio_of(id));
        self.nodes[id].as_mut().unwrap().prio = prio;
        self.cut(id);
        self.root = self.meld(self.root, Some(id));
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

    /// Remove an arbitrary item from the heap.
    pub fn erase(&mut self, item: usize) {
        if self.state(item) != State::InHeap {
            return;
        }
        let id = self.index.remove(&item).unwrap();
        self.cut(id);
        self.nodes[id] = None;
        self.states.insert(item, State::PostHeap);
        self.len -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pops_in_order() {
        let mut h = PairingHeap::<i64>::new();
        for (item, prio) in [(0, 5), (1, 1), (2, 9), (3, 3), (4, 1)] {
            h.push(item, prio);
        }
        assert_eq!(h.size(), 5);
        let mut out = Vec::new();
        while let Some(it) = h.pop() {
            out.push(it);
        }
        assert_eq!(out.len(), 5);
        assert!(out[..2].contains(&1) && out[..2].contains(&4));
        assert_eq!(out[2..], [3, 0, 2]);
        assert!(h.empty());
        assert_eq!(h.state(0), State::PostHeap);
    }

    #[test]
    fn decrease_increase_erase() {
        let mut h = PairingHeap::<i64>::new();
        for i in 0..20usize {
            h.push(i, (i * 37 % 23) as i64);
        }
        h.decrease(7, -10);
        assert_eq!(h.top(), Some(7));
        h.increase(7, 100);
        h.erase(3);
        assert_eq!(h.state(3), State::PostHeap);
        let mut prev = i64::MIN;
        while let Some(it) = h.top() {
            let p = h.prio(it);
            assert!(p >= prev);
            prev = p;
            h.pop();
        }
    }

    #[test]
    fn set_pushes_and_updates() {
        let mut h = PairingHeap::<i64>::new();
        h.set(1, 10);
        h.set(2, 4);
        h.set(1, 2);
        assert_eq!(h.top(), Some(1));
        h.set(1, 8);
        assert_eq!(h.top(), Some(2));
        h.clear();
        assert!(h.empty());
        assert_eq!(h.state(1), State::PreHeap);
    }
}

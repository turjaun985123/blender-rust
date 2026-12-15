//! Rust port of upstream Blender file `source/blender/blenlib/intern/list_sort_impl.h`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Non-recursive stable merge sort for singly linked lists (from Mono eglib).
//! Upstream macro-template (node type, optional thunk/data field) becomes a
//! generic payload + comparator closure. Only `next` links are maintained.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/list_sort_impl.h";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str = "written";

use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq)]
pub struct Node<T> {
    pub data: T,
    pub next: Option<Box<Node<T>>>,
}
impl<T> Node<T> {
    pub fn new(data: T) -> Self { Self { data, next: None } }
    pub fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Option<Box<Node<T>>> {
        let mut head: Option<Box<Node<T>>> = None;
        let mut tail: *mut Option<Box<Node<T>>> = &mut head;
        for data in iter {
            // SAFETY: tail points at the current last `next` slot (or head),
            // which outlives the loop; no other reference aliases it.
            unsafe {
                *tail = Some(Box::new(Node::new(data)));
                tail = &mut (*tail).as_mut().unwrap().next;
            }
        }
        head
    }
    pub fn len(list: &Option<Box<Node<T>>>) -> usize {
        let (mut n, mut cur) = (0, list);
        while let Some(node) = cur { n += 1; cur = &node.next; }
        n
    }
    pub fn iter(list: &Option<Box<Node<T>>>) -> impl Iterator<Item = &T> {
        let mut cur = list.as_deref();
        std::iter::from_fn(move || {
            let node = cur?;
            cur = node.next.as_deref();
            Some(&node.data)
        })
    }
    pub fn into_vec(mut list: Option<Box<Node<T>>>) -> Vec<T> {
        let mut out = Vec::new();
        while let Some(mut node) = list {
            list = node.next.take();
            out.push(node.data);
        }
        out
    }
}

type List<T> = Option<Box<Node<T>>>;

/// Stable merge: right node taken only when cmp(left, right) is Greater.
fn merge_lists<T>(mut first: List<T>, mut second: List<T>,
                  cmp: &mut dyn FnMut(&T, &T) -> Ordering) -> List<T> {
    let mut head: List<T> = None;
    let mut tail: *mut List<T> = &mut head;
    loop {
        let take_first = match (&first, &second) {
            (Some(a), Some(b)) => cmp(&a.data, &b.data) != Ordering::Greater,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => break,
        };
        let src = if take_first { &mut first } else { &mut second };
        let mut node = src.take().unwrap();
        *src = node.next.take();
        // SAFETY: same tail-slot invariant as Node::from_iter.
        unsafe {
            *tail = Some(node);
            tail = &mut (*tail).as_mut().unwrap().next;
        }
    }
    head
}

const MAX_RANKS: usize = usize::BITS as usize - 4;

/// ranks[i] is empty or a sorted list of length >= 2^(i+1); inserting lists
/// mirrors incrementing a binary counter, giving O(n log n).
struct SortInfo<T> {
    min_rank: usize,
    n_ranks: usize,
    ranks: Vec<List<T>>,
}
impl<T> SortInfo<T> {
    fn new() -> Self {
        Self { min_rank: 0, n_ranks: 0, ranks: (0..MAX_RANKS).map(|_| None).collect() }
    }
    fn sweep_up(&mut self, mut list: List<T>, upto: usize,
                cmp: &mut dyn FnMut(&T, &T) -> Ordering) -> List<T> {
        for i in self.min_rank..upto {
            list = merge_lists(self.ranks[i].take(), list, cmp);
        }
        list
    }
    /// Insert sorted list with length in [2^(rank+1), 2^(rank+2)).
    fn insert_list(&mut self, mut list: List<T>, mut rank: usize,
                   cmp: &mut dyn FnMut(&T, &T) -> Ordering) {
        let mut i;
        if rank > self.n_ranks {
            rank = rank.min(MAX_RANKS);
            list = merge_lists(self.sweep_up(None, self.n_ranks, cmp), list, cmp);
            i = self.n_ranks;
            while i < rank && i < MAX_RANKS { self.ranks[i] = None; i += 1; }
        } else {
            if rank > 0 {
                list = merge_lists(self.sweep_up(None, rank, cmp), list, cmp);
            }
            i = rank;
            while i < self.n_ranks && self.ranks[i].is_some() {
                list = merge_lists(self.ranks[i].take(), list, cmp);
                i += 1;
            }
        }
        if i >= MAX_RANKS { i = MAX_RANKS - 1; }
        if i >= self.n_ranks { self.n_ranks = i + 1; }
        self.min_rank = i;
        self.ranks[i] = list;
    }
}

pub fn list_sort<T>(mut list: List<T>, cmp: &mut dyn FnMut(&T, &T) -> Ordering) -> List<T> {
    let mut si = SortInfo::new();
    while let Some(mut first) = list.take() {
        match first.next.take() {
            None => { list = Some(first); break; }
            Some(mut second) => {
                list = second.next.take();
                let pair = if cmp(&first.data, &second.data) == Ordering::Greater {
                    second.next = Some(first);
                    second
                } else {
                    first.next = Some(second);
                    first
                };
                si.insert_list(Some(pair), 0, cmp);
            }
        }
    }
    let n = si.n_ranks;
    si.sweep_up(list, n, cmp)
}

/// Upstream SORT_IMPL_LINKTYPE_DATA variant: compare a key, not the node.
pub fn list_sort_by_key<T, K: Ord>(list: List<T>, mut key: impl FnMut(&T) -> K) -> List<T> {
    list_sort(list, &mut |a, b| key(a).cmp(&key(b)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sorts_and_is_stable() {
        let sorted = |v: Vec<i32>| Node::into_vec(list_sort(Node::from_iter(v), &mut |a, b| a.cmp(b)));
        assert_eq!(sorted(vec![]), Vec::<i32>::new());
        assert_eq!(sorted(vec![3, 1, 2]), vec![1, 2, 3]);
        let v: Vec<i32> = (0..1000).map(|i| (i * 7919) % 1000).collect();
        let mut expect = v.clone();
        expect.sort();
        assert_eq!(sorted(v), expect);
        let list = Node::from_iter([(1, 'a'), (0, 'b'), (1, 'c'), (0, 'd'), (1, 'e')]);
        assert_eq!(Node::into_vec(list_sort_by_key(list, |p| p.0)),
                   vec![(0, 'b'), (0, 'd'), (1, 'a'), (1, 'c'), (1, 'e')]);
    }
}

//! RadixHeap: monotone integer priority queue (radix heap).
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/radix_heap.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention. Items are
//! `usize` ids, priorities are `i32` as upstream. Priorities must be
//! monotone: nothing may be pushed/decreased below the last extracted
//! priority; violating that yields `PriorityUnderflowError`.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/radix_heap.h";
pub const ORIGINAL_LINES: u32 = 438;
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::fmt;

/// Lifecycle of an item, mirroring the upstream `State` enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    PreHeap,
    InHeap,
    PostHeap,
}

/// Raised when a priority below the last extracted one is inserted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PriorityUnderflowError;

impl fmt::Display for PriorityUnderflowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "priority underflow in radix heap")
    }
}

impl std::error::Error for PriorityUnderflowError {}

const BUCKETS: usize = 33; // bucket 0 plus one per bit of a u32 key

/// Radix heap over sign-flipped `i32` keys. Bucket `k > 0` holds keys
/// whose highest bit differing from the last extracted key is bit
/// `k - 1`; bucket 0 holds keys equal to it. Extraction redistributes
/// the lowest non-empty bucket around its minimum.
#[derive(Clone, Debug)]
pub struct RadixHeap {
    buckets: Vec<Vec<(usize, u32)>>,
    /// item -> (bucket, slot) for items currently in the heap.
    index: HashMap<usize, (usize, usize)>,
    prios: HashMap<usize, i32>,
    states: HashMap<usize, State>,
    /// Last extracted key; all live keys are >= this once extraction
    /// has begun.
    last: u32,
    extracted: bool,
    len: usize,
}

impl Default for RadixHeap {
    fn default() -> Self {
        Self::new()
    }
}

impl RadixHeap {
    pub fn new() -> Self {
        RadixHeap {
            buckets: vec![Vec::new(); BUCKETS],
            index: HashMap::new(),
            prios: HashMap::new(),
            states: HashMap::new(),
            last: 0,
            extracted: false,
            len: 0,
        }
    }

    pub fn clear(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
        self.index.clear();
        self.prios.clear();
        self.states.clear();
        self.last = 0;
        self.extracted = false;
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

    fn key(prio: i32) -> u32 {
        (prio as u32) ^ 0x8000_0000
    }

    fn unkey(key: u32) -> i32 {
        (key ^ 0x8000_0000) as i32
    }

    fn bucket_of(&self, key: u32) -> usize {
        let diff = key ^ self.last;
        if diff == 0 {
            0
        } else {
            32 - diff.leading_zeros() as usize
        }
    }

    fn insert_entry(&mut self, item: usize, key: u32) {
        let b = self.bucket_of(key);
        let slot = self.buckets[b].len();
        self.buckets[b].push((item, key));
        self.index.insert(item, (b, slot));
    }

    fn remove_entry(&mut self, item: usize) {
        let (b, slot) = self.index.remove(&item).unwrap();
        let moved = self.buckets[b].swap_remove(slot);
        if slot < self.buckets[b].len() {
            let other = self.buckets[b][slot].0;
            self.index.insert(other, (b, slot));
        }
        debug_assert_eq!(moved.0, item);
    }

    /// Make bucket 0 hold the minimum key(s), advancing `last`.
    fn find_min(&mut self) {
        if !self.buckets[0].is_empty() || self.len == 0 {
            return;
        }
        let b = (1..BUCKETS)
            .find(|&b| !self.buckets[b].is_empty())
            .expect("non-empty heap has a non-empty bucket");
        let min_key = self.buckets[b].iter().map(|e| e.1).min().unwrap();
        self.last = min_key;
        let entries = std::mem::take(&mut self.buckets[b]);
        for (item, key) in entries {
            self.insert_entry(item, key);
        }
    }

    pub fn push(&mut self, item: usize, prio: i32) -> Result<(), PriorityUnderflowError> {
        debug_assert!(self.state(item) != State::InHeap);
        let key = Self::key(prio);
        if self.extracted && key < self.last {
            return Err(PriorityUnderflowError);
        }
        self.prios.insert(item, prio);
        self.states.insert(item, State::InHeap);
        self.insert_entry(item, key);
        self.len += 1;
        Ok(())
    }

    pub fn top(&mut self) -> Option<usize> {
        self.find_min();
        self.buckets[0].first().map(|e| e.0)
    }

    pub fn prio(&self, item: usize) -> i32 {
        self.prios[&item]
    }

    pub fn pop(&mut self) -> Option<usize> {
        let item = self.top()?;
        self.remove_entry(item);
        self.prios.remove(&item);
        self.states.insert(item, State::PostHeap);
        self.extracted = true;
        self.len -= 1;
        Some(item)
    }

    pub fn decrease(&mut self, item: usize, prio: i32) -> Result<(), PriorityUnderflowError> {
        let key = Self::key(prio);
        if self.extracted && key < self.last {
            return Err(PriorityUnderflowError);
        }
        debug_assert!(prio <= self.prio(item));
        self.remove_entry(item);
        self.prios.insert(item, prio);
        self.insert_entry(item, key);
        Ok(())
    }

    pub fn increase(&mut self, item: usize, prio: i32) {
        debug_assert!(prio >= self.prio(item));
        self.remove_entry(item);
        self.prios.insert(item, prio);
        self.insert_entry(item, Self::key(prio));
    }

    /// Set the priority: push if absent, decrease/increase if present.
    pub fn set(&mut self, item: usize, prio: i32) -> Result<(), PriorityUnderflowError> {
        match self.state(item) {
            State::InHeap => {
                if prio < self.prio(item) {
                    self.decrease(item, prio)
                } else if prio > self.prio(item) {
                    self.increase(item, prio);
                    Ok(())
                } else {
                    Ok(())
                }
            }
            _ => self.push(item, prio),
        }
    }

    pub fn erase(&mut self, item: usize) {
        if self.state(item) != State::InHeap {
            return;
        }
        self.remove_entry(item);
        self.prios.remove(&item);
        self.states.insert(item, State::PostHeap);
        self.len -= 1;
    }

    /// Smallest priority currently in the heap, if any.
    pub fn min_value(&mut self) -> Option<i32> {
        self.top().map(|_| Self::unkey(self.last))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pops_sorted_with_negatives() {
        let mut h = RadixHeap::new();
        let mut expect = Vec::new();
        for i in 0..200usize {
            let p = ((i * 73) % 181) as i32 - 90;
            h.push(i, p).unwrap();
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
    fn monotone_decrease_and_underflow() {
        let mut h = RadixHeap::new();
        h.push(0, 10).unwrap();
        h.push(1, 20).unwrap();
        h.push(2, 30).unwrap();
        assert_eq!(h.pop(), Some(0));
        // Below the last extracted priority (10): underflow.
        assert_eq!(h.decrease(2, 5), Err(PriorityUnderflowError));
        assert_eq!(h.push(3, 9), Err(PriorityUnderflowError));
        h.decrease(2, 15).unwrap();
        assert_eq!(h.top(), Some(2));
        h.increase(2, 25);
        assert_eq!(h.pop(), Some(1));
        h.erase(2);
        assert!(h.empty());
        assert_eq!(h.state(2), State::PostHeap);
    }

    #[test]
    fn dijkstra_style_relaxation() {
        // Distances only ever decrease to values >= last extracted.
        let mut h = RadixHeap::new();
        for i in 0..50usize {
            h.push(i, i32::MAX / 2).unwrap();
        }
        h.decrease(0, 0).unwrap();
        let mut prev = i32::MIN;
        while let Some(u) = h.top() {
            let d = h.prio(u);
            assert!(d >= prev);
            prev = d;
            h.pop();
            for v in [u + 1, u + 7] {
                if v < 50 && h.state(v) == State::InHeap {
                    let nd = d + (v - u) as i32;
                    if nd < h.prio(v) {
                        h.decrease(v, nd).unwrap();
                    }
                }
            }
        }
    }
}

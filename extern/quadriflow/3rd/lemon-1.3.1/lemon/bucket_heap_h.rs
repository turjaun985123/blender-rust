//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bucket_heap.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Bucket heap for integer priorities: buckets are doubly linked lists
//! over item slots; a monotone cursor tracks the extremal bucket.
//! Items are plain usize ids; state map is owned (original: external
//! ItemIntMap). MIN=true is a min-heap, false a max-heap.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bucket_heap.h";
pub const ORIGINAL_LINES: u32 = 594;
pub const STATUS: &str = "written-partial: external ItemIntMap replaced by owned state vector; SimpleBucketHeap shares BucketHeap core";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { InHeap, PreHeap, PostHeap }
/// Direction traits (original DirectionTraits<MIN>).
pub struct DirectionTraits<const MIN: bool>;
impl<const MIN: bool> DirectionTraits<MIN> {
    pub fn less(left: i32, right: i32) -> bool { if MIN { left < right } else { left > right } }
    pub fn increase(value: &mut i32) { if MIN { *value += 1; } else { *value -= 1; } }
}
#[derive(Debug, Clone, Copy)]
struct BucketItem { item: usize, value: i32, prev: i32, next: i32 }
#[derive(Debug, Clone)]
pub struct BucketHeap<const MIN: bool = true> {
    data: Vec<BucketItem>,
    first: Vec<i32>,       // bucket head slot per priority offset
    offset: i32,           // priority of first[0]
    extremum: i32,         // cursor priority (original _minimum)
    index: Vec<i32>,       // item -> slot, -1 absent
    state: Vec<State>,
}
impl<const MIN: bool> Default for BucketHeap<MIN> { fn default() -> Self { Self::new() } }
impl<const MIN: bool> BucketHeap<MIN> {
    pub fn new() -> Self {
        Self { data: Vec::new(), first: Vec::new(), offset: 0, extremum: 0, index: Vec::new(), state: Vec::new() }
    }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn empty(&self) -> bool { self.data.is_empty() }
    pub fn clear(&mut self) {
        self.data.clear(); self.first.clear(); self.offset = 0; self.extremum = 0;
        for i in &mut self.index { *i = -1; }
        for s in &mut self.state { *s = State::PreHeap; }
    }
    fn ensure_item(&mut self, item: usize) {
        if item >= self.index.len() {
            self.index.resize(item + 1, -1);
            self.state.resize(item + 1, State::PreHeap);
        }
    }
    fn bucket_pos(&mut self, prio: i32) -> usize {
        if self.first.is_empty() { self.offset = prio; self.first.push(-1); return 0; }
        if prio < self.offset {
            let shift = (self.offset - prio) as usize;
            let mut nf = vec![-1; shift];
            nf.append(&mut self.first);
            self.first = nf;
            self.offset = prio;
            return 0;
        }
        let pos = (prio - self.offset) as usize;
        if pos >= self.first.len() { self.first.resize(pos + 1, -1); }
        pos
    }
    fn lace(&mut self, idx: usize) {
        let prio = self.data[idx].value;
        let pos = self.bucket_pos(prio);
        let head = self.first[pos];
        self.data[idx].prev = -1;
        self.data[idx].next = head;
        if head != -1 { self.data[head as usize].prev = idx as i32; }
        self.first[pos] = idx as i32;
    }
    fn unlace(&mut self, idx: usize) {
        let (p, q, prio) = (self.data[idx].prev, self.data[idx].next, self.data[idx].value);
        if p != -1 { self.data[p as usize].next = q; }
        else {
            let pos = (prio - self.offset) as usize;
            if pos < self.first.len() { self.first[pos] = q; }
        }
        if q != -1 { self.data[q as usize].prev = p; }
        self.data[idx].prev = -1; self.data[idx].next = -1;
    }
    fn relocate_last(&mut self, idx: usize) {
        let last = self.data.len() - 1;
        if idx != last {
            self.data[idx] = self.data[last];
            let (p, q, item) = (self.data[idx].prev, self.data[idx].next, self.data[idx].item);
            if p != -1 { self.data[p as usize].next = idx as i32; }
            else {
                let pos = (self.data[idx].value - self.offset) as usize;
                self.first[pos] = idx as i32;
            }
            if q != -1 { self.data[q as usize].prev = idx as i32; }
            self.index[item] = idx as i32;
        }
        self.data.pop();
    }
    pub fn push(&mut self, item: usize, prio: i32) {
        self.ensure_item(item);
        assert_eq!(self.index[item], -1, "item already in heap");
        let idx = self.data.len();
        self.data.push(BucketItem { item, value: prio, prev: -1, next: -1 });
        self.index[item] = idx as i32;
        self.state[item] = State::InHeap;
        self.lace(idx);
        if self.data.len() == 1 || DirectionTraits::<MIN>::less(prio, self.extremum) {
            self.extremum = prio;
        }
    }
    fn advance_cursor(&mut self) {
        // move extremum toward worse priorities until non-empty bucket
        loop {
            let pos = self.extremum - self.offset;
            if pos >= 0 && (pos as usize) < self.first.len() && self.first[pos as usize] != -1 { break; }
            if self.data.is_empty() { break; }
            DirectionTraits::<MIN>::increase(&mut self.extremum);
            // safety bound: cursor cannot pass all buckets
            if MIN && self.extremum - self.offset > self.first.len() as i32 + 1 { break; }
            if !MIN && self.extremum < self.offset - 1 { break; }
        }
    }
    pub fn top(&mut self) -> usize {
        assert!(!self.empty());
        self.advance_cursor();
        let pos = (self.extremum - self.offset) as usize;
        self.data[self.first[pos] as usize].item
    }
    pub fn prio(&mut self) -> i32 {
        assert!(!self.empty());
        self.advance_cursor();
        self.extremum
    }
    pub fn pop(&mut self) {
        let item = self.top();
        let idx = self.index[item] as usize;
        self.unlace(idx);
        self.relocate_last(idx);
        self.index[item] = -1;
        self.state[item] = State::PostHeap;
    }
    pub fn erase(&mut self, item: usize) {
        self.ensure_item(item);
        let idx = self.index[item];
        if idx == -1 { return; }
        self.unlace(idx as usize);
        self.relocate_last(idx as usize);
        self.index[item] = -1;
        self.state[item] = State::PostHeap;
    }
    pub fn get(&self, item: usize) -> Option<i32> {
        if item >= self.index.len() || self.index[item] == -1 { None }
        else { Some(self.data[self.index[item] as usize].value) }
    }
    pub fn state(&self, item: usize) -> State {
        if item >= self.state.len() { State::PreHeap } else { self.state[item] }
    }
    pub fn contains(&self, item: usize) -> bool { self.get(item).is_some() }
    /// Decrease (min-heap) / increase (max-heap) priority toward extremum.
    pub fn decrease(&mut self, item: usize, prio: i32) {
        self.ensure_item(item);
        let idx = self.index[item];
        assert!(idx != -1, "decrease of absent item");
        self.unlace(idx as usize);
        self.data[idx as usize].value = prio;
        self.lace(idx as usize);
        if DirectionTraits::<MIN>::less(prio, self.extremum) { self.extremum = prio; }
    }
    pub fn increase(&mut self, item: usize, prio: i32) { self.decrease(item, prio); }
    /// Set priority, pushing if absent (original `set`).
    pub fn set(&mut self, item: usize, prio: i32) {
        self.ensure_item(item);
        if self.index[item] == -1 { self.push(item, prio); } else { self.decrease(item, prio); }
    }
}
/// Original SimpleBucketHeap: same core, items are their own ids with
/// an internally managed map (here identical type, min direction).
pub type SimpleBucketHeap = BucketHeap<true>;
pub type MaxBucketHeap = BucketHeap<false>;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_heap_order() {
        let mut h = BucketHeap::<true>::new();
        h.push(0, 5); h.push(1, 2); h.push(2, 9); h.push(3, 2);
        assert_eq!(h.prio(), 2);
        h.decrease(2, 1);
        assert_eq!(h.top(), 2);
        let mut order = Vec::new();
        while !h.empty() { order.push(h.prio()); h.pop(); }
        assert_eq!(order, vec![1, 2, 2, 5]);
        assert_eq!(h.state(0), State::PostHeap);
    }
    #[test]
    fn max_heap_and_erase() {
        let mut h = MaxBucketHeap::new();
        h.push(0, 5); h.push(1, 2); h.push(2, 9);
        assert_eq!(h.top(), 2);
        h.erase(2);
        assert_eq!(h.top(), 0);
        h.set(1, 20);
        assert_eq!(h.top(), 1);
        assert_eq!(h.get(1), Some(20));
    }
}

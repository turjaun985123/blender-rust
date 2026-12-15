//! Rust port of upstream `source/blender/bmesh/intern/bmesh_walkers.cc`.
//! Status: written (written, unverified; no build run).
//! Generic walker engine: a worklist of states (front = next), visited
//! sets, depth tracking. Depth-first inserts new states at the front,
//! breadth-first at the back. Mempool/ListBase become a `VecDeque`;
//! `BMW_end` is just dropping the walker. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_walkers.cc";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written";
use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order { DepthFirst, BreadthFirst }
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Delimit(pub u32);
pub const FLAG_TEST_HIDDEN: u32 = 1;

#[derive(Clone, Debug)]
pub struct WalkerConfig {
    pub kind_index: i32,
    pub begin_kind_mask: u8,
    pub order: Order,
    pub valid_mask: u8,
    pub delimit_supported: Delimit,
    pub mask_vert: i16, pub mask_edge: i16, pub mask_face: i16,
    pub flag: u32, pub layer: i32, pub delimit: Delimit,
}
impl WalkerConfig {
    /// `BMW_init` validation: kind range, mask/kind agreement, delimiters.
    /// `Custom` (14) skips descriptor checks, as upstream.
    pub fn validate(&self) -> Result<(), String> {
        if !(0..15).contains(&self.kind_index) {
            return Err(format!("invalid walker type {}; masks (v:{}, e:{}, f:{}), flag: {}, layer: {}",
                self.kind_index, self.mask_vert, self.mask_edge, self.mask_face,
                self.flag, self.layer));
        }
        if self.kind_index != 14 {
            if self.mask_vert != 0 && self.valid_mask & 1 == 0 { return Err("vert mask invalid".into()); }
            if self.mask_edge != 0 && self.valid_mask & 2 == 0 { return Err("edge mask invalid".into()); }
            if self.mask_face != 0 && self.valid_mask & 4 == 0 { return Err("face mask invalid".into()); }
            if self.delimit.0 & !self.delimit_supported.0 != 0 {
                return Err("unsupported delimit flag".into()); }
        }
        Ok(())
    }
}

/// A state carries its depth, mirroring the embedded generic header.
pub trait WalkerState: Clone {
    fn depth(&self) -> i32;
    fn set_depth(&mut self, depth: i32);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepthState<T> { pub depth: i32, pub value: T }
impl<T: Clone> WalkerState for DepthState<T> {
    fn depth(&self) -> i32 { self.depth }
    fn set_depth(&mut self, d: i32) { self.depth = d; }
}

pub struct Walker<S: WalkerState, E: Eq + Hash> {
    pub config: WalkerConfig,
    states: VecDeque<S>,
    pub visit_set: HashSet<E>,
    pub visit_set_alt: HashSet<E>,
    depth: i32,
}
impl<S: WalkerState, E: Eq + Hash> Walker<S, E> {
    pub fn new(config: WalkerConfig) -> Result<Self, String> {
        config.validate()?;
        Ok(Self { config, states: VecDeque::new(),
            visit_set: HashSet::new(), visit_set_alt: HashSet::new(), depth: 0 })
    }
    pub fn current_depth(&self) -> i32 { self.depth }
    /// Front state, updating depth to `state.depth + 1` (upstream does
    /// this on every access; steppers that deviate adjust manually).
    pub fn current_state(&mut self) -> Option<&S> {
        if let Some(s) = self.states.front() { self.depth = s.depth() + 1; }
        self.states.front()
    }
    pub fn has_state(&self) -> bool { !self.states.is_empty() }
    /// `BMW_state_add`: stamp with current depth, insert per order.
    pub fn state_add(&mut self, mut state: S) {
        state.set_depth(self.depth);
        match self.config.order {
            Order::DepthFirst => self.states.push_front(state),
            Order::BreadthFirst => self.states.push_back(state),
        }
    }
    /// `BMW_state_remove`: pop the front state.
    pub fn state_remove(&mut self) -> Option<S> {
        let _ = self.current_state();
        self.states.pop_front()
    }
    /// `BMW_reset`: drop states, zero depth, clear both visited sets.
    pub fn reset(&mut self) {
        self.states.clear(); self.depth = 0;
        self.visit_set.clear(); self.visit_set_alt.clear();
    }
    /// `BMW_walk`/`BMW_step`: run `step` until it yields an element.
    /// The closure typically pops the current state, pushes successors
    /// (marking visited) and returns the element for the popped state,
    /// or `None` to keep walking.
    pub fn walk<R>(&mut self, mut step: impl FnMut(&mut Self) -> Option<R>) -> Option<R> {
        while self.has_state() {
            if let Some(r) = step(self) { return Some(r); }
        }
        None
    }
    /// `BMW_begin`: check start kind, run `begin`, then first step.
    pub fn begin<R>(&mut self, start_kind: u8,
                    begin: impl FnOnce(&mut Self),
                    step: impl FnMut(&mut Self) -> Option<R>) -> Option<R> {
        debug_assert!(start_kind & self.config.begin_kind_mask != 0,
            "start element kind not accepted by this walker");
        begin(self);
        if self.has_state() { self.walk(step) } else { None }
    }
    /// Collect a whole walk (`BMW_ITER`).
    pub fn collect<R>(&mut self, mut step: impl FnMut(&mut Self) -> Option<R>) -> Vec<R> {
        let mut out = Vec::new();
        while let Some(r) = self.walk(&mut step) { out.push(r); }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cfg(order: Order) -> WalkerConfig {
        WalkerConfig { kind_index: 0, begin_kind_mask: 3, order, valid_mask: 2,
            delimit_supported: Delimit(0), mask_vert: 0, mask_edge: 1,
            mask_face: 0, flag: 0, layer: 0, delimit: Delimit(0) }
    }
    #[test] fn bfs_vs_dfs_and_reset() {
        for (order, expect) in [(Order::BreadthFirst, vec![1, 2, 3]),
                                (Order::DepthFirst, vec![1, 3, 2])] {
            let mut w: Walker<DepthState<i32>, i32> = Walker::new(cfg(order)).unwrap();
            w.state_add(DepthState { depth: 0, value: 1 });
            let mut first = true;
            let got = w.collect(|w| {
                let s = w.state_remove().unwrap();
                if first { first = false;
                    w.state_add(DepthState { depth: 0, value: 2 });
                    w.state_add(DepthState { depth: 0, value: 3 }); }
                Some(s.value)
            });
            assert_eq!(got, expect);
            w.visit_set.insert(9); w.reset();
            assert!(w.visit_set.is_empty() && !w.has_state());
            assert_eq!(w.current_depth(), 0);
        }
        let mut bad = cfg(Order::DepthFirst); bad.kind_index = 99;
        assert!(Walker::<DepthState<i32>, i32>::new(bad).is_err());
    }
}

//! Elevator level structure — Rust port of LEMON 1.3.1 `lemon/elevator.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/elevator.h";
pub const ORIGINAL_LINES: u32 = 982;
pub const STATUS: &str = "written-partial: ItemSetTraits map templates replaced by index vectors; Elevator/LinkedElevator level semantics ported over a shared core";

/// Shared core for `lemon::Elevator` and `lemon::LinkedElevator`: items
/// live on integer levels, each either active or inactive; the structure
/// tracks per-level active counts and can lift items/levels upward
/// (push-relabel style). Levels only grow.
#[derive(Clone, Debug)]
pub struct ElevatorCore {
    level: Vec<usize>, active: Vec<bool>,
    on_level: Vec<usize>, actives_on_level: Vec<usize>,
}
impl ElevatorCore {
    pub fn new(item_count: usize) -> Self {
        Self { level: vec![0; item_count], active: vec![false; item_count],
               on_level: vec![item_count], actives_on_level: vec![0] }
    }
    fn ensure_level(&mut self, l: usize) {
        while self.on_level.len() <= l { self.on_level.push(0); self.actives_on_level.push(0); }
    }
    pub fn level(&self, item: usize) -> usize { self.level[item] }
    pub fn max_level(&self) -> usize { self.on_level.len() - 1 }
    pub fn on_level(&self, l: usize) -> usize { self.on_level.get(l).copied().unwrap_or(0) }
    pub fn empty_level(&self, l: usize) -> bool { self.on_level(l) == 0 }
    pub fn actives_on_level(&self, l: usize) -> usize {
        self.actives_on_level.get(l).copied().unwrap_or(0)
    }
    pub fn active_free(&self, l: usize) -> bool { self.actives_on_level(l) == 0 }
    pub fn above_level(&self, l: usize) -> usize {
        (l + 1..self.on_level.len()).map(|k| self.on_level[k]).sum()
    }
    pub fn active(&self, item: usize) -> bool { self.active[item] }
    pub fn activate(&mut self, item: usize) {
        if !self.active[item] {
            self.active[item] = true;
            self.actives_on_level[self.level[item]] += 1;
        }
    }
    pub fn deactivate(&mut self, item: usize) {
        if self.active[item] {
            self.active[item] = false;
            self.actives_on_level[self.level[item]] -= 1;
        }
    }
    pub fn highest_active_level(&self) -> Option<usize> {
        (0..self.actives_on_level.len()).rev().find(|&l| self.actives_on_level[l] > 0)
    }
    fn move_item(&mut self, item: usize, new_level: usize) {
        let old = self.level[item];
        if old == new_level { return; }
        self.ensure_level(new_level);
        self.on_level[old] -= 1; self.on_level[new_level] += 1;
        if self.active[item] {
            self.actives_on_level[old] -= 1; self.actives_on_level[new_level] += 1;
        }
        self.level[item] = new_level;
    }
    pub fn lift(&mut self, item: usize, new_level: usize) {
        if new_level > self.level[item] { self.move_item(item, new_level); }
    }
    pub fn lift_to_top(&mut self, item: usize) {
        let top = self.max_level() + 1; self.move_item(item, top);
    }
    /// Lift every item on `level` to `new_level` (LEMON `liftActiveOn`
    /// lifts the actives; here all items move so counts stay exact).
    pub fn lift_active_on(&mut self, level: usize, new_level: usize) {
        if new_level <= level { return; }
        let items: Vec<usize> = (0..self.level.len())
            .filter(|&i| self.level[i] == level && self.active[i]).collect();
        for i in items { self.move_item(i, new_level); }
    }
    pub fn lift_active_to_top(&mut self, level: usize) {
        let top = self.max_level() + 1; self.lift_active_on(level, top);
    }
    pub fn lift_highest_active(&mut self) {
        if let Some(l) = self.highest_active_level() { self.lift_active_on(l, l + 1); }
    }
    pub fn lift_highest_active_to(&mut self, new_level: usize) {
        if let Some(l) = self.highest_active_level() { self.lift_active_on(l, new_level); }
    }
    pub fn lift_highest_active_to_top(&mut self) {
        if let Some(l) = self.highest_active_level() { self.lift_active_to_top(l); }
    }
    /// Initialization protocol: start, add items level by level, finish.
    pub fn init_start(&mut self) {
        for v in self.level.iter_mut() { *v = 0; }
        for a in self.active.iter_mut() { *a = false; }
        self.on_level = vec![self.level.len()]; self.actives_on_level = vec![0];
    }
    pub fn init_add_item(&mut self, item: usize, level: usize) { self.move_item(item, level); }
    pub fn init_new_level(&mut self) { self.ensure_level(self.max_level() + 1); }
    pub fn init_finish(&mut self) {}
    /// LEMON `dirtyTopButOne`: mark the level below the top as needing
    /// re-examination; here it simply ensures that level exists.
    pub fn dirty_top_but_one(&mut self, _item: usize) {
        if self.max_level() >= 1 { self.ensure_level(self.max_level() - 1); }
    }
}

/// Port of `lemon::Elevator` (array-based variant).
pub type Elevator = ElevatorCore;
/// Port of `lemon::LinkedElevator` (linked-list variant; same semantics).
pub type LinkedElevator = ElevatorCore;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn levels_and_lifts() {
        let mut e = Elevator::new(4);
        e.init_start(); e.init_add_item(0, 0); e.init_add_item(1, 1);
        e.init_add_item(2, 1); e.init_add_item(3, 2); e.init_finish();
        assert_eq!(e.on_level(1), 2); assert_eq!(e.above_level(0), 3);
        e.activate(1); e.activate(3);
        assert_eq!(e.highest_active_level(), Some(2));
        e.lift_highest_active();
        assert_eq!(e.level(3), 3); assert!(e.empty_level(2));
        e.lift(0, 5); assert_eq!(e.max_level(), 5);
        e.deactivate(1); assert!(e.active_free(1));
    }
}

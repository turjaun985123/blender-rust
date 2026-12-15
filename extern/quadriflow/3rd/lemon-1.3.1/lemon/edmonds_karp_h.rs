//! Edmonds-Karp max flow — Rust port of LEMON 1.3.1 `lemon/edmonds_karp.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/edmonds_karp.h";
pub const ORIGINAL_LINES: u32 = 556;
pub const STATUS: &str = "written-partial: EdmondsKarpDefaultTraits/SetFlowMapTraits template-traits and Tolerance machinery not ported (i64 capacities); core algorithm ported";

use std::collections::VecDeque;

/// Port of `lemon::EdmondsKarp`: BFS augmenting-path max flow over arc ids
/// with i64 capacities. Residual capacity of an arc is `cap - flow`;
/// flow may go negative on the reverse direction, as in LEMON.
#[derive(Clone, Debug)]
pub struct EdmondsKarp {
    node_count: usize, arcs: Vec<(usize, usize)>, capacity: Vec<i64>,
    out_arcs: Vec<Vec<usize>>, in_arcs: Vec<Vec<usize>>,
    flow: Vec<i64>, source: usize, target: usize,
    pred: Vec<Option<(usize, bool)>>, // (arc, forward?)
    reached: Vec<bool>,
}
impl EdmondsKarp {
    pub fn new(node_count: usize, arcs: Vec<(usize, usize)>, capacity: Vec<i64>,
               source: usize, target: usize) -> Self {
        let mut out_arcs = vec![Vec::new(); node_count];
        let mut in_arcs = vec![Vec::new(); node_count];
        for (i, &(u, v)) in arcs.iter().enumerate() {
            if u < node_count { out_arcs[u].push(i); }
            if v < node_count { in_arcs[v].push(i); }
        }
        let m = arcs.len();
        Self { node_count, arcs, capacity, out_arcs, in_arcs,
               flow: vec![0; m], source, target,
               pred: vec![None; node_count], reached: vec![false; node_count] }
    }
    pub fn set_source(&mut self, s: usize) { self.source = s; }
    pub fn set_target(&mut self, t: usize) { self.target = t; }
    pub fn init(&mut self) { for f in self.flow.iter_mut() { *f = 0; } }
    /// Validate a supplied flow (capacity + conservation) and adopt it.
    pub fn checked_init(&mut self, flow: &[i64]) -> bool {
        if flow.len() != self.arcs.len() { return false; }
        let mut balance = vec![0i64; self.node_count];
        for (i, &f) in flow.iter().enumerate() {
            if f < 0 || f > self.capacity[i] { return false; }
            balance[self.arcs[i].0] -= f; balance[self.arcs[i].1] += f;
        }
        for v in 0..self.node_count {
            if v != self.source && v != self.target && balance[v] != 0 { return false; }
        }
        self.flow.copy_from_slice(flow); true
    }
    fn bfs(&mut self) -> bool {
        for v in 0..self.node_count { self.pred[v] = None; self.reached[v] = false; }
        let mut queue = VecDeque::new();
        self.reached[self.source] = true; queue.push_back(self.source);
        while let Some(v) = queue.pop_front() {
            for k in 0..self.out_arcs[v].len() {
                let a = self.out_arcs[v][k]; let w = self.arcs[a].1;
                if !self.reached[w] && self.capacity[a] - self.flow[a] > 0 {
                    self.reached[w] = true; self.pred[w] = Some((a, true)); queue.push_back(w);
                }
            }
            for k in 0..self.in_arcs[v].len() {
                let a = self.in_arcs[v][k]; let w = self.arcs[a].0;
                if !self.reached[w] && self.flow[a] > 0 {
                    self.reached[w] = true; self.pred[w] = Some((a, false)); queue.push_back(w);
                }
            }
        }
        self.reached[self.target]
    }
    /// One BFS augmentation; false when no augmenting path remains.
    pub fn augment(&mut self) -> bool {
        if !self.bfs() { return false; }
        let mut bottleneck = i64::MAX; let mut v = self.target;
        while v != self.source {
            let (a, fwd) = self.pred[v].unwrap();
            let residual = if fwd { self.capacity[a] - self.flow[a] } else { self.flow[a] };
            bottleneck = bottleneck.min(residual);
            v = if fwd { self.arcs[a].0 } else { self.arcs[a].1 };
        }
        let mut v = self.target;
        while v != self.source {
            let (a, fwd) = self.pred[v].unwrap();
            if fwd { self.flow[a] += bottleneck; v = self.arcs[a].0; }
            else { self.flow[a] -= bottleneck; v = self.arcs[a].1; }
        }
        true
    }
    pub fn start(&mut self) { while self.augment() {} }
    pub fn run(&mut self) { self.init(); self.start(); }
    pub fn flow_value(&self) -> i64 {
        let out: i64 = self.out_arcs[self.source].iter().map(|&a| self.flow[a]).sum();
        let inn: i64 = self.in_arcs[self.source].iter().map(|&a| self.flow[a]).sum();
        out - inn
    }
    pub fn flow(&self, arc: usize) -> i64 { self.flow[arc] }
    pub fn flow_map(&self) -> &[i64] { &self.flow }
    /// After `start`, the source side of a minimum s-t cut.
    pub fn min_cut(&self, node: usize) -> bool { self.reached[node] }
    pub fn min_cut_map(&self) -> Vec<bool> { self.reached.clone() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn max_flow_and_cut() {
        // Classic CLRS network, max flow 23.
        let arcs = vec![(0,1),(0,2),(1,2),(2,1),(1,3),(2,4),(3,2),(4,3),(3,5),(4,5)];
        let caps = vec![16,13,10,4,12,14,9,7,20,4];
        let mut ek = EdmondsKarp::new(6, arcs, caps, 0, 5);
        ek.run();
        assert_eq!(ek.flow_value(), 23);
        assert!(ek.min_cut(0) && !ek.min_cut(5));
    }
    #[test] fn checked_init_rejects() {
        let mut ek = EdmondsKarp::new(3, vec![(0,1),(1,2)], vec![5,5], 0, 2);
        assert!(!ek.checked_init(&[5, 0])); assert!(ek.checked_init(&[3, 3]));
        ek.start(); assert_eq!(ek.flow_value(), 5);
    }
}

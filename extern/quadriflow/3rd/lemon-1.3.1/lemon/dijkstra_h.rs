//! Dijkstra shortest paths — Rust port of LEMON 1.3.1 `lemon/dijkstra.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/dijkstra.h";
pub const ORIGINAL_LINES: u32 = 1303;
pub const STATUS: &str = "written-partial: DijkstraDefaultTraits/Set*Traits/DijkstraWizard template-traits, OperationTraits and heap-type machinery not ported; core algorithm ported with i64 lengths";

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Directed graph with per-arc lengths (non-negative for Dijkstra).
#[derive(Clone, Debug, Default)]
pub struct WeightedDigraph {
    pub node_count: usize, pub arcs: Vec<(usize, usize)>,
    pub lengths: Vec<i64>, pub out_arcs: Vec<Vec<usize>>,
}
impl WeightedDigraph {
    pub fn new(node_count: usize, arcs: Vec<(usize, usize)>, lengths: Vec<i64>) -> Self {
        let mut out_arcs = vec![Vec::new(); node_count];
        for (i, &(u, _)) in arcs.iter().enumerate() { if u < node_count { out_arcs[u].push(i); } }
        Self { node_count, arcs, lengths, out_arcs }
    }
    pub fn source(&self, arc: usize) -> usize { self.arcs[arc].0 }
    pub fn target(&self, arc: usize) -> usize { self.arcs[arc].1 }
}

/// Port of `lemon::Dijkstra`: binary-heap Dijkstra with lazy deletion,
/// predecessor/dist/processed maps and multi-source support.
#[derive(Clone, Debug)]
pub struct Dijkstra {
    graph: WeightedDigraph,
    pred: Vec<Option<usize>>, dist: Vec<i64>, processed: Vec<bool>,
    heap: BinaryHeap<Reverse<(i64, usize)>>,
}
impl Dijkstra {
    pub fn new(graph: WeightedDigraph) -> Self {
        let n = graph.node_count;
        Self { graph, pred: vec![None; n], dist: vec![i64::MAX; n],
               processed: vec![false; n], heap: BinaryHeap::new() }
    }
    pub fn init(&mut self) {
        for v in 0..self.graph.node_count {
            self.pred[v] = None; self.dist[v] = i64::MAX; self.processed[v] = false;
        }
        self.heap.clear();
    }
    pub fn add_source(&mut self, s: usize) { self.add_source_with_dist(s, 0); }
    pub fn add_source_with_dist(&mut self, s: usize, dst: i64) {
        if s < self.graph.node_count && dst < self.dist[s] {
            self.dist[s] = dst; self.pred[s] = None;
            self.heap.push(Reverse((dst, s)));
        }
    }
    pub fn empty_queue(&self) -> bool { self.next_node().is_none() }
    pub fn queue_size(&self) -> usize { self.heap.len() }
    pub fn next_node(&self) -> Option<usize> {
        self.heap.iter().map(|r| r.0).filter(|&(d, v)| d == self.dist[v] && !self.processed[v])
            .min().map(|(_, v)| v)
    }
    /// Finalize the closest queued node, relaxing its out-arcs.
    pub fn process_next_node(&mut self) -> Option<usize> {
        while let Some(Reverse((d, v))) = self.heap.pop() {
            if self.processed[v] || d != self.dist[v] { continue; }
            self.processed[v] = true;
            for k in 0..self.graph.out_arcs[v].len() {
                let arc = self.graph.out_arcs[v][k];
                let w = self.graph.target(arc);
                if w >= self.graph.node_count || self.processed[w] { continue; }
                let nd = d.saturating_add(self.graph.lengths[arc]);
                if nd < self.dist[w] {
                    self.dist[w] = nd; self.pred[w] = Some(arc);
                    self.heap.push(Reverse((nd, w)));
                }
            }
            return Some(v);
        }
        None
    }
    pub fn start(&mut self) { while self.process_next_node().is_some() {} }
    pub fn start_to(&mut self, t: usize) -> bool {
        loop {
            if t < self.graph.node_count && self.processed[t] { return true; }
            if self.process_next_node().is_none() { return false; }
        }
    }
    pub fn run(&mut self, s: usize) { self.init(); self.add_source(s); self.start(); }
    pub fn run_to(&mut self, s: usize, t: usize) -> bool {
        self.init(); self.add_source(s); self.start_to(t)
    }
    pub fn dist(&self, v: usize) -> i64 { self.dist[v] }
    pub fn current_dist(&self, v: usize) -> i64 { self.dist[v] }
    pub fn pred_arc(&self, v: usize) -> Option<usize> { self.pred[v] }
    pub fn pred_node(&self, v: usize) -> Option<usize> { self.pred[v].map(|a| self.graph.source(a)) }
    pub fn reached(&self, v: usize) -> bool { self.dist[v] != i64::MAX }
    pub fn processed(&self, v: usize) -> bool { self.processed[v] }
    pub fn path(&self, v: usize) -> Vec<usize> {
        let mut arcs = Vec::new(); let mut cur = v;
        while let Some(a) = self.pred[cur] { arcs.push(a); cur = self.graph.source(a); }
        arcs.reverse(); arcs
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn g() -> WeightedDigraph {
        WeightedDigraph::new(4, vec![(0,1),(0,2),(1,2),(1,3),(2,3)], vec![1,4,2,5,1])
    }
    #[test] fn shortest() {
        let mut d = Dijkstra::new(g()); d.run(0);
        assert_eq!(d.dist(3), 4); assert_eq!(d.path(3).len(), 3);
        assert!(d.processed(3));
    }
    #[test] fn unreachable_and_multi_source() {
        let mut d = Dijkstra::new(g()); assert!(!d.run_to(3, 0)); assert!(!d.reached(0));
        d.init(); d.add_source(1); d.add_source_with_dist(2, 10); d.start();
        assert_eq!(d.dist(3), 3);
    }
}

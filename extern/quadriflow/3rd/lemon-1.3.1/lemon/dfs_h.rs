//! Depth-first search — Rust port of LEMON 1.3.1 `lemon/dfs.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/dfs.h";
pub const ORIGINAL_LINES: u32 = 1637;
pub const STATUS: &str = "written-partial: DfsDefaultTraits/Set*MapTraits/DfsWizard template-traits and PredMapPath type machinery not ported; core Dfs algorithm ported";

/// Directed graph as arc list; `out_arcs[v]` lists arc ids leaving `v`.
#[derive(Clone, Debug, Default)]
pub struct Digraph { pub node_count: usize, pub arcs: Vec<(usize, usize)>, pub out_arcs: Vec<Vec<usize>> }
impl Digraph {
    pub fn new(node_count: usize, arcs: Vec<(usize, usize)>) -> Self {
        let mut out_arcs = vec![Vec::new(); node_count];
        for (i, &(u, _)) in arcs.iter().enumerate() { if u < node_count { out_arcs[u].push(i); } }
        Self { node_count, arcs, out_arcs }
    }
    pub fn target(&self, arc: usize) -> usize { self.arcs[arc].1 }
    pub fn source(&self, arc: usize) -> usize { self.arcs[arc].0 }
}

/// Port of `lemon::Dfs`: iterative DFS with explicit stack of
/// (node, next out-arc cursor), predecessor/dist/reached/processed maps.
#[derive(Clone, Debug)]
pub struct Dfs {
    graph: Digraph,
    pred: Vec<Option<usize>>, dist: Vec<i64>,
    reached: Vec<bool>, processed: Vec<bool>,
    stack: Vec<(usize, usize)>, // (node, next out-arc index)
}
impl Dfs {
    pub fn new(graph: Digraph) -> Self {
        let n = graph.node_count;
        Self { graph, pred: vec![None; n], dist: vec![0; n],
               reached: vec![false; n], processed: vec![false; n], stack: Vec::new() }
    }
    pub fn init(&mut self) {
        for v in 0..self.graph.node_count {
            self.pred[v] = None; self.dist[v] = 0;
            self.reached[v] = false; self.processed[v] = false;
        }
        self.stack.clear();
    }
    pub fn add_source(&mut self, s: usize) {
        if s < self.graph.node_count && !self.reached[s] {
            self.reached[s] = true; self.dist[s] = 0; self.pred[s] = None;
            self.stack.push((s, 0));
        }
    }
    pub fn empty_queue(&self) -> bool { self.stack.is_empty() }
    pub fn queue_size(&self) -> usize { self.stack.len() }
    /// Advance until the next tree arc is traversed; returns that arc.
    /// Nodes whose out-arcs are exhausted are marked processed and popped.
    pub fn process_next_arc(&mut self) -> Option<usize> {
        loop {
            let &(v, cursor) = self.stack.last()?;
            if cursor >= self.graph.out_arcs[v].len() {
                self.processed[v] = true; self.stack.pop(); continue;
            }
            let arc = self.graph.out_arcs[v][cursor];
            if let Some(top) = self.stack.last_mut() { top.1 += 1; }
            let w = self.graph.target(arc);
            if w < self.graph.node_count && !self.reached[w] {
                self.reached[w] = true; self.pred[w] = Some(arc);
                self.dist[w] = self.dist[v] + 1;
                self.stack.push((w, 0));
                return Some(arc);
            }
        }
    }
    pub fn start(&mut self) { while self.process_next_arc().is_some() {} }
    /// Run until `t` is reached (true) or the stack empties (false).
    pub fn start_to(&mut self, t: usize) -> bool {
        if t < self.graph.node_count && self.reached[t] { return true; }
        while let Some(arc) = self.process_next_arc() {
            if self.graph.target(arc) == t { return true; }
        }
        false
    }
    pub fn run(&mut self, s: usize) { self.init(); self.add_source(s); self.start(); }
    pub fn run_to(&mut self, s: usize, t: usize) -> bool {
        self.init(); self.add_source(s); self.start_to(t)
    }
    pub fn run_all(&mut self) {
        self.init();
        for v in 0..self.graph.node_count {
            if !self.reached[v] { self.add_source(v); self.start(); }
        }
    }
    pub fn dist(&self, v: usize) -> i64 { self.dist[v] }
    pub fn pred_arc(&self, v: usize) -> Option<usize> { self.pred[v] }
    pub fn pred_node(&self, v: usize) -> Option<usize> {
        self.pred[v].map(|a| self.graph.source(a))
    }
    pub fn reached(&self, v: usize) -> bool { self.reached[v] }
    pub fn processed(&self, v: usize) -> bool { self.processed[v] }
    /// Arc ids on the DFS tree path from a source to `v` (empty if source
    /// or unreached).
    pub fn path(&self, v: usize) -> Vec<usize> {
        let mut arcs = Vec::new(); let mut cur = v;
        while let Some(a) = self.pred[cur] { arcs.push(a); cur = self.graph.source(a); }
        arcs.reverse(); arcs
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn g() -> Digraph { Digraph::new(5, vec![(0,1),(0,2),(1,3),(2,3),(3,4)]) }
    #[test] fn reaches_all() {
        let mut d = Dfs::new(g()); d.run(0);
        assert!((0..5).all(|v| d.reached(v) && d.processed(v)));
        assert_eq!(d.dist(4), 3); assert_eq!(d.path(4).len(), 3);
    }
    #[test] fn run_to_stops() {
        let mut d = Dfs::new(g()); assert!(d.run_to(0, 3)); assert!(d.reached(3));
        let mut d2 = Dfs::new(g()); assert!(!d2.run_to(4, 0));
    }
    #[test] fn multi_source() {
        let mut d = Dfs::new(g()); d.init(); d.add_source(1); d.add_source(2); d.start();
        assert!(d.reached(4) && !d.reached(0));
    }
}

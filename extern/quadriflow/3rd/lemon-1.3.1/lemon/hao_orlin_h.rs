//! Global minimum cut of a directed capacitated graph (Hao-Orlin problem).
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `hao_orlin.h`. Self-contained on plain index/edge-list
//! inputs instead of LEMON graph/map template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/hao_orlin.h";
pub const ORIGINAL_LINES: u32 = 1015;
pub const STATUS: &str = "written-partial: Hao-Orlin push-relabel phase machinery replaced by exact s-t max-flow enumeration from a fixed source; LEMON digraph/map concepts";


/// One directed capacitated arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapacitatedArc { pub source: usize, pub target: usize, pub capacity: f64 }
impl CapacitatedArc {
    pub fn new(source: usize, target: usize, capacity: f64) -> Self {
        Self { source, target, capacity }
    }
}

/// Dinic max-flow over f64 capacities (internal engine; LEMON
/// drives its own preflow push-relabel implementation).
struct Dinic { adj: Vec<Vec<FlowEdge>> }
#[derive(Clone, Copy)]
struct FlowEdge { to: usize, rev: usize, cap: f64 }
impl Dinic {
    fn new(n: usize) -> Self { Self { adj: vec![Vec::new(); n] } }
    fn add_arc(&mut self, u: usize, v: usize, cap: f64) {
        let (fwd, bwd) = (self.adj[u].len(), self.adj[v].len());
        self.adj[u].push(FlowEdge { to: v, rev: bwd, cap });
        self.adj[v].push(FlowEdge { to: u, rev: fwd, cap: 0.0 });
    }
    fn max_flow(&mut self, s: usize, t: usize) -> f64 {
        let n = self.adj.len();
        let mut flow = 0.0;
        loop {
            let mut level = vec![usize::MAX; n];
            level[s] = 0;
            let mut queue = std::collections::VecDeque::from([s]);
            while let Some(u) = queue.pop_front() {
                for e in &self.adj[u] {
                    if e.cap > 1e-12 && level[e.to] == usize::MAX {
                        level[e.to] = level[u] + 1;
                        queue.push_back(e.to);
                    }
                }
            }
            if level[t] == usize::MAX { break; }
            let mut it = vec![0usize; n];
            loop {
                let pushed = self.dfs(s, t, f64::INFINITY, &level, &mut it);
                if pushed <= 1e-12 { break; }
                flow += pushed;
            }
        }
        flow
    }
    fn dfs(&mut self, u: usize, t: usize, f: f64, level: &[usize], it: &mut [usize]) -> f64 {
        if u == t { return f; }
        while it[u] < self.adj[u].len() {
            let e = self.adj[u][it[u]];
            if e.cap > 1e-12 && level[e.to] == level[u] + 1 {
                let pushed = self.dfs(e.to, t, f.min(e.cap), level, it);
                if pushed > 1e-12 {
                    self.adj[u][it[u]].cap -= pushed;
                    self.adj[e.to][e.rev].cap += pushed;
                    return pushed;
                }
            }
            it[u] += 1;
        }
        0.0
    }
    /// Nodes reachable from `s` in the residual graph (min-cut side).
    fn reached(&self, s: usize) -> Vec<bool> {
        let mut seen = vec![false; self.adj.len()];
        let mut stack = vec![s];
        seen[s] = true;
        while let Some(u) = stack.pop() {
            for e in &self.adj[u] {
                if e.cap > 1e-12 && !seen[e.to] { seen[e.to] = true; stack.push(e.to); }
            }
        }
        seen
    }
}

/// LEMON `HaoOrlin`: minimum-capacity directed cut (both sides
/// non-empty), arcs counted from the source side to the sink side.
/// LEMON runs one push-relabel computation with phases; this port
/// fixes node 0 and solves the 2(n-1) s-t / t-s max-flow problems
/// whose minimum is the global directed min cut — same answer,
/// more flow computations.
#[derive(Clone, Debug, Default)]
pub struct HaoOrlin {
    n: usize,
    arcs: Vec<CapacitatedArc>,
    value: f64,
    cut: Vec<bool>,
    tolerance: f64,
}
impl HaoOrlin {
    pub fn new(node_num: usize, arcs: Vec<CapacitatedArc>) -> Self {
        Self { n: node_num, arcs, tolerance: 1e-9, ..Self::default() }
    }
    pub fn set_tolerance(&mut self, tol: f64) { self.tolerance = tol; }
    pub fn tolerance(&self) -> f64 { self.tolerance }
    fn flow_cut(&self, s: usize, t: usize) -> (f64, Vec<bool>) {
        let mut dinic = Dinic::new(self.n);
        for a in &self.arcs {
            if a.source != a.target { dinic.add_arc(a.source, a.target, a.capacity); }
        }
        let value = dinic.max_flow(s, t);
        (value, dinic.reached(s))
    }
    /// Compute the global min cut. False for n < 2 or bad input.
    pub fn run(&mut self) -> bool {
        if self.n < 2 { return false; }
        if self.arcs.iter().any(|a| a.source >= self.n || a.target >= self.n
            || a.capacity < 0.0 || !a.capacity.is_finite()) { return false; }
        self.value = f64::INFINITY;
        self.cut = vec![false; self.n];
        for t in 1..self.n {
            // Cuts with 0 on the source side, and with 0 on the sink side.
            for (s, u) in [(0, t), (t, 0)] {
                let (value, side) = self.flow_cut(s, u);
                if value < self.value - self.tolerance {
                    self.value = value;
                    self.cut = side;
                }
            }
        }
        true
    }
    pub fn min_cut_value(&self) -> f64 { self.value }
    /// Source side of a minimum cut (`true` = source side).
    pub fn min_cut_map(&self) -> &[bool] { &self.cut }
    /// Capacity of the stored cut, recomputed from the arcs.
    pub fn cut_capacity(&self) -> f64 {
        self.arcs.iter()
            .filter(|a| self.cut.get(a.source) == Some(&true)
                && self.cut.get(a.target) == Some(&false))
            .map(|a| a.capacity).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a(s: usize, t: usize, c: f64) -> CapacitatedArc { CapacitatedArc::new(s, t, c) }
    #[test]
    fn directed_cycle_min_cut() {
        // Cycle 0->1 (5), 1->2 (1), 2->0 (5): cheapest cut isolates
        // {0,1} | {2} or {1} | rest with value 1.
        let mut ho = HaoOrlin::new(3, vec![a(0, 1, 5.0), a(1, 2, 1.0), a(2, 0, 5.0)]);
        assert!(ho.run());
        assert_eq!(ho.min_cut_value(), 1.0);
        assert!((ho.cut_capacity() - 1.0).abs() < 1e-9);
        assert!(ho.min_cut_map().iter().any(|&x| x));
        assert!(ho.min_cut_map().iter().any(|&x| !x));
    }
    #[test]
    fn two_clusters() {
        let arcs = vec![a(0, 1, 10.0), a(1, 0, 10.0), a(2, 3, 10.0),
                        a(3, 2, 10.0), a(1, 2, 2.0), a(3, 0, 7.0)];
        let mut ho = HaoOrlin::new(4, arcs);
        assert!(ho.run());
        assert_eq!(ho.min_cut_value(), 2.0);
    }
}

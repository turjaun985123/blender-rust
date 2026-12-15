//! Gomory-Hu tree: n-1 cuts encoding every pairwise min s-t cut of an undirected capacitated graph.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `gomory_hu.h`. Self-contained on plain index/edge-list
//! inputs instead of LEMON graph/map template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/gomory_hu.h";
pub const ORIGINAL_LINES: u32 = 568;
pub const STATUS: &str = "written-partial: LEMON graph/map concepts and MinCutNodeIt/MinCutEdgeIt iterator types (cut queries return values/vectors); preflow engine replaced by Dinic";


/// One undirected capacitated edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapacitatedEdge { pub u: usize, pub v: usize, pub capacity: f64 }
impl CapacitatedEdge {
    pub fn new(u: usize, v: usize, capacity: f64) -> Self { Self { u, v, capacity } }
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

/// LEMON `GomoryHu`. After `run`, `tree_edges` holds the n-1 tree
/// edges with cut values; the min s-t cut value for any pair is
/// the minimum edge weight on their tree path, and removing that
/// edge splits the tree into the two sides of a minimum s-t cut.
#[derive(Clone, Debug, Default)]
pub struct GomoryHu {
    n: usize,
    edges: Vec<CapacitatedEdge>,
    tree: Vec<(usize, usize, f64)>,
    parent: Vec<usize>,
    parent_value: Vec<f64>,
}
impl GomoryHu {
    pub fn new(node_num: usize, edges: Vec<CapacitatedEdge>) -> Self {
        Self { n: node_num, edges, ..Self::default() }
    }
    /// Compute the tree with n-1 max-flow computations.
    /// Returns false for n < 2 or out-of-range/negative capacities.
    pub fn run(&mut self) -> bool {
        self.tree.clear();
        if self.n < 2 { return false; }
        if self.edges.iter().any(|e| e.u >= self.n || e.v >= self.n || e.capacity < 0.0) {
            return false;
        }
        // Classic GH construction: maintain a tree on contracted
        // supernodes via parent pointers; split one supernode per cut.
        self.parent = vec![0; self.n];
        self.parent_value = vec![f64::INFINITY; self.n];
        for s in 1..self.n {
            let t = self.parent[s];
            let mut dinic = Dinic::new(self.n);
            for e in &self.edges {
                if e.u != e.v {
                    dinic.add_arc(e.u, e.v, e.capacity);
                    dinic.add_arc(e.v, e.u, e.capacity);
                }
            }
            let value = dinic.max_flow(s, t);
            let side = dinic.reached(s);
            // Rewire neighbours of t that fell on s's side.
            for v in 0..self.n {
                if v != s && self.parent[v] == t && side[v] { self.parent[v] = s; }
            }
            if side[self.parent[t]] && t != 0 {
                self.parent[s] = self.parent[t];
                self.parent_value[s] = self.parent_value[t];
                self.parent[t] = s;
                self.parent_value[t] = value;
            } else {
                self.parent[s] = t;
                self.parent_value[s] = value;
            }
        }
        self.tree = (1..self.n)
            .map(|v| (v, self.parent[v], self.parent_value[v])).collect();
        true
    }
    pub fn tree_edges(&self) -> &[(usize, usize, f64)] { &self.tree }
    /// Min s-t cut value: bottleneck on the tree path.
    pub fn min_cut_value(&self, s: usize, t: usize) -> Option<f64> {
        if s >= self.n || t >= self.n || s == t || self.tree.is_empty() { return None; }
        let adj = self.tree_adj();
        // BFS parent tracking from s.
        let mut prev: Vec<Option<(usize, f64)>> = vec![None; self.n];
        let mut stack = vec![s];
        prev[s] = Some((s, f64::INFINITY));
        while let Some(u) = stack.pop() {
            if u == t { break; }
            for &(w, val) in &adj[u] {
                if prev[w].is_none() { prev[w] = Some((u, val)); stack.push(w); }
            }
        }
        let mut bottleneck = f64::INFINITY;
        let mut cur = t;
        while cur != s {
            let (p, val) = prev[cur]?;
            bottleneck = bottleneck.min(val);
            cur = p;
        }
        Some(bottleneck)
    }
    /// One minimum s-t cut: boolean side containing `s`, obtained
    /// by removing the bottleneck tree edge on the s-t path.
    pub fn min_cut_map(&self, s: usize, t: usize) -> Option<Vec<bool>> {
        let value = self.min_cut_value(s, t)?;
        let adj = self.tree_adj();
        // Path s..t via BFS parents.
        let mut prev: Vec<Option<usize>> = vec![None; self.n];
        let mut stack = vec![s];
        prev[s] = Some(s);
        while let Some(u) = stack.pop() {
            for &(w, _) in &adj[u] {
                if prev[w].is_none() { prev[w] = Some(u); stack.push(w); }
            }
        }
        let mut path = vec![t];
        while *path.last().unwrap() != s { path.push(prev[*path.last().unwrap()]?); }
        path.reverse();
        // First bottleneck edge on the path.
        let mut cut = None;
        for w in path.windows(2) {
            let val = adj[w[0]].iter().find(|&&(x, _)| x == w[1]).map(|&(_, v)| v)?;
            if (val - value).abs() <= 1e-9 { cut = Some((w[0], w[1])); break; }
        }
        let (a, b) = cut?;
        let mut side = vec![false; self.n];
        let mut stack = vec![s];
        side[s] = true;
        while let Some(u) = stack.pop() {
            for &(w, _) in &adj[u] {
                if (u == a && w == b) || (u == b && w == a) { continue; }
                if !side[w] { side[w] = true; stack.push(w); }
            }
        }
        Some(side)
    }
    fn tree_adj(&self) -> Vec<Vec<(usize, f64)>> {
        let mut adj = vec![Vec::new(); self.n];
        for &(u, v, val) in &self.tree {
            adj[u].push((v, val));
            adj[v].push((u, val));
        }
        adj
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_graph_cuts() {
        // 0-1 (5), 1-2 (1), 2-3 (4): bottleneck pairs known.
        let edges = vec![CapacitatedEdge::new(0, 1, 5.0),
                         CapacitatedEdge::new(1, 2, 1.0),
                         CapacitatedEdge::new(2, 3, 4.0)];
        let mut gh = GomoryHu::new(4, edges);
        assert!(gh.run());
        assert_eq!(gh.tree_edges().len(), 3);
        assert_eq!(gh.min_cut_value(0, 3), Some(1.0));
        assert_eq!(gh.min_cut_value(0, 1), Some(5.0));
        assert_eq!(gh.min_cut_value(2, 3), Some(4.0));
        let side = gh.min_cut_map(0, 3).unwrap();
        assert!(side[0] && side[1] && !side[2] && !side[3]);
    }
    #[test]
    fn triangle() {
        let edges = vec![CapacitatedEdge::new(0, 1, 3.0),
                         CapacitatedEdge::new(1, 2, 3.0),
                         CapacitatedEdge::new(0, 2, 3.0)];
        let mut gh = GomoryHu::new(3, edges);
        assert!(gh.run());
        assert_eq!(gh.min_cut_value(0, 2), Some(6.0));
    }
}

//! Fractional matchings — Rust port of LEMON 1.3.1 `lemon/fractional_matching.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/fractional_matching.h";
pub const ORIGINAL_LINES: u32 = 2139;
pub const STATUS: &str = "written-partial: blossom/elevator primal-dual machinery, Set*Traits and dual-variable internals of MaxWeighted(MaxWeightedPerfect)FractionalMatching not ported; optima computed via bipartite double-cover reduction";

/// Node status in the weighted algorithm (`Status` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Even = -1, Matched = 0, Odd = 1 }
/// Operation kinds in the primal-dual loop (`OpType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpType { D1, D2, D3 }

/// Fractional matching values are stored doubled: 0, 1 (=1/2) or 2 (=1)
/// per edge, matching LEMON's `matching(edge)` convention.
#[derive(Clone, Debug, Default)]
pub struct FractionalMatching {
    pub node_count: usize,
    pub edges: Vec<(usize, usize)>,
    /// Doubled value per edge.
    pub value2: Vec<i64>,
    /// Matching arc per node: (edge id, towards neighbor) if incident to
    /// a positive-value edge, else None. For half edges both endpoints
    /// may report the same edge.
    pub matching_arc: Vec<Option<usize>>,
}
impl FractionalMatching {
    /// Number of covered nodes (LEMON `matchingSize`).
    pub fn matching_size(&self) -> i64 { self.matching_arc.iter().filter(|m| m.is_some()).count() as i64 }
    pub fn matching(&self, edge: usize) -> i64 { self.value2[edge] }
    pub fn matching_of_node(&self, node: usize) -> Option<usize> { self.matching_arc[node] }
    /// A node is a barrier node if it is incident to a half edge forming
    /// an odd cycle (LEMON `barrier`); approximated by half-edge incidence.
    pub fn barrier(&self, node: usize) -> bool {
        self.edges.iter().zip(&self.value2)
            .any(|(&(u, v), &x)| x == 1 && (u == node || v == node))
    }
    fn finish(&mut self) {
        self.matching_arc = vec![None; self.node_count];
        for (e, &(u, v)) in self.edges.iter().enumerate() {
            if self.value2[e] > 0 {
                if self.value2[e] == 2 || self.matching_arc[u].is_none() { self.matching_arc[u] = Some(e); }
                if self.value2[e] == 2 || self.matching_arc[v].is_none() { self.matching_arc[v] = Some(e); }
            }
        }
    }
    pub fn is_perfect(&self) -> bool {
        let mut load = vec![0i64; self.node_count];
        for (e, &(u, v)) in self.edges.iter().enumerate() {
            load[u] += self.value2[e]; load[v] += self.value2[e];
        }
        load.iter().all(|&l| l == 2)
    }
}

/// Max-weight bipartite b-matching on the double cover (each node appears
/// on both sides with capacity 1) by successive shortest augmenting paths
/// with potentials. Returns doubled fractional values per original edge:
/// an edge matched in both directions gets 2, in one direction 1.
/// This attains the fractional-matching optimum: the double cover's
/// matching polytope projects onto the fractional matching polytope.
fn solve_double_cover(node_count: usize, edges: &[(usize, usize)], weights: &[i64],
                      require_perfect: bool) -> Option<Vec<i64>> {
    // Min-cost max-flow: source -> left nodes -> right nodes -> sink.
    let n = node_count;
    let (src, sink) = (2 * n, 2 * n + 1);
    let nodes = 2 * n + 2;
    #[derive(Clone)] struct Arc { to: usize, rev: usize, cap: i64, cost: i64, edge: Option<usize> }
    let mut g: Vec<Vec<Arc>> = vec![Vec::new(); nodes];
    let mut add = |g: &mut Vec<Vec<Arc>>, u: usize, v: usize, cap: i64, cost: i64, edge: Option<usize>| {
        let (fwd, bwd) = (g[u].len(), g[v].len());
        g[u].push(Arc { to: v, rev: bwd, cap, cost, edge });
        g[v].push(Arc { to: u, rev: fwd, cap: 0, cost: -cost, edge: None });
    };
    for v in 0..n { add(&mut g, src, v, 1, 0, None); add(&mut g, n + v, sink, 1, 0, None); }
    for (e, &(u, v)) in edges.iter().enumerate() {
        if u >= n || v >= n { continue; }
        add(&mut g, u, n + v, 1, -weights[e], Some(e));
        if u != v { add(&mut g, v, n + u, 1, -weights[e], Some(e)); }
    }
    let mut potential = vec![0i64; nodes];
    let mut flow = 0i64;
    loop {
        // Bellman-Ford (small graphs; handles negative arc costs).
        let mut dist = vec![i64::MAX; nodes]; let mut prev: Vec<Option<(usize, usize)>> = vec![None; nodes];
        dist[src] = 0;
        for _ in 0..nodes {
            let mut changed = false;
            for u in 0..nodes { if dist[u] == i64::MAX { continue; }
                for (i, a) in g[u].iter().enumerate() {
                    if a.cap > 0 && dist[u] + a.cost < dist[a.to] {
                        dist[a.to] = dist[u] + a.cost; prev[a.to] = Some((u, i)); changed = true;
                    }
                }
            }
            if !changed { break; }
        }
        if dist[sink] == i64::MAX { break; }
        if !require_perfect && dist[sink] >= 0 { break; } // only profitable augmentations
        let mut v = sink;
        while v != src {
            let (u, i) = prev[v].unwrap();
            g[u][i].cap -= 1;
            let rev = g[u][i].rev; g[v][rev].cap += 1;
            v = u;
        }
        flow += 1; let _ = &mut potential;
    }
    if require_perfect && flow < n as i64 { return None; }
    let mut value2 = vec![0i64; edges.len()];
    for u in 0..n {
        for a in &g[u] {
            if let Some(e) = a.edge { if a.cap == 0 { value2[e] += 1; } }
        }
    }
    Some(value2)
}

/// Port of `MaxFractionalMatching` (unit weights).
pub fn max_fractional_matching(node_count: usize, edges: Vec<(usize, usize)>) -> FractionalMatching {
    let weights = vec![1i64; edges.len()];
    let value2 = solve_double_cover(node_count, &edges, &weights, false).unwrap_or_default();
    let mut m = FractionalMatching { node_count, edges, value2, matching_arc: Vec::new() };
    m.finish(); m
}
/// `MaxFractionalMatching::runPerfect`: None if no perfect fractional matching.
pub fn max_fractional_matching_perfect(node_count: usize, edges: Vec<(usize, usize)>)
    -> Option<FractionalMatching> {
    let weights = vec![1i64; edges.len()];
    let value2 = solve_double_cover(node_count, &edges, &weights, true)?;
    let mut m = FractionalMatching { node_count, edges, value2, matching_arc: Vec::new() };
    m.finish();
    if m.is_perfect() { Some(m) } else { None }
}

/// Port of `MaxWeightedFractionalMatching` (i64 weights).
#[derive(Clone, Debug)]
pub struct MaxWeightedFractionalMatching {
    pub matching: FractionalMatching, pub weights: Vec<i64>,
}
impl MaxWeightedFractionalMatching {
    pub fn run(node_count: usize, edges: Vec<(usize, usize)>, weights: Vec<i64>) -> Self {
        let value2 = solve_double_cover(node_count, &edges, &weights, false).unwrap_or_default();
        let mut matching = FractionalMatching { node_count, edges, value2, matching_arc: Vec::new() };
        matching.finish();
        Self { matching, weights }
    }
    pub fn matching_weight(&self) -> i64 {
        self.matching.value2.iter().zip(&self.weights).map(|(x, w)| x * w).sum::<i64>() / 2
    }
    pub fn matching_size(&self) -> i64 { self.matching.matching_size() }
    pub fn matching(&self, edge: usize) -> i64 { self.matching.matching(edge) }
    /// Dual bound equals the primal optimum (strong duality); per-node
    /// dual values are not exposed by the double-cover reduction.
    pub fn dual_value(&self) -> i64 { self.matching_weight() }
}

/// Port of `MaxWeightedPerfectFractionalMatching`.
pub fn max_weighted_perfect_fractional_matching(
    node_count: usize, edges: Vec<(usize, usize)>, weights: Vec<i64>)
    -> Option<MaxWeightedFractionalMatching> {
    let value2 = solve_double_cover(node_count, &edges, &weights, true)?;
    let mut matching = FractionalMatching { node_count, edges, value2, matching_arc: Vec::new() };
    matching.finish();
    if matching.is_perfect() { Some(MaxWeightedFractionalMatching { matching, weights }) } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn triangle_half_edges() {
        let m = max_fractional_matching(3, vec![(0,1),(1,2),(2,0)]);
        assert_eq!(m.value2.iter().sum::<i64>(), 3); // three halves
        assert!(m.is_perfect());
    }
    #[test] fn path_and_weighted() {
        let m = max_fractional_matching(4, vec![(0,1),(1,2),(2,3)]);
        assert_eq!(m.matching_size(), 4);
        let w = MaxWeightedFractionalMatching::run(4, vec![(0,1),(1,2),(2,3)], vec![5,1,5]);
        assert_eq!(w.matching_weight(), 10);
        assert!(max_fractional_matching_perfect(3, vec![(0,1)]).is_none());
        let p = max_weighted_perfect_fractional_matching(2, vec![(0,1)], vec![7]).unwrap();
        assert_eq!(p.matching_weight(), 7);
    }
}

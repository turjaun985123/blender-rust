//! Eulerian trail iterators — Rust port of LEMON 1.3.1 `lemon/euler.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/euler.h";
pub const ORIGINAL_LINES: u32 = 287;
pub const STATUS: &str = "written-partial: graph-type template/iterator-invalidation machinery replaced by precomputed Hierholzer trail over arc ids";

/// Hierholzer's algorithm on a directed arc list. Returns arc ids in
/// trail order, or `None` if the arcs with non-zero degree are not in one
/// weakly connected component or in/out degrees are unbalanced beyond an
/// Eulerian trail (at most one start with out-in=1 and one end with in-out=1).
pub fn euler_trail_directed(node_count: usize, arcs: &[(usize, usize)],
                            start: Option<usize>) -> Option<Vec<usize>> {
    let mut out_arcs: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    let mut balance = vec![0i64; node_count];
    for (i, &(u, v)) in arcs.iter().enumerate() {
        if u >= node_count || v >= node_count { return None; }
        out_arcs[u].push(i); balance[u] += 1; balance[v] -= 1;
    }
    let mut trail_start = start;
    let mut starts = 0; let mut ends = 0;
    for v in 0..node_count {
        match balance[v] { 1 => { starts += 1; if trail_start.is_none() { trail_start = Some(v); } }
                           -1 => ends += 1, 0 => {}, _ => return None }
    }
    if starts > 1 || ends > 1 || starts != ends { return None; }
    let s = trail_start.or_else(|| (0..node_count).find(|&v| !out_arcs[v].is_empty()))?;
    let mut used = vec![false; arcs.len()];
    let mut stack: Vec<(usize, Option<usize>)> = vec![(s, None)];
    let mut circuit: Vec<usize> = Vec::new();
    while let Some(&(v, via)) = stack.last() {
        match out_arcs[v].pop() {
            Some(a) => { if !used[a] { used[a] = true; stack.push((arcs[a].1, Some(a))); } }
            None => { stack.pop(); if let Some(a) = via { circuit.push(a); } }
        }
    }
    if circuit.len() != arcs.len() { return None; }
    circuit.reverse();
    Some(circuit)
}

/// Undirected variant: edges as endpoint pairs; returns (edge id, forward)
/// in trail order. Requires 0 or 2 odd-degree vertices.
pub fn euler_trail_undirected(node_count: usize, edges: &[(usize, usize)],
                              start: Option<usize>) -> Option<Vec<(usize, bool)>> {
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); node_count]; // (edge, other)
    let mut degree = vec![0usize; node_count];
    for (i, &(u, v)) in edges.iter().enumerate() {
        if u >= node_count || v >= node_count { return None; }
        adj[u].push((i, v)); if v != u { adj[v].push((i, u)); }
        degree[u] += 1; degree[v] += 1;
    }
    let odd: Vec<usize> = (0..node_count).filter(|&v| degree[v] % 2 == 1).collect();
    if odd.len() != 0 && odd.len() != 2 { return None; }
    let s = start.or_else(|| odd.first().copied())
        .or_else(|| (0..node_count).find(|&v| degree[v] > 0))?;
    let mut used = vec![false; edges.len()];
    let mut stack: Vec<(usize, Option<(usize, bool)>)> = vec![(s, None)];
    let mut circuit: Vec<(usize, bool)> = Vec::new();
    while let Some(&(v, via)) = stack.last() {
        let mut advanced = false;
        while let Some((e, w)) = adj[v].pop() {
            if !used[e] {
                used[e] = true;
                stack.push((w, Some((e, edges[e].0 == v))));
                advanced = true; break;
            }
        }
        if !advanced { stack.pop(); if let Some(x) = via { circuit.push(x); } }
    }
    if circuit.len() != edges.len() { return None; }
    circuit.reverse();
    Some(circuit)
}

/// Port of `lemon::DiEulerIt`: iterator over arcs of an Eulerian trail.
#[derive(Clone, Debug)]
pub struct DiEulerIt { trail: std::vec::IntoIter<usize>, current: Option<usize> }
impl DiEulerIt {
    pub fn new(node_count: usize, arcs: &[(usize, usize)], start: Option<usize>) -> Self {
        let trail = euler_trail_directed(node_count, arcs, start).unwrap_or_default();
        let mut it = trail.into_iter(); let current = it.next();
        Self { trail: it, current }
    }
    pub fn valid(&self) -> bool { self.current.is_some() }
    pub fn arc(&self) -> Option<usize> { self.current }
}
impl Iterator for DiEulerIt {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        let cur = self.current; self.current = self.trail.next(); cur
    }
}

/// Port of `lemon::EulerIt`: iterator over (edge, forward) of a trail.
#[derive(Clone, Debug)]
pub struct EulerIt { trail: std::vec::IntoIter<(usize, bool)>, current: Option<(usize, bool)> }
impl EulerIt {
    pub fn new(node_count: usize, edges: &[(usize, usize)], start: Option<usize>) -> Self {
        let trail = euler_trail_undirected(node_count, edges, start).unwrap_or_default();
        let mut it = trail.into_iter(); let current = it.next();
        Self { trail: it, current }
    }
    pub fn valid(&self) -> bool { self.current.is_some() }
    pub fn edge(&self) -> Option<usize> { self.current.map(|c| c.0) }
}
impl Iterator for EulerIt {
    type Item = (usize, bool);
    fn next(&mut self) -> Option<(usize, bool)> {
        let cur = self.current; self.current = self.trail.next(); cur
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn directed_circuit() {
        let arcs = vec![(0,1),(1,2),(2,0),(0,2),(2,1),(1,0)];
        let trail = euler_trail_directed(3, &arcs, Some(0)).unwrap();
        assert_eq!(trail.len(), 6);
        for w in trail.windows(2) { assert_eq!(arcs[w[0]].1, arcs[w[1]].0); }
        assert!(euler_trail_directed(3, &[(0,1),(0,1)], None).is_none());
    }
    #[test] fn undirected_trail() {
        let edges = vec![(0,1),(1,2),(2,0),(0,2)];
        let it: Vec<_> = EulerIt::new(3, &edges, None).collect();
        assert_eq!(it.len(), 4);
        assert!(euler_trail_undirected(4, &[(0,1),(2,3)], None).is_none());
    }
}

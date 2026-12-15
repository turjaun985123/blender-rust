//! Kruskal minimum spanning forest over a weighted edge list.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `kruskal.h`. Self-contained on plain index/edge-list
//! inputs instead of LEMON graph/map template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/kruskal.h";
pub const ORIGINAL_LINES: u32 = 324;
pub const STATUS: &str = "written";


/// One weighted undirected edge; endpoints are node indices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeightedEdge { pub u: usize, pub v: usize, pub weight: f64 }
impl WeightedEdge {
    pub fn new(u: usize, v: usize, weight: f64) -> Self { Self { u, v, weight } }
}

/// Disjoint-set union with path compression and union by rank
/// (the union-find LEMON's Kruskal drives internally).
#[derive(Clone, Debug)]
pub struct UnionFind { parent: Vec<usize>, rank: Vec<u8> }
impl UnionFind {
    pub fn new(n: usize) -> Self { Self { parent: (0..n).collect(), rank: vec![0; n] } }
    pub fn find(&mut self, mut x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root { root = self.parent[root]; }
        while self.parent[x] != root { let next = self.parent[x]; self.parent[x] = root; x = next; }
        root
    }
    /// Merge the sets of `a` and `b`; false if already united.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb { return false; }
        match self.rank[ra].cmp(&self.rank[rb]) {
            std::cmp::Ordering::Less => self.parent[ra] = rb,
            std::cmp::Ordering::Greater => self.parent[rb] = ra,
            std::cmp::Ordering::Equal => { self.parent[rb] = ra; self.rank[ra] += 1; }
        }
        true
    }
    pub fn connected(&mut self, a: usize, b: usize) -> bool { self.find(a) == self.find(b) }
}

/// Result of a Kruskal run: chosen edges (indices into the input,
/// in increasing weight order) and their total weight. For a
/// disconnected input this is a minimum spanning forest.
#[derive(Clone, Debug, Default)]
pub struct KruskalResult { pub edges: Vec<usize>, pub total_weight: f64 }
impl KruskalResult {
    pub fn is_spanning_tree(&self, node_num: usize) -> bool {
        node_num > 0 && self.edges.len() + 1 == node_num
    }
}

/// LEMON `kruskal(graph, weight_map, out)`: sort edges by weight,
/// keep each edge that joins two different components. Self-loops
/// and edges touching nodes `>= node_num` are ignored. Ties keep
/// input order (stable sort), matching a sequence input.
pub fn kruskal(node_num: usize, edges: &[WeightedEdge]) -> KruskalResult {
    let mut order: Vec<usize> = (0..edges.len())
        .filter(|&i| edges[i].u < node_num && edges[i].v < node_num && edges[i].u != edges[i].v)
        .collect();
    order.sort_by(|&a, &b| edges[a].weight.total_cmp(&edges[b].weight));
    let mut uf = UnionFind::new(node_num);
    let mut result = KruskalResult::default();
    for i in order {
        if uf.union(edges[i].u, edges[i].v) {
            result.total_weight += edges[i].weight;
            result.edges.push(i);
            if result.edges.len() + 1 >= node_num.max(1) { break; }
        }
    }
    result
}

/// Boolean membership map form of the output (LEMON's map-output
/// overload): `true` exactly on the forest edges.
pub fn kruskal_map(node_num: usize, edges: &[WeightedEdge]) -> Vec<bool> {
    let mut out = vec![false; edges.len()];
    for i in kruskal(node_num, edges).edges { out[i] = true; }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn e(u: usize, v: usize, w: f64) -> WeightedEdge { WeightedEdge::new(u, v, w) }
    #[test]
    fn picks_cheapest_spanning_tree() {
        let edges = [e(0, 1, 1.0), e(1, 2, 2.0), e(0, 2, 3.0), e(2, 3, 1.0), e(0, 3, 10.0)];
        let r = kruskal(4, &edges);
        assert_eq!(r.edges, vec![0, 3, 1]);
        assert_eq!(r.total_weight, 4.0);
        assert!(r.is_spanning_tree(4));
        assert_eq!(kruskal_map(4, &edges), vec![true, true, false, true, false]);
    }
    #[test]
    fn forest_for_disconnected_and_loops_ignored() {
        let edges = [e(0, 0, -5.0), e(0, 1, 1.0), e(2, 3, 1.0)];
        let r = kruskal(4, &edges);
        assert_eq!(r.edges.len(), 2);
        assert!(!r.is_spanning_tree(4));
    }
}

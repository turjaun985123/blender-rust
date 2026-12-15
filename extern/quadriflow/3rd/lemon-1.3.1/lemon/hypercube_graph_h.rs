//! Hypercube graph Q_d: nodes are d-bit strings, edges flip one bit.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `hypercube_graph.h`. Self-contained: node/edge handles are
//! plain indices instead of LEMON's template extender/notifier/maps.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/hypercube_graph.h";
pub const ORIGINAL_LINES: u32 = 459;
pub const STATUS: &str = "written-partial: GraphExtender notifiers, item maps and iterator invalidation semantics";


#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Node(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Edge(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Arc(pub usize);

/// Dimension-`d` hypercube: `2^d` nodes, `d*2^(d-1)` edges.
/// Edge id = `bit * 2^(d-1) + rank`, where rank enumerates, in
/// increasing order, the nodes with that bit clear.
#[derive(Clone, Debug, Default)]
pub struct HypercubeGraph { dim: usize }
impl HypercubeGraph {
    pub fn new(dim: usize) -> Self { Self { dim } }
    pub fn resize(&mut self, dim: usize) { self.dim = dim; }
    pub fn dimension(&self) -> usize { self.dim }
    pub fn node_num(&self) -> usize { 1usize << self.dim }
    pub fn edge_num(&self) -> usize {
        if self.dim == 0 { 0 } else { self.dim * (1usize << (self.dim - 1)) }
    }
    pub fn arc_num(&self) -> usize { 2 * self.edge_num() }
    pub fn max_node_id(&self) -> i64 { self.node_num() as i64 - 1 }
    pub fn max_edge_id(&self) -> i64 { self.edge_num() as i64 - 1 }
    pub fn max_arc_id(&self) -> i64 { self.arc_num() as i64 - 1 }
    pub fn valid(&self, v: Node) -> bool { v.0 < self.node_num() }
    pub fn node_from_id(&self, id: usize) -> Option<Node> { (id < self.node_num()).then_some(Node(id)) }
    pub fn edge_from_id(&self, id: usize) -> Option<Edge> { (id < self.edge_num()).then_some(Edge(id)) }
    pub fn arc_from_id(&self, id: usize) -> Option<Arc> { (id < self.arc_num()).then_some(Arc(id)) }
    /// Coordinate `bit` of `v` (LEMON `projection`).
    pub fn projection(&self, v: Node, bit: usize) -> bool { (v.0 >> bit) & 1 == 1 }
    /// Node reached by flipping coordinate `bit`.
    pub fn neighbour(&self, v: Node, bit: usize) -> Option<Node> {
        (bit < self.dim && self.valid(v)).then_some(Node(v.0 ^ (1 << bit)))
    }
    fn rank_without_bit(&self, v: usize, bit: usize) -> usize {
        // Drop bit `bit`: high part shifts down over the cleared slot.
        (v & ((1 << bit) - 1)) | ((v >> (bit + 1)) << bit)
    }
    fn insert_zero_bit(&self, rank: usize, bit: usize) -> usize {
        (rank & ((1 << bit) - 1)) | ((rank >> bit) << (bit + 1))
    }
    pub fn edge(&self, a: Node, b: Node) -> Option<Edge> {
        if !self.valid(a) || !self.valid(b) { return None; }
        let diff = a.0 ^ b.0;
        if diff == 0 || diff & (diff - 1) != 0 { return None; }
        let bit = diff.trailing_zeros() as usize;
        let low = a.0.min(b.0); // the endpoint with the bit clear
        Some(Edge(bit * (1usize << (self.dim - 1)) + self.rank_without_bit(low, bit)))
    }
    pub fn find_edge(&self, a: Node, b: Node) -> Option<Edge> { self.edge(a, b) }
    pub fn u(&self, e: Edge) -> Node { Node(self.endpoints(e).0) }
    pub fn v(&self, e: Edge) -> Node { Node(self.endpoints(e).1) }
    fn endpoints(&self, e: Edge) -> (usize, usize) {
        if self.dim == 0 { return (0, 0); }
        let per = 1usize << (self.dim - 1);
        let (bit, rank) = (e.0 / per, e.0 % per);
        let low = self.insert_zero_bit(rank, bit);
        (low, low | (1 << bit))
    }
    /// Which coordinate edge `e` flips.
    pub fn index(&self, e: Edge) -> usize {
        if self.dim == 0 { 0 } else { e.0 / (1usize << (self.dim - 1)) }
    }
    pub fn direct(&self, e: Edge, forward: bool) -> Arc { Arc(2 * e.0 + usize::from(!forward)) }
    pub fn direction(&self, a: Arc) -> bool { a.0 % 2 == 0 }
    pub fn source(&self, a: Arc) -> Node {
        if self.direction(a) { self.u(Edge(a.0 / 2)) } else { self.v(Edge(a.0 / 2)) }
    }
    pub fn target(&self, a: Arc) -> Node {
        if self.direction(a) { self.v(Edge(a.0 / 2)) } else { self.u(Edge(a.0 / 2)) }
    }
    pub fn find_arc(&self, a: Node, b: Node) -> Option<Arc> {
        self.edge(a, b).map(|e| self.direct(e, self.u(e) == a))
    }
    pub fn nodes(&self) -> Vec<Node> { (0..self.node_num()).map(Node).collect() }
    pub fn edges(&self) -> Vec<Edge> { (0..self.edge_num()).map(Edge).collect() }
    pub fn arcs(&self) -> Vec<Arc> { (0..self.arc_num()).map(Arc).collect() }
    pub fn neighbours(&self, v: Node) -> Vec<Node> {
        (0..self.dim).filter_map(|b| self.neighbour(v, b)).collect()
    }
    pub fn inc_edges(&self, v: Node) -> Vec<Edge> {
        self.neighbours(v).into_iter().filter_map(|w| self.edge(v, w)).collect()
    }
    pub fn out_arcs(&self, v: Node) -> Vec<Arc> {
        self.neighbours(v).into_iter().filter_map(|w| self.find_arc(v, w)).collect()
    }
    pub fn in_arcs(&self, v: Node) -> Vec<Arc> {
        self.neighbours(v).into_iter().filter_map(|w| self.find_arc(w, v)).collect()
    }
    /// Hamming distance (graph distance in Q_d).
    pub fn distance(&self, a: Node, b: Node) -> usize { (a.0 ^ b.0).count_ones() as usize }
}

/// Map folding a value over coordinates (LEMON `HyperMap`): entry for
/// node `v` combines the per-coordinate values of its set bits with
/// `combine`, starting from `identity`.
pub fn hyper_map<T: Clone>(
    g: &HypercubeGraph,
    coord_values: &[T],
    identity: T,
    combine: impl Fn(T, &T) -> T,
) -> Vec<T> {
    g.nodes().iter().map(|&v| {
        let mut acc = identity.clone();
        for bit in 0..g.dimension().min(coord_values.len()) {
            if g.projection(v, bit) { acc = combine(acc, &coord_values[bit]); }
        }
        acc
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() {
        let g = HypercubeGraph::new(4);
        assert_eq!((g.node_num(), g.edge_num()), (16, 32));
        assert!(g.nodes().iter().all(|&v| g.neighbours(v).len() == 4));
    }
    #[test]
    fn edge_ids_bijective() {
        let g = HypercubeGraph::new(5);
        for e in g.edges() {
            assert_eq!(g.edge(g.u(e), g.v(e)), Some(e));
            assert_eq!(g.distance(g.u(e), g.v(e)), 1);
        }
        assert_eq!(g.edge(Node(0), Node(3)), None);
        assert_eq!(hyper_map(&g, &[1, 2, 4, 8, 16], 0, |a, b| a + b)[31], 31);
    }
}

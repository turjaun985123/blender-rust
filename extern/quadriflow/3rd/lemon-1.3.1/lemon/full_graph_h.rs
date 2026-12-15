//! Complete (full) digraph, graph and bipartite graph: every possible arc/edge exists implicitly, ids are computed arithmetically.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `full_graph.h`. Self-contained: node/edge handles are
//! plain indices instead of LEMON's template extender/notifier/maps.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/full_graph.h";
pub const ORIGINAL_LINES: u32 = 1082;
pub const STATUS: &str = "written-partial: GraphExtender/DigraphExtender/BpGraphExtender notifiers, item maps and iterator invalidation semantics";


/// Node handle (index) shared by the three full graph types.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Node(pub usize);
/// Directed arc handle.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Arc(pub usize);
/// Undirected edge handle.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Edge(pub usize);

/// Digraph containing all `n*n` arcs, loops included (LEMON `FullDigraph`).
#[derive(Clone, Debug, Default)]
pub struct FullDigraph { n: usize }
impl FullDigraph {
    pub fn new(n: usize) -> Self { Self { n } }
    pub fn resize(&mut self, n: usize) { self.n = n; }
    pub fn clear(&mut self) { self.n = 0; }
    pub fn node_num(&self) -> usize { self.n }
    pub fn arc_num(&self) -> usize { self.n * self.n }
    pub fn max_node_id(&self) -> i64 { self.n as i64 - 1 }
    pub fn max_arc_id(&self) -> i64 { self.arc_num() as i64 - 1 }
    pub fn valid(&self, v: Node) -> bool { v.0 < self.n }
    pub fn id(&self, v: Node) -> usize { v.0 }
    pub fn node_from_id(&self, id: usize) -> Option<Node> { (id < self.n).then_some(Node(id)) }
    pub fn arc_id(&self, a: Arc) -> usize { a.0 }
    pub fn arc_from_id(&self, id: usize) -> Option<Arc> { (id < self.arc_num()).then_some(Arc(id)) }
    /// Arc `u -> v`; loops allowed, so this always succeeds for valid nodes.
    pub fn arc(&self, u: Node, v: Node) -> Option<Arc> {
        (self.valid(u) && self.valid(v)).then_some(Arc(u.0 * self.n + v.0))
    }
    pub fn find_arc(&self, u: Node, v: Node) -> Option<Arc> { self.arc(u, v) }
    pub fn source(&self, a: Arc) -> Node { Node(if self.n == 0 { 0 } else { a.0 / self.n }) }
    pub fn target(&self, a: Arc) -> Node { Node(if self.n == 0 { 0 } else { a.0 % self.n }) }
    pub fn nodes(&self) -> Vec<Node> { (0..self.n).map(Node).collect() }
    pub fn arcs(&self) -> Vec<Arc> { (0..self.arc_num()).map(Arc).collect() }
    pub fn out_arcs(&self, u: Node) -> Vec<Arc> {
        if self.valid(u) { (0..self.n).map(|v| Arc(u.0 * self.n + v)).collect() } else { Vec::new() }
    }
    pub fn in_arcs(&self, v: Node) -> Vec<Arc> {
        if self.valid(v) { (0..self.n).map(|u| Arc(u * self.n + v.0)).collect() } else { Vec::new() }
    }
}

/// Undirected complete graph on `n` nodes, no loops (LEMON `FullGraph`).
/// Edge ids enumerate pairs `u < v` row by row; arc `2*e` is `u->v`,
/// arc `2*e+1` is `v->u`.
#[derive(Clone, Debug, Default)]
pub struct FullGraph { n: usize }
impl FullGraph {
    pub fn new(n: usize) -> Self { Self { n } }
    pub fn resize(&mut self, n: usize) { self.n = n; }
    pub fn clear(&mut self) { self.n = 0; }
    pub fn node_num(&self) -> usize { self.n }
    pub fn edge_num(&self) -> usize { if self.n < 2 { 0 } else { self.n * (self.n - 1) / 2 } }
    pub fn arc_num(&self) -> usize { 2 * self.edge_num() }
    pub fn max_node_id(&self) -> i64 { self.n as i64 - 1 }
    pub fn max_edge_id(&self) -> i64 { self.edge_num() as i64 - 1 }
    pub fn max_arc_id(&self) -> i64 { self.arc_num() as i64 - 1 }
    pub fn valid(&self, v: Node) -> bool { v.0 < self.n }
    pub fn node_from_id(&self, id: usize) -> Option<Node> { (id < self.n).then_some(Node(id)) }
    pub fn edge_from_id(&self, id: usize) -> Option<Edge> { (id < self.edge_num()).then_some(Edge(id)) }
    pub fn arc_from_id(&self, id: usize) -> Option<Arc> { (id < self.arc_num()).then_some(Arc(id)) }
    pub fn edge(&self, u: Node, v: Node) -> Option<Edge> {
        if !self.valid(u) || !self.valid(v) || u == v { return None; }
        let (a, b) = if u.0 < v.0 { (u.0, v.0) } else { (v.0, u.0) };
        // Pairs before row a: a*n - a*(a+1)/2; offset inside row: b-a-1.
        Some(Edge(a * self.n - a * (a + 1) / 2 + (b - a - 1)))
    }
    pub fn find_edge(&self, u: Node, v: Node) -> Option<Edge> { self.edge(u, v) }
    pub fn u(&self, e: Edge) -> Node { Node(self.endpoints(e).0) }
    pub fn v(&self, e: Edge) -> Node { Node(self.endpoints(e).1) }
    fn endpoints(&self, e: Edge) -> (usize, usize) {
        let mut rest = e.0;
        for a in 0..self.n {
            let row = self.n.saturating_sub(a + 1);
            if rest < row { return (a, a + 1 + rest); }
            rest -= row;
        }
        (0, 0)
    }
    /// Directed view of `e`: `forward` selects u->v, else v->u.
    pub fn direct(&self, e: Edge, forward: bool) -> Arc { Arc(2 * e.0 + usize::from(!forward)) }
    pub fn direction(&self, a: Arc) -> bool { a.0 % 2 == 0 }
    pub fn source(&self, a: Arc) -> Node {
        let (u, v) = self.endpoints(Edge(a.0 / 2));
        Node(if self.direction(a) { u } else { v })
    }
    pub fn target(&self, a: Arc) -> Node {
        let (u, v) = self.endpoints(Edge(a.0 / 2));
        Node(if self.direction(a) { v } else { u })
    }
    pub fn find_arc(&self, u: Node, v: Node) -> Option<Arc> {
        self.edge(u, v).map(|e| self.direct(e, u.0 < v.0))
    }
    pub fn nodes(&self) -> Vec<Node> { (0..self.n).map(Node).collect() }
    pub fn edges(&self) -> Vec<Edge> { (0..self.edge_num()).map(Edge).collect() }
    pub fn arcs(&self) -> Vec<Arc> { (0..self.arc_num()).map(Arc).collect() }
    pub fn inc_edges(&self, v: Node) -> Vec<Edge> {
        self.nodes().into_iter().filter(|&w| w != v).filter_map(|w| self.edge(v, w)).collect()
    }
    pub fn out_arcs(&self, v: Node) -> Vec<Arc> {
        self.nodes().into_iter().filter(|&w| w != v).filter_map(|w| self.find_arc(v, w)).collect()
    }
    pub fn in_arcs(&self, v: Node) -> Vec<Arc> {
        self.nodes().into_iter().filter(|&w| w != v).filter_map(|w| self.find_arc(w, v)).collect()
    }
}

/// Complete bipartite graph (LEMON `FullBpGraph`). Red nodes are
/// `0..red`, blue nodes `red..red+blue` in the shared node numbering.
#[derive(Clone, Debug, Default)]
pub struct FullBpGraph { red: usize, blue: usize }
impl FullBpGraph {
    pub fn new(red: usize, blue: usize) -> Self { Self { red, blue } }
    pub fn resize(&mut self, red: usize, blue: usize) { self.red = red; self.blue = blue; }
    pub fn clear(&mut self) { self.red = 0; self.blue = 0; }
    pub fn red_num(&self) -> usize { self.red }
    pub fn blue_num(&self) -> usize { self.blue }
    pub fn node_num(&self) -> usize { self.red + self.blue }
    pub fn edge_num(&self) -> usize { self.red * self.blue }
    pub fn arc_num(&self) -> usize { 2 * self.edge_num() }
    pub fn max_red_id(&self) -> i64 { self.red as i64 - 1 }
    pub fn max_blue_id(&self) -> i64 { self.blue as i64 - 1 }
    pub fn red_node(&self, i: usize) -> Option<Node> { (i < self.red).then_some(Node(i)) }
    pub fn blue_node(&self, i: usize) -> Option<Node> {
        (i < self.blue).then_some(Node(self.red + i))
    }
    pub fn red(&self, v: Node) -> bool { v.0 < self.red }
    pub fn blue(&self, v: Node) -> bool { v.0 >= self.red && v.0 < self.node_num() }
    pub fn valid(&self, v: Node) -> bool { v.0 < self.node_num() }
    pub fn edge(&self, u: Node, v: Node) -> Option<Edge> {
        let (r, b) = if self.red(u) && self.blue(v) { (u.0, v.0 - self.red) }
            else if self.blue(u) && self.red(v) { (v.0, u.0 - self.red) }
            else { return None; };
        Some(Edge(r * self.blue + b))
    }
    pub fn find_edge(&self, u: Node, v: Node) -> Option<Edge> { self.edge(u, v) }
    pub fn u(&self, e: Edge) -> Node { Node(if self.blue == 0 { 0 } else { e.0 / self.blue }) }
    pub fn v(&self, e: Edge) -> Node {
        Node(self.red + if self.blue == 0 { 0 } else { e.0 % self.blue })
    }
    pub fn direct(&self, e: Edge, forward: bool) -> Arc { Arc(2 * e.0 + usize::from(!forward)) }
    pub fn direction(&self, a: Arc) -> bool { a.0 % 2 == 0 }
    pub fn source(&self, a: Arc) -> Node {
        if self.direction(a) { self.u(Edge(a.0 / 2)) } else { self.v(Edge(a.0 / 2)) }
    }
    pub fn target(&self, a: Arc) -> Node {
        if self.direction(a) { self.v(Edge(a.0 / 2)) } else { self.u(Edge(a.0 / 2)) }
    }
    pub fn find_arc(&self, u: Node, v: Node) -> Option<Arc> {
        self.edge(u, v).map(|e| self.direct(e, self.red(u)))
    }
    pub fn nodes(&self) -> Vec<Node> { (0..self.node_num()).map(Node).collect() }
    pub fn red_nodes(&self) -> Vec<Node> { (0..self.red).map(Node).collect() }
    pub fn blue_nodes(&self) -> Vec<Node> { (0..self.blue).map(|i| Node(self.red + i)).collect() }
    pub fn edges(&self) -> Vec<Edge> { (0..self.edge_num()).map(Edge).collect() }
    pub fn arcs(&self) -> Vec<Arc> { (0..self.arc_num()).map(Arc).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digraph_ids_round_trip() {
        let g = FullDigraph::new(4);
        assert_eq!(g.arc_num(), 16);
        let a = g.arc(Node(2), Node(3)).unwrap();
        assert_eq!((g.source(a), g.target(a)), (Node(2), Node(3)));
        assert_eq!(g.out_arcs(Node(1)).len(), 4);
    }
    #[test]
    fn graph_edge_ids_are_bijective() {
        let g = FullGraph::new(6);
        assert_eq!(g.edge_num(), 15);
        for e in g.edges() {
            assert_eq!(g.edge(g.u(e), g.v(e)), Some(e));
            assert!(g.u(e).0 < g.v(e).0);
        }
        assert_eq!(g.edge(Node(1), Node(1)), None);
        let a = g.find_arc(Node(4), Node(1)).unwrap();
        assert_eq!((g.source(a), g.target(a)), (Node(4), Node(1)));
    }
    #[test]
    fn bipartite_edges_only_cross() {
        let g = FullBpGraph::new(2, 3);
        assert_eq!(g.edge_num(), 6);
        assert_eq!(g.edge(Node(0), Node(1)), None);
        let e = g.edge(Node(4), Node(1)).unwrap();
        assert_eq!((g.u(e), g.v(e)), (Node(1), Node(4)));
    }
}

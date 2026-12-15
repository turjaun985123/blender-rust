//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/adaptors.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Digraph/graph adaptors over plain index inputs: ReverseDigraph,
//! SubDigraph/SubGraph (node/arc/edge filters), Undirector, Orienter,
//! ResidualDigraph, SplitNodes, combined maps. Id schemes follow the
//! original (e.g. SplitNodes node id = 2*orig + (out ? 1 : 0)).
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/adaptors.h";
pub const ORIGINAL_LINES: u32 = 3638;
pub const STATUS: &str = "written-partial: adaptor/extender CRTP template machinery, notifier-backed NodeMap/ArcMap/EdgeMap types and wizard free functions replaced by concrete structs over plain lists and dense Vec maps";
/// Plain digraph an adaptor wraps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Digraph {
    pub node_count: usize,
    pub arcs: Vec<(usize, usize)>,
}
impl Digraph {
    pub fn new(node_count: usize, arcs: Vec<(usize, usize)>) -> Self {
        Self { node_count, arcs }
    }
    pub fn source(&self, arc: usize) -> usize { self.arcs[arc].0 }
    pub fn target(&self, arc: usize) -> usize { self.arcs[arc].1 }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs.iter().enumerate()
            .filter(|(_, a)| a.0 == node).map(|(i, _)| i).collect()
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs.iter().enumerate()
            .filter(|(_, a)| a.1 == node).map(|(i, _)| i).collect()
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.arcs.iter().position(|&a| a == (u, v))
    }
}
/// Plain undirected graph an adaptor wraps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Graph {
    pub node_count: usize,
    pub edges: Vec<(usize, usize)>,
}
impl Graph {
    pub fn new(node_count: usize, edges: Vec<(usize, usize)>) -> Self {
        Self { node_count, edges }
    }
    pub fn u(&self, edge: usize) -> usize { self.edges[edge].0 }
    pub fn v(&self, edge: usize) -> usize { self.edges[edge].1 }
    pub fn inc_edges(&self, node: usize) -> Vec<usize> {
        self.edges.iter().enumerate()
            .filter(|(_, e)| e.0 == node || e.1 == node).map(|(i, _)| i).collect()
    }
    pub fn find_edge(&self, u: usize, v: usize) -> Option<usize> {
        self.edges.iter().position(|&e| e == (u, v) || e == (v, u))
    }
}
/// Constant-true filter map (`const_true_map`).
pub fn const_true_map(len: usize) -> Vec<bool> { vec![true; len] }

/// `ReverseDigraph`: every arc flipped, ids unchanged.
#[derive(Debug, Clone)]
pub struct ReverseDigraph { pub digraph: Digraph }
impl ReverseDigraph {
    pub fn new(digraph: Digraph) -> Self { Self { digraph } }
    pub fn node_num(&self) -> usize { self.digraph.node_count }
    pub fn arc_num(&self) -> usize { self.digraph.arcs.len() }
    pub fn max_node_id(&self) -> i32 { self.digraph.node_count as i32 - 1 }
    pub fn max_arc_id(&self) -> i32 { self.digraph.arcs.len() as i32 - 1 }
    pub fn source(&self, arc: usize) -> usize { self.digraph.target(arc) }
    pub fn target(&self, arc: usize) -> usize { self.digraph.source(arc) }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> { self.digraph.in_arcs(node) }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> { self.digraph.out_arcs(node) }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.digraph.find_arc(v, u)
    }
    /// Materialise as a plain digraph.
    pub fn to_digraph(&self) -> Digraph {
        Digraph::new(self.digraph.node_count,
                     self.digraph.arcs.iter().map(|&(u, v)| (v, u)).collect())
    }
}
pub fn reverse_digraph(digraph: Digraph) -> ReverseDigraph { ReverseDigraph::new(digraph) }

/// `SubDigraph`: node and arc filters over a digraph. An arc is live
/// iff its filter is on and both endpoints are enabled.
#[derive(Debug, Clone)]
pub struct SubDigraph {
    pub digraph: Digraph,
    pub node_filter: Vec<bool>,
    pub arc_filter: Vec<bool>,
}
impl SubDigraph {
    pub fn new(digraph: Digraph, node_filter: Vec<bool>, arc_filter: Vec<bool>) -> Self {
        Self { digraph, node_filter, arc_filter }
    }
    pub fn filter_nodes(digraph: Digraph, node_filter: Vec<bool>) -> Self {
        let n = digraph.arcs.len();
        Self::new(digraph, node_filter, const_true_map(n))
    }
    pub fn filter_arcs(digraph: Digraph, arc_filter: Vec<bool>) -> Self {
        let n = digraph.node_count;
        Self::new(digraph, const_true_map(n), arc_filter)
    }
    pub fn status_node(&self, node: usize) -> bool { self.node_filter[node] }
    pub fn status_arc(&self, arc: usize) -> bool {
        let (u, v) = self.digraph.arcs[arc];
        self.arc_filter[arc] && self.node_filter[u] && self.node_filter[v]
    }
    pub fn enable_node(&mut self, node: usize) { self.node_filter[node] = true; }
    pub fn disable_node(&mut self, node: usize) { self.node_filter[node] = false; }
    pub fn enable_arc(&mut self, arc: usize) { self.arc_filter[arc] = true; }
    pub fn disable_arc(&mut self, arc: usize) { self.arc_filter[arc] = false; }
    pub fn nodes(&self) -> Vec<usize> {
        (0..self.digraph.node_count).filter(|&n| self.node_filter[n]).collect()
    }
    pub fn arcs(&self) -> Vec<usize> {
        (0..self.digraph.arcs.len()).filter(|&a| self.status_arc(a)).collect()
    }
    pub fn node_num(&self) -> usize { self.nodes().len() }
    pub fn arc_num(&self) -> usize { self.arcs().len() }
    pub fn source(&self, arc: usize) -> usize { self.digraph.source(arc) }
    pub fn target(&self, arc: usize) -> usize { self.digraph.target(arc) }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        if !self.node_filter[node] { return Vec::new(); }
        self.digraph.out_arcs(node).into_iter()
            .filter(|&a| self.status_arc(a)).collect()
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        if !self.node_filter[node] { return Vec::new(); }
        self.digraph.in_arcs(node).into_iter()
            .filter(|&a| self.status_arc(a)).collect()
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.digraph.find_arc(u, v).filter(|&a| self.status_arc(a))
    }
}
pub fn sub_digraph(d: Digraph, nf: Vec<bool>, af: Vec<bool>) -> SubDigraph {
    SubDigraph::new(d, nf, af)
}
/// `SubGraph`: node and edge filters over a graph.
#[derive(Debug, Clone)]
pub struct SubGraph {
    pub graph: Graph,
    pub node_filter: Vec<bool>,
    pub edge_filter: Vec<bool>,
}
impl SubGraph {
    pub fn new(graph: Graph, node_filter: Vec<bool>, edge_filter: Vec<bool>) -> Self {
        Self { graph, node_filter, edge_filter }
    }
    pub fn filter_nodes(graph: Graph, node_filter: Vec<bool>) -> Self {
        let n = graph.edges.len();
        Self::new(graph, node_filter, const_true_map(n))
    }
    pub fn filter_edges(graph: Graph, edge_filter: Vec<bool>) -> Self {
        let n = graph.node_count;
        Self::new(graph, const_true_map(n), edge_filter)
    }
    pub fn status_node(&self, node: usize) -> bool { self.node_filter[node] }
    pub fn status_edge(&self, edge: usize) -> bool {
        let (u, v) = self.graph.edges[edge];
        self.edge_filter[edge] && self.node_filter[u] && self.node_filter[v]
    }
    pub fn enable_node(&mut self, node: usize) { self.node_filter[node] = true; }
    pub fn disable_node(&mut self, node: usize) { self.node_filter[node] = false; }
    pub fn enable_edge(&mut self, edge: usize) { self.edge_filter[edge] = true; }
    pub fn disable_edge(&mut self, edge: usize) { self.edge_filter[edge] = false; }
    pub fn nodes(&self) -> Vec<usize> {
        (0..self.graph.node_count).filter(|&n| self.node_filter[n]).collect()
    }
    pub fn edges(&self) -> Vec<usize> {
        (0..self.graph.edges.len()).filter(|&e| self.status_edge(e)).collect()
    }
    pub fn node_num(&self) -> usize { self.nodes().len() }
    pub fn edge_num(&self) -> usize { self.edges().len() }
    pub fn u(&self, edge: usize) -> usize { self.graph.u(edge) }
    pub fn v(&self, edge: usize) -> usize { self.graph.v(edge) }
    pub fn inc_edges(&self, node: usize) -> Vec<usize> {
        if !self.node_filter[node] { return Vec::new(); }
        self.graph.inc_edges(node).into_iter()
            .filter(|&e| self.status_edge(e)).collect()
    }
    pub fn find_edge(&self, u: usize, v: usize) -> Option<usize> {
        self.graph.find_edge(u, v).filter(|&e| self.status_edge(e))
    }
}
pub fn sub_graph(g: Graph, nf: Vec<bool>, ef: Vec<bool>) -> SubGraph {
    SubGraph::new(g, nf, ef)
}
/// `Undirector`: graph seen as digraph, arc 2e = u->v, 2e+1 = v->u.
#[derive(Debug, Clone)]
pub struct Undirector { pub graph: Graph }
impl Undirector {
    pub fn new(graph: Graph) -> Self { Self { graph } }
    pub fn node_num(&self) -> usize { self.graph.node_count }
    pub fn arc_num(&self) -> usize { self.graph.edges.len() * 2 }
    pub fn max_arc_id(&self) -> i32 { self.arc_num() as i32 - 1 }
    pub fn source(&self, arc: usize) -> usize {
        let (u, v) = self.graph.edges[arc / 2];
        if arc % 2 == 0 { u } else { v }
    }
    pub fn target(&self, arc: usize) -> usize {
        let (u, v) = self.graph.edges[arc / 2];
        if arc % 2 == 0 { v } else { u }
    }
    pub fn direct(&self, edge: usize, node: usize) -> usize {
        if self.graph.u(edge) == node { edge * 2 } else { edge * 2 + 1 }
    }
    pub fn opposite_arc(&self, arc: usize) -> usize { arc ^ 1 }
    pub fn direction(&self, arc: usize) -> bool { arc % 2 == 0 }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        (0..self.arc_num()).filter(|&a| self.source(a) == node).collect()
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        (0..self.arc_num()).filter(|&a| self.target(a) == node).collect()
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.graph.find_edge(u, v).map(|e| self.direct(e, u))
    }
    /// Combined arc map: value of an arc from the underlying edge map.
    pub fn combined_arc_map<V: Clone>(&self, edge_map: &[V]) -> Vec<V> {
        (0..self.arc_num()).map(|a| edge_map[a / 2].clone()).collect()
    }
    pub fn to_digraph(&self) -> Digraph {
        Digraph::new(self.graph.node_count,
                     (0..self.arc_num()).map(|a| (self.source(a), self.target(a))).collect())
    }
}
pub fn undirector(graph: Graph) -> Undirector { Undirector::new(graph) }
/// `Orienter`: graph oriented by a direction map (true = u->v).
#[derive(Debug, Clone)]
pub struct Orienter {
    pub graph: Graph,
    pub direction_map: Vec<bool>,
}
impl Orienter {
    pub fn new(graph: Graph, direction_map: Vec<bool>) -> Self {
        Self { graph, direction_map }
    }
    pub fn node_num(&self) -> usize { self.graph.node_count }
    pub fn arc_num(&self) -> usize { self.graph.edges.len() }
    pub fn source(&self, arc: usize) -> usize {
        let (u, v) = self.graph.edges[arc];
        if self.direction_map[arc] { u } else { v }
    }
    pub fn target(&self, arc: usize) -> usize {
        let (u, v) = self.graph.edges[arc];
        if self.direction_map[arc] { v } else { u }
    }
    pub fn direction(&self, arc: usize) -> bool { self.direction_map[arc] }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        (0..self.arc_num()).filter(|&a| self.source(a) == node).collect()
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        (0..self.arc_num()).filter(|&a| self.target(a) == node).collect()
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        (0..self.arc_num()).find(|&a| self.source(a) == u && self.target(a) == v)
    }
    pub fn to_digraph(&self) -> Digraph {
        Digraph::new(self.graph.node_count,
                     (0..self.arc_num()).map(|a| (self.source(a), self.target(a))).collect())
    }
}
pub fn orienter(graph: Graph, direction_map: Vec<bool>) -> Orienter {
    Orienter::new(graph, direction_map)
}
/// Residual arc filters: forward arc live while capacity remains,
/// backward arc live while flow can be cancelled.
pub fn res_forward_filter(capacity: &[f64], flow: &[f64]) -> Vec<bool> {
    capacity.iter().zip(flow).map(|(c, f)| c - f > 0.0).collect()
}
pub fn res_backward_filter(flow: &[f64]) -> Vec<bool> {
    flow.iter().map(|&f| f > 0.0).collect()
}
/// `ResidualDigraph`: arc 2a forward, 2a+1 backward (reverse).
#[derive(Debug, Clone)]
pub struct ResidualDigraph {
    pub digraph: Digraph,
    pub capacity: Vec<f64>,
    pub flow: Vec<f64>,
}
impl ResidualDigraph {
    pub fn new(digraph: Digraph, capacity: Vec<f64>, flow: Vec<f64>) -> Self {
        Self { digraph, capacity, flow }
    }
    pub fn node_num(&self) -> usize { self.digraph.node_count }
    pub fn arc_num(&self) -> usize {
        (0..self.digraph.arcs.len() * 2).filter(|&a| self.status(a)).count()
    }
    pub fn max_arc_id(&self) -> i32 { self.digraph.arcs.len() as i32 * 2 - 1 }
    pub fn status(&self, arc: usize) -> bool {
        let a = arc / 2;
        if arc % 2 == 0 { self.capacity[a] - self.flow[a] > 0.0 }
        else { self.flow[a] > 0.0 }
    }
    pub fn source(&self, arc: usize) -> usize {
        let (u, v) = self.digraph.arcs[arc / 2];
        if arc % 2 == 0 { u } else { v }
    }
    pub fn target(&self, arc: usize) -> usize {
        let (u, v) = self.digraph.arcs[arc / 2];
        if arc % 2 == 0 { v } else { u }
    }
    pub fn reverse_arc(&self, arc: usize) -> usize { arc ^ 1 }
    pub fn orig_arc(&self, arc: usize) -> usize { arc / 2 }
    pub fn forward(&self, arc: usize) -> bool { arc % 2 == 0 }
    /// Residual capacity of an arc (`ResidualCapacity` map value).
    pub fn residual_capacity(&self, arc: usize) -> f64 {
        let a = arc / 2;
        if arc % 2 == 0 { self.capacity[a] - self.flow[a] } else { self.flow[a] }
    }
    pub fn arcs(&self) -> Vec<usize> {
        (0..self.digraph.arcs.len() * 2).filter(|&a| self.status(a)).collect()
    }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs().into_iter().filter(|&a| self.source(a) == node).collect()
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs().into_iter().filter(|&a| self.target(a) == node).collect()
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.arcs().into_iter()
            .find(|&a| self.source(a) == u && self.target(a) == v)
    }
    /// Augment flow along a residual arc by `delta`.
    pub fn augment(&mut self, arc: usize, delta: f64) {
        let a = arc / 2;
        if arc % 2 == 0 { self.flow[a] += delta; } else { self.flow[a] -= delta; }
    }
}
pub fn residual_digraph(d: Digraph, cap: Vec<f64>, flow: Vec<f64>) -> ResidualDigraph {
    ResidualDigraph::new(d, cap, flow)
}
/// `SplitNodes`: each node becomes in-node (id 2n) and out-node
/// (id 2n+1) joined by a bind arc (id 2n+1 in arc space); original
/// arc a becomes arc 2a from out(source) to in(target).
#[derive(Debug, Clone)]
pub struct SplitNodes { pub digraph: Digraph }
impl SplitNodes {
    pub fn new(digraph: Digraph) -> Self { Self { digraph } }
    pub fn in_node(node: usize) -> usize { node * 2 }
    pub fn out_node(node: usize) -> usize { node * 2 + 1 }
    pub fn is_in_node(node: usize) -> bool { node % 2 == 0 }
    pub fn is_out_node(node: usize) -> bool { node % 2 == 1 }
    pub fn orig_node(node: usize) -> usize { node / 2 }
    pub fn bind_arc(node: usize) -> usize { node * 2 + 1 }
    pub fn orig_arc_id(arc: usize) -> usize { arc * 2 }
    pub fn is_orig_arc(arc: usize) -> bool { arc % 2 == 0 }
    pub fn is_bind_arc(arc: usize) -> bool { arc % 2 == 1 }
    pub fn node_num(&self) -> usize { self.digraph.node_count * 2 }
    pub fn arc_num(&self) -> usize {
        self.digraph.arcs.len() + self.digraph.node_count
    }
    pub fn max_node_id(&self) -> i32 { self.digraph.node_count as i32 * 2 - 1 }
    pub fn max_arc_id(&self) -> i32 {
        let by_node = (self.digraph.node_count as i32 - 1) * 2 + 1;
        let by_arc = (self.digraph.arcs.len() as i32 - 1) * 2;
        by_node.max(by_arc)
    }
    pub fn source(&self, arc: usize) -> usize {
        if Self::is_orig_arc(arc) {
            Self::out_node(self.digraph.source(arc / 2))
        } else {
            Self::in_node(arc / 2)
        }
    }
    pub fn target(&self, arc: usize) -> usize {
        if Self::is_orig_arc(arc) {
            Self::in_node(self.digraph.target(arc / 2))
        } else {
            Self::out_node(arc / 2)
        }
    }
    pub fn nodes(&self) -> Vec<usize> { (0..self.node_num()).collect() }
    pub fn arcs(&self) -> Vec<usize> {
        let mut arcs: Vec<usize> = (0..self.digraph.node_count)
            .map(Self::bind_arc).collect();
        arcs.extend((0..self.digraph.arcs.len()).map(Self::orig_arc_id));
        arcs
    }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        if Self::is_in_node(node) {
            vec![Self::bind_arc(Self::orig_node(node))]
        } else {
            self.digraph.out_arcs(Self::orig_node(node)).into_iter()
                .map(Self::orig_arc_id).collect()
        }
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        if Self::is_out_node(node) {
            vec![Self::bind_arc(Self::orig_node(node))]
        } else {
            self.digraph.in_arcs(Self::orig_node(node)).into_iter()
                .map(Self::orig_arc_id).collect()
        }
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        if Self::is_in_node(u) && Self::is_out_node(v)
            && Self::orig_node(u) == Self::orig_node(v) {
            Some(Self::bind_arc(Self::orig_node(u)))
        } else if Self::is_out_node(u) && Self::is_in_node(v) {
            self.digraph.find_arc(Self::orig_node(u), Self::orig_node(v))
                .map(Self::orig_arc_id)
        } else {
            None
        }
    }
    /// Combined node map: both halves take the original node's value.
    pub fn combined_node_map<V: Clone>(&self, node_map: &[V]) -> Vec<V> {
        (0..self.node_num()).map(|n| node_map[Self::orig_node(n)].clone()).collect()
    }
    pub fn to_digraph(&self) -> Digraph {
        Digraph::new(self.node_num(),
                     self.arcs().iter().map(|&a| (self.source(a), self.target(a))).collect())
    }
}
pub fn split_nodes(digraph: Digraph) -> SplitNodes { SplitNodes::new(digraph) }
#[cfg(test)]
mod tests {
    use super::*;
    fn digraph() -> Digraph { Digraph::new(3, vec![(0, 1), (1, 2), (0, 2)]) }
    #[test]
    fn reverse_and_sub() {
        let r = reverse_digraph(digraph());
        assert_eq!((r.source(0), r.target(0)), (1, 0));
        assert_eq!(r.out_arcs(1), vec![0]);
        assert_eq!(r.find_arc(2, 0), Some(2));
        let mut s = SubDigraph::filter_nodes(digraph(), vec![true, false, true]);
        assert_eq!(s.nodes(), vec![0, 2]);
        assert_eq!(s.arcs(), vec![2]);
        s.enable_node(1);
        s.disable_arc(2);
        assert_eq!(s.arcs(), vec![0, 1]);
        let g = SubGraph::filter_edges(Graph::new(3, vec![(0, 1), (1, 2)]),
                                       vec![true, false]);
        assert_eq!(g.edges(), vec![0]);
        assert_eq!(g.inc_edges(1), vec![0]);
    }
    #[test]
    fn undirector_and_orienter() {
        let u = undirector(Graph::new(3, vec![(0, 1), (1, 2)]));
        assert_eq!(u.arc_num(), 4);
        assert_eq!((u.source(3), u.target(3)), (2, 1));
        assert_eq!(u.combined_arc_map(&[10, 20]), vec![10, 10, 20, 20]);
        let o = orienter(Graph::new(3, vec![(0, 1), (1, 2)]), vec![true, false]);
        assert_eq!((o.source(1), o.target(1)), (2, 1));
        assert_eq!(o.find_arc(0, 1), Some(0));
    }
    #[test]
    fn residual() {
        let mut r = residual_digraph(digraph(), vec![5.0, 3.0, 2.0], vec![5.0, 1.0, 0.0]);
        assert!(!r.status(0)); // saturated forward
        assert!(r.status(1)); // backward can cancel
        assert_eq!(r.residual_capacity(1), 5.0);
        assert_eq!(r.residual_capacity(2), 2.0);
        assert_eq!(r.reverse_arc(2), 3);
        r.augment(1, 2.0);
        assert_eq!(r.flow[0], 3.0);
        assert!(r.status(0));
        assert_eq!(res_forward_filter(&[5.0], &[5.0]), vec![false]);
        assert_eq!(res_backward_filter(&[0.0]), vec![false]);
    }
    #[test]
    fn split_nodes_adaptor() {
        let s = split_nodes(digraph());
        assert_eq!(s.node_num(), 6);
        assert_eq!(s.arc_num(), 6);
        assert_eq!(SplitNodes::in_node(1), 2);
        assert_eq!(SplitNodes::out_node(1), 3);
        // bind arc of node 1: in(1) -> out(1)
        let bind = SplitNodes::bind_arc(1);
        assert_eq!((s.source(bind), s.target(bind)), (2, 3));
        // original arc 0 (0->1): out(0) -> in(1)
        assert_eq!((s.source(0), s.target(0)), (1, 2));
        assert_eq!(s.out_arcs(2), vec![bind]);
        assert_eq!(s.in_arcs(2), vec![0]);
        assert_eq!(s.find_arc(2, 3), Some(bind));
        assert_eq!(s.find_arc(1, 2), Some(0));
        assert_eq!(s.find_arc(0, 1), None);
        assert_eq!(s.combined_node_map(&[7, 8, 9]), vec![7, 7, 8, 8, 9, 9]);
    }
}

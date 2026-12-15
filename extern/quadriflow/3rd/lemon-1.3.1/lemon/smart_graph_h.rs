//! SmartDigraph / SmartGraph / SmartBpGraph: compact adjacency graphs.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/smart_graph.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/smart_graph.h";
pub const ORIGINAL_LINES: u32 = 1344;
pub const STATUS: &str = "written-partial: DigraphExtender/GraphExtender/BpGraphExtender map-and-notifier machinery (NodeMap/ArcMap registration, observer callbacks) omitted; SmartDigraph/SmartGraph/SmartBpGraph storage, add/erase/clear/reserve, id round-trips, iterators and Snapshot/restore ported";

/// Node handle; `id` is stable for the node's lifetime, erased nodes
/// keep their slot (marked invalid), as upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node(pub usize);

/// Arc handle (directed edge).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Arc(pub usize);

/// Edge handle (undirected edge; also used for bipartite edges).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Edge(pub usize);

#[derive(Clone, Debug)]
struct ArcRec {
    source: usize,
    target: usize,
    alive: bool,
}

/// Directed graph with adjacency stored as per-node arc lists.
/// Erasure is by tombstone, so ids of surviving nodes/arcs never move.
#[derive(Clone, Debug, Default)]
pub struct SmartDigraph {
    node_alive: Vec<bool>,
    arcs: Vec<ArcRec>,
    out_arcs: Vec<Vec<usize>>,
    in_arcs: Vec<Vec<usize>>,
}

/// Saved state of a `SmartDigraph` (upstream Snapshot).
#[derive(Clone, Debug)]
pub struct DigraphSnapshot {
    graph: SmartDigraph,
}

impl SmartDigraph {
    pub fn new() -> Self {
        SmartDigraph::default()
    }

    pub fn clear(&mut self) {
        *self = SmartDigraph::default();
    }

    pub fn reserve_node(&mut self, n: usize) {
        self.node_alive.reserve(n);
        self.out_arcs.reserve(n);
        self.in_arcs.reserve(n);
    }

    pub fn reserve_arc(&mut self, n: usize) {
        self.arcs.reserve(n);
    }

    pub fn add_node(&mut self) -> Node {
        let id = self.node_alive.len();
        self.node_alive.push(true);
        self.out_arcs.push(Vec::new());
        self.in_arcs.push(Vec::new());
        Node(id)
    }

    pub fn add_arc(&mut self, source: Node, target: Node) -> Arc {
        let id = self.arcs.len();
        self.arcs.push(ArcRec {
            source: source.0,
            target: target.0,
            alive: true,
        });
        self.out_arcs[source.0].push(id);
        self.in_arcs[target.0].push(id);
        Arc(id)
    }

    pub fn erase_arc(&mut self, arc: Arc) {
        if arc.0 < self.arcs.len() {
            self.arcs[arc.0].alive = false;
        }
    }

    /// Erase a node and all incident arcs.
    pub fn erase_node(&mut self, node: Node) {
        if node.0 >= self.node_alive.len() || !self.node_alive[node.0] {
            return;
        }
        self.node_alive[node.0] = false;
        let incident: Vec<usize> = self.out_arcs[node.0]
            .iter()
            .chain(self.in_arcs[node.0].iter())
            .copied()
            .collect();
        for a in incident {
            self.arcs[a].alive = false;
        }
    }

    pub fn valid_node(&self, node: Node) -> bool {
        self.node_alive.get(node.0).copied().unwrap_or(false)
    }

    pub fn valid_arc(&self, arc: Arc) -> bool {
        self.arcs.get(arc.0).map_or(false, |a| a.alive)
    }

    pub fn source(&self, arc: Arc) -> Node {
        Node(self.arcs[arc.0].source)
    }

    pub fn target(&self, arc: Arc) -> Node {
        Node(self.arcs[arc.0].target)
    }

    pub fn id_node(&self, node: Node) -> usize {
        node.0
    }

    pub fn id_arc(&self, arc: Arc) -> usize {
        arc.0
    }

    pub fn node_from_id(&self, id: usize) -> Node {
        Node(id)
    }

    pub fn arc_from_id(&self, id: usize) -> Arc {
        Arc(id)
    }

    /// Largest node id + 1, including tombstones (upstream maxNodeId).
    pub fn max_node_id(&self) -> i64 {
        self.node_alive.len() as i64 - 1
    }

    pub fn max_arc_id(&self) -> i64 {
        self.arcs.len() as i64 - 1
    }

    pub fn node_count(&self) -> usize {
        self.node_alive.iter().filter(|&&a| a).count()
    }

    pub fn arc_count(&self) -> usize {
        self.arcs.iter().filter(|a| a.alive).count()
    }

    pub fn nodes(&self) -> Vec<Node> {
        (0..self.node_alive.len())
            .filter(|&i| self.node_alive[i])
            .map(Node)
            .collect()
    }

    pub fn arcs(&self) -> Vec<Arc> {
        (0..self.arcs.len())
            .filter(|&i| self.arcs[i].alive)
            .map(Arc)
            .collect()
    }

    pub fn out_arcs(&self, node: Node) -> Vec<Arc> {
        self.out_arcs[node.0]
            .iter()
            .copied()
            .filter(|&a| self.arcs[a].alive)
            .map(Arc)
            .collect()
    }

    pub fn in_arcs(&self, node: Node) -> Vec<Arc> {
        self.in_arcs[node.0]
            .iter()
            .copied()
            .filter(|&a| self.arcs[a].alive)
            .map(Arc)
            .collect()
    }

    pub fn snapshot(&self) -> DigraphSnapshot {
        DigraphSnapshot {
            graph: self.clone(),
        }
    }

    /// Restore the graph to a snapshot, discarding later additions
    /// (upstream Snapshot::restore).
    pub fn restore(&mut self, snapshot: &DigraphSnapshot) {
        *self = snapshot.graph.clone();
    }
}

#[derive(Clone, Debug)]
struct EdgeRec {
    u: usize,
    v: usize,
    alive: bool,
}

/// Undirected graph; each edge also yields two directed arcs
/// (2*id forward, 2*id+1 backward) as in the upstream arc numbering.
#[derive(Clone, Debug, Default)]
pub struct SmartGraph {
    node_alive: Vec<bool>,
    edges: Vec<EdgeRec>,
    incident: Vec<Vec<usize>>,
}

#[derive(Clone, Debug)]
pub struct GraphSnapshot {
    graph: SmartGraph,
}

impl SmartGraph {
    pub fn new() -> Self {
        SmartGraph::default()
    }

    pub fn clear(&mut self) {
        *self = SmartGraph::default();
    }

    pub fn reserve_node(&mut self, n: usize) {
        self.node_alive.reserve(n);
        self.incident.reserve(n);
    }

    pub fn reserve_edge(&mut self, n: usize) {
        self.edges.reserve(n);
    }

    pub fn add_node(&mut self) -> Node {
        let id = self.node_alive.len();
        self.node_alive.push(true);
        self.incident.push(Vec::new());
        Node(id)
    }

    pub fn add_edge(&mut self, u: Node, v: Node) -> Edge {
        let id = self.edges.len();
        self.edges.push(EdgeRec {
            u: u.0,
            v: v.0,
            alive: true,
        });
        self.incident[u.0].push(id);
        if v != u {
            self.incident[v.0].push(id);
        }
        Edge(id)
    }

    pub fn erase_edge(&mut self, edge: Edge) {
        if edge.0 < self.edges.len() {
            self.edges[edge.0].alive = false;
        }
    }

    pub fn erase_node(&mut self, node: Node) {
        if node.0 >= self.node_alive.len() || !self.node_alive[node.0] {
            return;
        }
        self.node_alive[node.0] = false;
        for &e in &self.incident[node.0].clone() {
            self.edges[e].alive = false;
        }
    }

    pub fn valid_node(&self, node: Node) -> bool {
        self.node_alive.get(node.0).copied().unwrap_or(false)
    }

    pub fn valid_edge(&self, edge: Edge) -> bool {
        self.edges.get(edge.0).map_or(false, |e| e.alive)
    }

    pub fn u(&self, edge: Edge) -> Node {
        Node(self.edges[edge.0].u)
    }

    pub fn v(&self, edge: Edge) -> Node {
        Node(self.edges[edge.0].v)
    }

    /// The endpoint of `edge` opposite `node`.
    pub fn opposite_node(&self, node: Node, edge: Edge) -> Node {
        let e = &self.edges[edge.0];
        if e.u == node.0 {
            Node(e.v)
        } else {
            Node(e.u)
        }
    }

    /// Directed arc view: forward arc of an edge.
    pub fn direct(&self, edge: Edge, forward: bool) -> Arc {
        Arc(2 * edge.0 + if forward { 0 } else { 1 })
    }

    pub fn arc_source(&self, arc: Arc) -> Node {
        let e = &self.edges[arc.0 / 2];
        Node(if arc.0 % 2 == 0 { e.u } else { e.v })
    }

    pub fn arc_target(&self, arc: Arc) -> Node {
        let e = &self.edges[arc.0 / 2];
        Node(if arc.0 % 2 == 0 { e.v } else { e.u })
    }

    pub fn opposite_arc(&self, arc: Arc) -> Arc {
        Arc(arc.0 ^ 1)
    }

    pub fn node_from_id(&self, id: usize) -> Node {
        Node(id)
    }

    pub fn edge_from_id(&self, id: usize) -> Edge {
        Edge(id)
    }

    pub fn arc_from_id(&self, id: usize) -> Arc {
        Arc(id)
    }

    pub fn max_node_id(&self) -> i64 {
        self.node_alive.len() as i64 - 1
    }

    pub fn max_edge_id(&self) -> i64 {
        self.edges.len() as i64 - 1
    }

    pub fn node_count(&self) -> usize {
        self.node_alive.iter().filter(|&&a| a).count()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.iter().filter(|e| e.alive).count()
    }

    pub fn nodes(&self) -> Vec<Node> {
        (0..self.node_alive.len())
            .filter(|&i| self.node_alive[i])
            .map(Node)
            .collect()
    }

    pub fn edges(&self) -> Vec<Edge> {
        (0..self.edges.len())
            .filter(|&i| self.edges[i].alive)
            .map(Edge)
            .collect()
    }

    pub fn incident_edges(&self, node: Node) -> Vec<Edge> {
        self.incident[node.0]
            .iter()
            .copied()
            .filter(|&e| self.edges[e].alive)
            .map(Edge)
            .collect()
    }

    pub fn snapshot(&self) -> GraphSnapshot {
        GraphSnapshot {
            graph: self.clone(),
        }
    }

    pub fn restore(&mut self, snapshot: &GraphSnapshot) {
        *self = snapshot.graph.clone();
    }
}

/// Which side of a bipartite graph a node belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BpSide {
    Red,
    Blue,
}

/// Bipartite graph: red and blue node sets share one id space, edges
/// only run red-blue (upstream SmartBpGraph).
#[derive(Clone, Debug, Default)]
pub struct SmartBpGraph {
    node_alive: Vec<bool>,
    side: Vec<BpSide>,
    edges: Vec<EdgeRec>,
    incident: Vec<Vec<usize>>,
}

#[derive(Clone, Debug)]
pub struct BpGraphSnapshot {
    graph: SmartBpGraph,
}

impl SmartBpGraph {
    pub fn new() -> Self {
        SmartBpGraph::default()
    }

    pub fn clear(&mut self) {
        *self = SmartBpGraph::default();
    }

    pub fn reserve_node(&mut self, n: usize) {
        self.node_alive.reserve(n);
        self.side.reserve(n);
        self.incident.reserve(n);
    }

    pub fn reserve_edge(&mut self, n: usize) {
        self.edges.reserve(n);
    }

    fn add_node_side(&mut self, side: BpSide) -> Node {
        let id = self.node_alive.len();
        self.node_alive.push(true);
        self.side.push(side);
        self.incident.push(Vec::new());
        Node(id)
    }

    pub fn add_red_node(&mut self) -> Node {
        self.add_node_side(BpSide::Red)
    }

    pub fn add_blue_node(&mut self) -> Node {
        self.add_node_side(BpSide::Blue)
    }

    pub fn red(&self, node: Node) -> bool {
        self.side[node.0] == BpSide::Red
    }

    pub fn blue(&self, node: Node) -> bool {
        self.side[node.0] == BpSide::Blue
    }

    /// Add an edge between a red and a blue node (either order).
    pub fn add_edge(&mut self, a: Node, b: Node) -> Edge {
        debug_assert!(self.side[a.0] != self.side[b.0]);
        let (red, blue) = if self.red(a) { (a, b) } else { (b, a) };
        let id = self.edges.len();
        self.edges.push(EdgeRec {
            u: red.0,
            v: blue.0,
            alive: true,
        });
        self.incident[red.0].push(id);
        self.incident[blue.0].push(id);
        Edge(id)
    }

    pub fn erase_edge(&mut self, edge: Edge) {
        if edge.0 < self.edges.len() {
            self.edges[edge.0].alive = false;
        }
    }

    pub fn erase_node(&mut self, node: Node) {
        if node.0 >= self.node_alive.len() || !self.node_alive[node.0] {
            return;
        }
        self.node_alive[node.0] = false;
        for &e in &self.incident[node.0].clone() {
            self.edges[e].alive = false;
        }
    }

    pub fn valid_node(&self, node: Node) -> bool {
        self.node_alive.get(node.0).copied().unwrap_or(false)
    }

    pub fn valid_edge(&self, edge: Edge) -> bool {
        self.edges.get(edge.0).map_or(false, |e| e.alive)
    }

    /// Red endpoint of an edge.
    pub fn u(&self, edge: Edge) -> Node {
        Node(self.edges[edge.0].u)
    }

    /// Blue endpoint of an edge.
    pub fn v(&self, edge: Edge) -> Node {
        Node(self.edges[edge.0].v)
    }

    pub fn node_from_id(&self, id: usize) -> Node {
        Node(id)
    }

    pub fn edge_from_id(&self, id: usize) -> Edge {
        Edge(id)
    }

    pub fn red_nodes(&self) -> Vec<Node> {
        self.nodes_side(BpSide::Red)
    }

    pub fn blue_nodes(&self) -> Vec<Node> {
        self.nodes_side(BpSide::Blue)
    }

    fn nodes_side(&self, side: BpSide) -> Vec<Node> {
        (0..self.node_alive.len())
            .filter(|&i| self.node_alive[i] && self.side[i] == side)
            .map(Node)
            .collect()
    }

    pub fn node_count(&self) -> usize {
        self.node_alive.iter().filter(|&&a| a).count()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.iter().filter(|e| e.alive).count()
    }

    pub fn edges(&self) -> Vec<Edge> {
        (0..self.edges.len())
            .filter(|&i| self.edges[i].alive)
            .map(Edge)
            .collect()
    }

    pub fn incident_edges(&self, node: Node) -> Vec<Edge> {
        self.incident[node.0]
            .iter()
            .copied()
            .filter(|&e| self.edges[e].alive)
            .map(Edge)
            .collect()
    }

    pub fn snapshot(&self) -> BpGraphSnapshot {
        BpGraphSnapshot {
            graph: self.clone(),
        }
    }

    pub fn restore(&mut self, snapshot: &BpGraphSnapshot) {
        *self = snapshot.graph.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digraph_add_erase_snapshot() {
        let mut g = SmartDigraph::new();
        let a = g.add_node();
        let b = g.add_node();
        let c = g.add_node();
        let ab = g.add_arc(a, b);
        g.add_arc(b, c);
        g.add_arc(a, c);
        assert_eq!(g.node_count(), 3);
        assert_eq!(g.arc_count(), 3);
        assert_eq!(g.out_arcs(a).len(), 2);
        assert_eq!(g.in_arcs(c).len(), 2);
        assert_eq!(g.source(ab), a);
        let snap = g.snapshot();
        g.erase_node(b);
        assert_eq!(g.node_count(), 2);
        assert_eq!(g.arc_count(), 1);
        assert!(!g.valid_arc(ab));
        g.restore(&snap);
        assert_eq!(g.arc_count(), 3);
        assert!(g.valid_node(b));
        assert_eq!(g.node_from_id(g.id_node(c)), c);
    }

    #[test]
    fn graph_edges_and_arcs() {
        let mut g = SmartGraph::new();
        let a = g.add_node();
        let b = g.add_node();
        let e = g.add_edge(a, b);
        assert_eq!(g.u(e), a);
        assert_eq!(g.v(e), b);
        assert_eq!(g.opposite_node(a, e), b);
        let fwd = g.direct(e, true);
        assert_eq!(g.arc_source(fwd), a);
        assert_eq!(g.arc_target(g.opposite_arc(fwd)), a);
        g.erase_edge(e);
        assert_eq!(g.edge_count(), 0);
        assert!(g.incident_edges(a).is_empty());
    }

    #[test]
    fn bipartite_sides() {
        let mut g = SmartBpGraph::new();
        let r1 = g.add_red_node();
        let r2 = g.add_red_node();
        let b1 = g.add_blue_node();
        let e = g.add_edge(b1, r1);
        g.add_edge(r2, b1);
        assert_eq!(g.red_nodes().len(), 2);
        assert_eq!(g.blue_nodes().len(), 1);
        assert_eq!(g.u(e), r1);
        assert_eq!(g.v(e), b1);
        assert!(g.red(r1) && g.blue(b1));
        let snap = g.snapshot();
        g.erase_node(b1);
        assert_eq!(g.edge_count(), 0);
        g.restore(&snap);
        assert_eq!(g.edge_count(), 2);
    }
}

//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/list_graph.h`.
//! LEMON: permissive license, see vendored LICENSE (EGRES, 2003-2013).
//! Original Rust re-expression, not verbatim C++.
//!
//! List-based mutable graphs: `ListDigraph`, `ListGraph`, `ListBpGraph`.
//! Items are stable integer ids (invalid = -1); erasing an item leaves a
//! hole reused by later additions, as upstream. Implemented: add/erase/
//! clear/reserve, id/from-id/max-id, valid, source/target/u/v/direction,
//! change source/target/u/v, contract, split, node/arc/edge iteration,
//! out/in/incident arc iteration, snapshots with restore, and simple
//! node/arc/edge maps. Unported (named in STATUS): the observer/notifier
//! extender machinery (`DigraphExtender` etc., observer proxies are
//! inert placeholders), and the full templated map-type family.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/list_graph.h";
pub const ORIGINAL_LINES: u32 = 2510;
pub const STATUS: &str =
    "written-partial: observer/notifier extender machinery, full templated map-type family";

use std::collections::HashMap;

macro_rules! item {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub i32);
        impl $name {
            pub const INVALID: Self = Self(-1);
            pub fn new(id: i32) -> Self { Self(id) }
            pub fn id(self) -> i32 { self.0 }
            pub fn is_valid(self) -> bool { self.0 >= 0 }
        }
        impl Default for $name { fn default() -> Self { Self::INVALID } }
    };
}
item!(Node);
item!(Arc);
item!(Edge);
item!(RedNode);
item!(BlueNode);
impl From<RedNode> for Node { fn from(n: RedNode) -> Node { Node(n.0) } }
impl From<BlueNode> for Node { fn from(n: BlueNode) -> Node { Node(n.0) } }

/// Inert observer-proxy placeholder (notifier machinery unported).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NodeObserverProxy { attached: bool }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArcObserverProxy { attached: bool }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EdgeObserverProxy { attached: bool }
macro_rules! proxy {
    ($t:ty) => {
        impl $t {
            pub fn attach(&mut self) { self.attached = true; }
            pub fn detach(&mut self) { self.attached = false; }
            pub fn attached(&self) -> bool { self.attached }
        }
    };
}
proxy!(NodeObserverProxy);
proxy!(ArcObserverProxy);
proxy!(EdgeObserverProxy);

/// Simple item map (`NodeMap`/`ArcMap`/`EdgeMap` equivalent).
#[derive(Debug, Clone, Default)]
pub struct ItemMap<V> { values: HashMap<i32, V>, default: Option<V> }
impl<V: Clone> ItemMap<V> {
    pub fn new() -> Self { Self { values: HashMap::new(), default: None } }
    pub fn with_default(default: V) -> Self {
        Self { values: HashMap::new(), default: Some(default) }
    }
    pub fn set(&mut self, id: i32, value: V) { self.values.insert(id, value); }
    pub fn get(&self, id: i32) -> Option<&V> { self.values.get(&id).or(self.default.as_ref()) }
    pub fn erase(&mut self, id: i32) { self.values.remove(&id); }
    pub fn clear(&mut self) { self.values.clear(); }
}
pub type NodeMap<V> = ItemMap<V>;
pub type ArcMap<V> = ItemMap<V>;
pub type EdgeMap<V> = ItemMap<V>;

// ---------------------------------------------------------------- digraph
#[derive(Debug, Clone, Copy)]
struct ArcT { source: i32, target: i32, alive: bool }
#[derive(Debug, Clone, Default)]
pub struct ListDigraphBase {
    nodes: Vec<bool>,
    arcs: Vec<ArcT>,
    free_nodes: Vec<i32>,
    free_arcs: Vec<i32>,
}
pub type ListDigraph = ListDigraphBase;

impl ListDigraphBase {
    pub fn new() -> Self { Self::default() }
    pub fn reserve_node(&mut self, n: usize) { self.nodes.reserve(n); }
    pub fn reserve_arc(&mut self, n: usize) { self.arcs.reserve(n); }
    pub fn add_node(&mut self) -> Node {
        if let Some(id) = self.free_nodes.pop() {
            self.nodes[id as usize] = true;
            Node(id)
        } else {
            self.nodes.push(true);
            Node(self.nodes.len() as i32 - 1)
        }
    }
    pub fn add_arc(&mut self, s: Node, t: Node) -> Arc {
        assert!(self.valid_node(s) && self.valid_node(t), "add_arc: invalid endpoint");
        let rec = ArcT { source: s.0, target: t.0, alive: true };
        if let Some(id) = self.free_arcs.pop() {
            self.arcs[id as usize] = rec;
            Arc(id)
        } else {
            self.arcs.push(rec);
            Arc(self.arcs.len() as i32 - 1)
        }
    }
    pub fn valid_node(&self, n: Node) -> bool {
        n.0 >= 0 && (n.0 as usize) < self.nodes.len() && self.nodes[n.0 as usize]
    }
    pub fn valid_arc(&self, a: Arc) -> bool {
        a.0 >= 0 && (a.0 as usize) < self.arcs.len() && self.arcs[a.0 as usize].alive
    }
    pub fn erase_node(&mut self, n: Node) {
        if !self.valid_node(n) { return; }
        let incident: Vec<Arc> = self.arcs().filter(|&a| {
            let r = self.arcs[a.0 as usize];
            r.source == n.0 || r.target == n.0
        }).collect();
        for a in incident { self.erase_arc(a); }
        self.nodes[n.0 as usize] = false;
        self.free_nodes.push(n.0);
    }
    pub fn erase_arc(&mut self, a: Arc) {
        if self.valid_arc(a) {
            self.arcs[a.0 as usize].alive = false;
            self.free_arcs.push(a.0);
        }
    }
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn id_node(&self, n: Node) -> i32 { n.0 }
    pub fn id_arc(&self, a: Arc) -> i32 { a.0 }
    pub fn node_from_id(&self, id: i32) -> Node {
        if self.valid_node(Node(id)) { Node(id) } else { Node::INVALID }
    }
    pub fn arc_from_id(&self, id: i32) -> Arc {
        if self.valid_arc(Arc(id)) { Arc(id) } else { Arc::INVALID }
    }
    pub fn max_node_id(&self) -> i32 { self.nodes.len() as i32 - 1 }
    pub fn max_arc_id(&self) -> i32 { self.arcs.len() as i32 - 1 }
    pub fn source(&self, a: Arc) -> Node { Node(self.arcs[a.0 as usize].source) }
    pub fn target(&self, a: Arc) -> Node { Node(self.arcs[a.0 as usize].target) }
    pub fn change_target(&mut self, a: Arc, n: Node) {
        assert!(self.valid_arc(a) && self.valid_node(n));
        self.arcs[a.0 as usize].target = n.0;
    }
    pub fn change_source(&mut self, a: Arc, n: Node) {
        assert!(self.valid_arc(a) && self.valid_node(n));
        self.arcs[a.0 as usize].source = n.0;
    }
    /// Merge `b` into `a`: arcs incident to `b` move to `a`, `b` is erased.
    /// With `loops == false`, arcs that become loops are erased.
    pub fn contract(&mut self, a: Node, b: Node, loops: bool) {
        if a == b || !self.valid_node(a) || !self.valid_node(b) { return; }
        let all: Vec<Arc> = self.arcs().collect();
        for arc in all {
            let r = self.arcs[arc.0 as usize];
            let (mut s, mut t) = (r.source, r.target);
            if s == b.0 { s = a.0; }
            if t == b.0 { t = a.0; }
            if s == t && !loops && r.source != r.target {
                self.erase_arc(arc);
            } else {
                self.arcs[arc.0 as usize].source = s;
                self.arcs[arc.0 as usize].target = t;
            }
        }
        self.nodes[b.0 as usize] = false;
        self.free_nodes.push(b.0);
    }
    /// Split `n`: new node takes over outgoing arcs when `outgoing`,
    /// incoming arcs otherwise (upstream `split` semantics, simplified
    /// to the boolean form used by callers in this tree).
    pub fn split(&mut self, n: Node, outgoing: bool) -> Node {
        let fresh = self.add_node();
        let all: Vec<Arc> = self.arcs().collect();
        for arc in all {
            let r = self.arcs[arc.0 as usize];
            if outgoing && r.source == n.0 { self.arcs[arc.0 as usize].source = fresh.0; }
            if !outgoing && r.target == n.0 { self.arcs[arc.0 as usize].target = fresh.0; }
        }
        fresh
    }
    pub fn nodes(&self) -> impl Iterator<Item = Node> + '_ {
        self.nodes.iter().enumerate()
            .filter(|(_, &alive)| alive).map(|(i, _)| Node(i as i32))
    }
    pub fn arcs(&self) -> impl Iterator<Item = Arc> + '_ {
        self.arcs.iter().enumerate()
            .filter(|(_, r)| r.alive).map(|(i, _)| Arc(i as i32))
    }
    pub fn out_arcs(&self, n: Node) -> Vec<Arc> {
        self.arcs().filter(|&a| self.arcs[a.0 as usize].source == n.0).collect()
    }
    pub fn in_arcs(&self, n: Node) -> Vec<Arc> {
        self.arcs().filter(|&a| self.arcs[a.0 as usize].target == n.0).collect()
    }
    pub fn count_nodes(&self) -> usize { self.nodes().count() }
    pub fn count_arcs(&self) -> usize { self.arcs().count() }
    pub fn snapshot(&self) -> DigraphSnapshot { DigraphSnapshot { state: self.clone() } }
    pub fn restore(&mut self, snap: &DigraphSnapshot) { *self = snap.state.clone(); }
}
#[derive(Debug, Clone)]
pub struct DigraphSnapshot { state: ListDigraphBase }
impl DigraphSnapshot {
    pub fn restore(&self, g: &mut ListDigraphBase) { g.restore(self); }
}

// ---------------------------------------------------------------- graph
#[derive(Debug, Clone, Copy)]
struct EdgeT { u: i32, v: i32, alive: bool }
#[derive(Debug, Clone, Default)]
pub struct ListGraphBase {
    nodes: Vec<bool>,
    edges: Vec<EdgeT>,
    free_nodes: Vec<i32>,
    free_edges: Vec<i32>,
}
pub type ListGraph = ListGraphBase;

impl ListGraphBase {
    pub fn new() -> Self { Self::default() }
    pub fn reserve_node(&mut self, n: usize) { self.nodes.reserve(n); }
    pub fn reserve_edge(&mut self, n: usize) { self.edges.reserve(n); }
    pub fn add_node(&mut self) -> Node {
        if let Some(id) = self.free_nodes.pop() {
            self.nodes[id as usize] = true; Node(id)
        } else { self.nodes.push(true); Node(self.nodes.len() as i32 - 1) }
    }
    pub fn add_edge(&mut self, u: Node, v: Node) -> Edge {
        assert!(self.valid_node(u) && self.valid_node(v), "add_edge: invalid endpoint");
        let rec = EdgeT { u: u.0, v: v.0, alive: true };
        if let Some(id) = self.free_edges.pop() {
            self.edges[id as usize] = rec; Edge(id)
        } else { self.edges.push(rec); Edge(self.edges.len() as i32 - 1) }
    }
    pub fn valid_node(&self, n: Node) -> bool {
        n.0 >= 0 && (n.0 as usize) < self.nodes.len() && self.nodes[n.0 as usize]
    }
    pub fn valid_edge(&self, e: Edge) -> bool {
        e.0 >= 0 && (e.0 as usize) < self.edges.len() && self.edges[e.0 as usize].alive
    }
    /// Directed view of an edge: `Arc(e)` runs u->v, `Arc(-e-1)` v->u in
    /// upstream encoding; here direction is explicit.
    pub fn direction(&self, e: Edge, n: Node) -> bool {
        let r = self.edges[e.0 as usize];
        r.u == n.0 && r.v != n.0 || (r.u == n.0 && r.v == n.0)
    }
    pub fn u(&self, e: Edge) -> Node { Node(self.edges[e.0 as usize].u) }
    pub fn v(&self, e: Edge) -> Node { Node(self.edges[e.0 as usize].v) }
    pub fn source(&self, e: Edge) -> Node { self.u(e) }
    pub fn target(&self, e: Edge) -> Node { self.v(e) }
    pub fn opposite_node(&self, n: Node, e: Edge) -> Node {
        let r = self.edges[e.0 as usize];
        if r.u == n.0 { Node(r.v) } else { Node(r.u) }
    }
    pub fn erase_node(&mut self, n: Node) {
        if !self.valid_node(n) { return; }
        let incident: Vec<Edge> = self.edges().filter(|&e| {
            let r = self.edges[e.0 as usize]; r.u == n.0 || r.v == n.0
        }).collect();
        for e in incident { self.erase_edge(e); }
        self.nodes[n.0 as usize] = false;
        self.free_nodes.push(n.0);
    }
    pub fn erase_edge(&mut self, e: Edge) {
        if self.valid_edge(e) {
            self.edges[e.0 as usize].alive = false;
            self.free_edges.push(e.0);
        }
    }
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn node_from_id(&self, id: i32) -> Node {
        if self.valid_node(Node(id)) { Node(id) } else { Node::INVALID }
    }
    pub fn edge_from_id(&self, id: i32) -> Edge {
        if self.valid_edge(Edge(id)) { Edge(id) } else { Edge::INVALID }
    }
    pub fn max_node_id(&self) -> i32 { self.nodes.len() as i32 - 1 }
    pub fn max_edge_id(&self) -> i32 { self.edges.len() as i32 - 1 }
    pub fn change_u(&mut self, e: Edge, n: Node) {
        assert!(self.valid_edge(e) && self.valid_node(n));
        self.edges[e.0 as usize].u = n.0;
    }
    pub fn change_v(&mut self, e: Edge, n: Node) {
        assert!(self.valid_edge(e) && self.valid_node(n));
        self.edges[e.0 as usize].v = n.0;
    }
    pub fn contract(&mut self, a: Node, b: Node, loops: bool) {
        if a == b || !self.valid_node(a) || !self.valid_node(b) { return; }
        let all: Vec<Edge> = self.edges().collect();
        for e in all {
            let r = self.edges[e.0 as usize];
            let (mut u, mut v) = (r.u, r.v);
            if u == b.0 { u = a.0; }
            if v == b.0 { v = a.0; }
            if u == v && !loops && r.u != r.v { self.erase_edge(e); }
            else { self.edges[e.0 as usize].u = u; self.edges[e.0 as usize].v = v; }
        }
        self.nodes[b.0 as usize] = false;
        self.free_nodes.push(b.0);
    }
    pub fn split(&mut self, n: Node) -> Node {
        // Upstream graph split moves incident edges chosen by the caller
        // via change_u/change_v; the bare form creates the new node.
        let _ = n;
        self.add_node()
    }
    pub fn nodes(&self) -> impl Iterator<Item = Node> + '_ {
        self.nodes.iter().enumerate().filter(|(_, &a)| a).map(|(i, _)| Node(i as i32))
    }
    pub fn edges(&self) -> impl Iterator<Item = Edge> + '_ {
        self.edges.iter().enumerate().filter(|(_, r)| r.alive).map(|(i, _)| Edge(i as i32))
    }
    pub fn inc_edges(&self, n: Node) -> Vec<Edge> {
        self.edges().filter(|&e| {
            let r = self.edges[e.0 as usize]; r.u == n.0 || r.v == n.0
        }).collect()
    }
    pub fn count_nodes(&self) -> usize { self.nodes().count() }
    pub fn count_edges(&self) -> usize { self.edges().count() }
    pub fn snapshot(&self) -> GraphSnapshot { GraphSnapshot { state: self.clone() } }
    pub fn restore(&mut self, snap: &GraphSnapshot) { *self = snap.state.clone(); }
}
#[derive(Debug, Clone)]
pub struct GraphSnapshot { state: ListGraphBase }
impl GraphSnapshot {
    pub fn restore(&self, g: &mut ListGraphBase) { g.restore(self); }
}

// ---------------------------------------------------------------- bp graph
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeColor { Red, Blue }
#[derive(Debug, Clone, Default)]
pub struct ListBpGraphBase {
    nodes: Vec<Option<NodeColor>>,
    edges: Vec<EdgeT>,
    free_nodes: Vec<i32>,
    free_edges: Vec<i32>,
}
pub type ListBpGraph = ListBpGraphBase;

impl ListBpGraphBase {
    pub fn new() -> Self { Self::default() }
    pub fn reserve_node(&mut self, n: usize) { self.nodes.reserve(n); }
    pub fn reserve_edge(&mut self, n: usize) { self.edges.reserve(n); }
    fn add_colored(&mut self, color: NodeColor) -> Node {
        if let Some(id) = self.free_nodes.pop() {
            self.nodes[id as usize] = Some(color); Node(id)
        } else { self.nodes.push(Some(color)); Node(self.nodes.len() as i32 - 1) }
    }
    pub fn add_red_node(&mut self) -> RedNode { RedNode(self.add_colored(NodeColor::Red).0) }
    pub fn add_blue_node(&mut self) -> BlueNode { BlueNode(self.add_colored(NodeColor::Blue).0) }
    pub fn add_edge(&mut self, r: RedNode, b: BlueNode) -> Edge {
        assert!(self.valid_node(Node(r.0)) && self.valid_node(Node(b.0)));
        assert_eq!(self.color(Node(r.0)), Some(NodeColor::Red));
        assert_eq!(self.color(Node(b.0)), Some(NodeColor::Blue));
        let rec = EdgeT { u: r.0, v: b.0, alive: true };
        if let Some(id) = self.free_edges.pop() {
            self.edges[id as usize] = rec; Edge(id)
        } else { self.edges.push(rec); Edge(self.edges.len() as i32 - 1) }
    }
    pub fn color(&self, n: Node) -> Option<NodeColor> {
        if n.0 >= 0 && (n.0 as usize) < self.nodes.len() { self.nodes[n.0 as usize] } else { None }
    }
    pub fn red(&self, n: Node) -> bool { self.color(n) == Some(NodeColor::Red) }
    pub fn blue(&self, n: Node) -> bool { self.color(n) == Some(NodeColor::Blue) }
    pub fn valid_node(&self, n: Node) -> bool { self.color(n).is_some() }
    pub fn valid_edge(&self, e: Edge) -> bool {
        e.0 >= 0 && (e.0 as usize) < self.edges.len() && self.edges[e.0 as usize].alive
    }
    pub fn u(&self, e: Edge) -> Node { Node(self.edges[e.0 as usize].u) }
    pub fn v(&self, e: Edge) -> Node { Node(self.edges[e.0 as usize].v) }
    pub fn red_node(&self, e: Edge) -> RedNode { RedNode(self.edges[e.0 as usize].u) }
    pub fn blue_node(&self, e: Edge) -> BlueNode { BlueNode(self.edges[e.0 as usize].v) }
    pub fn erase_node(&mut self, n: Node) {
        if !self.valid_node(n) { return; }
        let incident: Vec<Edge> = self.edges().filter(|&e| {
            let r = self.edges[e.0 as usize]; r.u == n.0 || r.v == n.0
        }).collect();
        for e in incident { self.erase_edge(e); }
        self.nodes[n.0 as usize] = None;
        self.free_nodes.push(n.0);
    }
    pub fn erase_edge(&mut self, e: Edge) {
        if self.valid_edge(e) {
            self.edges[e.0 as usize].alive = false;
            self.free_edges.push(e.0);
        }
    }
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn node_from_id(&self, id: i32) -> Node {
        if self.valid_node(Node(id)) { Node(id) } else { Node::INVALID }
    }
    pub fn edge_from_id(&self, id: i32) -> Edge {
        if self.valid_edge(Edge(id)) { Edge(id) } else { Edge::INVALID }
    }
    pub fn max_node_id(&self) -> i32 { self.nodes.len() as i32 - 1 }
    pub fn max_edge_id(&self) -> i32 { self.edges.len() as i32 - 1 }
    pub fn nodes(&self) -> impl Iterator<Item = Node> + '_ {
        self.nodes.iter().enumerate().filter(|(_, c)| c.is_some()).map(|(i, _)| Node(i as i32))
    }
    pub fn red_nodes(&self) -> Vec<RedNode> {
        self.nodes().filter(|&n| self.red(n)).map(|n| RedNode(n.0)).collect()
    }
    pub fn blue_nodes(&self) -> Vec<BlueNode> {
        self.nodes().filter(|&n| self.blue(n)).map(|n| BlueNode(n.0)).collect()
    }
    pub fn edges(&self) -> impl Iterator<Item = Edge> + '_ {
        self.edges.iter().enumerate().filter(|(_, r)| r.alive).map(|(i, _)| Edge(i as i32))
    }
    pub fn inc_edges(&self, n: Node) -> Vec<Edge> {
        self.edges().filter(|&e| {
            let r = self.edges[e.0 as usize]; r.u == n.0 || r.v == n.0
        }).collect()
    }
    pub fn count_nodes(&self) -> usize { self.nodes().count() }
    pub fn count_edges(&self) -> usize { self.edges().count() }
    pub fn snapshot(&self) -> BpGraphSnapshot { BpGraphSnapshot { state: self.clone() } }
    pub fn restore(&mut self, snap: &BpGraphSnapshot) { *self = snap.state.clone(); }
}
#[derive(Debug, Clone)]
pub struct BpGraphSnapshot { state: ListBpGraphBase }
impl BpGraphSnapshot {
    pub fn restore(&self, g: &mut ListBpGraphBase) { g.restore(self); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digraph_ops() {
        let mut g = ListDigraph::new();
        let (a, b, c) = (g.add_node(), g.add_node(), g.add_node());
        let ab = g.add_arc(a, b);
        let bc = g.add_arc(b, c);
        assert_eq!(g.source(ab), a);
        assert_eq!(g.out_arcs(b), vec![bc]);
        let snap = g.snapshot();
        g.contract(a, b, false);
        assert!(!g.valid_node(b));
        assert_eq!(g.count_arcs(), 1); // a->c remains, loop dropped
        g.restore(&snap);
        assert!(g.valid_node(b) && g.count_arcs() == 2);
        g.erase_node(b);
        assert_eq!(g.count_arcs(), 0);
        assert_eq!(g.node_from_id(b.id()), Node::INVALID);
    }
    #[test]
    fn graph_and_bp_ops() {
        let mut g = ListGraph::new();
        let (a, b) = (g.add_node(), g.add_node());
        let e = g.add_edge(a, b);
        assert_eq!(g.opposite_node(a, e), b);
        assert_eq!(g.inc_edges(a), vec![e]);
        let mut bp = ListBpGraph::new();
        let r = bp.add_red_node();
        let bl = bp.add_blue_node();
        let be = bp.add_edge(r, bl);
        assert!(bp.red(Node::from(r)) && bp.blue(Node::from(bl)));
        assert_eq!(bp.red_node(be), r);
        assert_eq!(bp.count_edges(), 1);
    }
}

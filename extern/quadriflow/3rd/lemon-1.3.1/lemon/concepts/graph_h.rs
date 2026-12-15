//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/graph.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! The concept of undirected graphs: node/edge/arc item types, their
//! iterators, id mapping, direction handling and item maps. In Rust the
//! concept becomes traits over plain `usize` item ids, plus a concrete
//! [`SimpleGraph`] satisfying them. Every undirected edge exposes two
//! opposite arcs (`2*e` forward, `2*e+1` backward), as in LEMON.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/graph.h";
pub const ORIGINAL_LINES: u32 = 788;
pub const STATUS: &str =
    "written-partial: C++ concept-check template machinery (Constraints/checkConcept) replaced by Rust traits";

pub type Node = usize;
pub type Edge = usize;
pub type Arc = usize;
pub const INVALID: usize = usize::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

/// The undirected-graph concept.
pub trait GraphConcept {
    fn node_count(&self) -> usize;
    fn edge_count(&self) -> usize;
    fn arc_count(&self) -> usize {
        2 * self.edge_count()
    }
    fn edge_ends(&self, e: Edge) -> (Node, Node);
    fn u(&self, e: Edge) -> Node {
        self.edge_ends(e).0
    }
    fn v(&self, e: Edge) -> Node {
        self.edge_ends(e).1
    }
    fn source(&self, a: Arc) -> Node;
    fn target(&self, a: Arc) -> Node;
    fn id_of_node(&self, n: Node) -> i64 {
        n as i64
    }
    fn id_of_edge(&self, e: Edge) -> i64 {
        e as i64
    }
    fn id_of_arc(&self, a: Arc) -> i64 {
        a as i64
    }
    fn node_from_id(&self, id: i64) -> Option<Node> {
        usize::try_from(id).ok().filter(|&n| n < self.node_count())
    }
    fn edge_from_id(&self, id: i64) -> Option<Edge> {
        usize::try_from(id).ok().filter(|&e| e < self.edge_count())
    }
    fn arc_from_id(&self, id: i64) -> Option<Arc> {
        usize::try_from(id).ok().filter(|&a| a < self.arc_count())
    }
    fn max_node_id(&self) -> i64 {
        self.node_count() as i64 - 1
    }
    fn max_edge_id(&self) -> i64 {
        self.edge_count() as i64 - 1
    }
    fn max_arc_id(&self) -> i64 {
        self.arc_count() as i64 - 1
    }
    fn direct(&self, e: Edge, n: Node, dir: Direction) -> Option<Arc>;
    fn direction(&self, a: Arc) -> Direction {
        if a % 2 == 0 {
            Direction::Forward
        } else {
            Direction::Backward
        }
    }
    fn opposite_arc(&self, a: Arc) -> Arc {
        a ^ 1
    }
    fn opposite_node(&self, n: Node, e: Edge) -> Option<Node> {
        let (u, v) = self.edge_ends(e);
        if n == u {
            Some(v)
        } else if n == v {
            Some(u)
        } else {
            None
        }
    }
    fn nodes(&self) -> Vec<Node> {
        (0..self.node_count()).collect()
    }
    fn edges(&self) -> Vec<Edge> {
        (0..self.edge_count()).collect()
    }
    fn arcs(&self) -> Vec<Arc> {
        (0..self.arc_count()).collect()
    }
    fn out_arcs(&self, n: Node) -> Vec<Arc>;
    fn in_arcs(&self, n: Node) -> Vec<Arc>;
    fn inc_edges(&self, n: Node) -> Vec<Edge>;
}

/// LEMON-style forward iterator over a collected item list.
#[derive(Clone, Debug)]
pub struct ItemIt {
    items: Vec<usize>,
    pos: usize,
}
impl ItemIt {
    pub fn new(items: Vec<usize>) -> Self {
        Self { items, pos: 0 }
    }
    pub fn invalid() -> Self {
        Self::new(Vec::new())
    }
    pub fn current(&self) -> Option<usize> {
        self.items.get(self.pos).copied()
    }
    pub fn advance(&mut self) -> Option<usize> {
        self.pos += 1;
        self.current()
    }
    pub fn is_valid(&self) -> bool {
        self.current().is_some()
    }
}
impl Iterator for ItemIt {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        let c = self.current();
        self.pos += 1;
        c
    }
}
pub type NodeIt = ItemIt;
pub type EdgeIt = ItemIt;
pub type ArcIt = ItemIt;
pub type IncEdgeIt = ItemIt;
pub type OutArcIt = ItemIt;
pub type InArcIt = ItemIt;

/// Item map: values indexed by item id, grown on demand.
#[derive(Clone, Debug)]
pub struct ItemMap<T: Clone> {
    values: Vec<T>,
    default: T,
}
impl<T: Clone> ItemMap<T> {
    pub fn new(size: usize, default: T) -> Self {
        Self {
            values: vec![default.clone(); size],
            default,
        }
    }
    pub fn get(&self, item: usize) -> &T {
        self.values.get(item).unwrap_or(&self.default)
    }
    pub fn set(&mut self, item: usize, value: T) {
        if item >= self.values.len() {
            self.values.resize(item + 1, self.default.clone());
        }
        self.values[item] = value;
    }
    pub fn resize(&mut self, size: usize) {
        self.values.resize(size, self.default.clone());
    }
    pub fn as_slice(&self) -> &[T] {
        &self.values
    }
}
pub type NodeMap<T> = ItemMap<T>;
pub type EdgeMap<T> = ItemMap<T>;
pub type ArcMap<T> = ItemMap<T>;

/// Concrete graph satisfying the concept.
#[derive(Clone, Debug, Default)]
pub struct SimpleGraph {
    pub nodes: usize,
    pub edges: Vec<(Node, Node)>,
}
impl SimpleGraph {
    pub fn new(nodes: usize) -> Self {
        Self {
            nodes,
            edges: Vec::new(),
        }
    }
    pub fn add_node(&mut self) -> Node {
        let n = self.nodes;
        self.nodes += 1;
        n
    }
    pub fn add_edge(&mut self, u: Node, v: Node) -> Edge {
        assert!(u < self.nodes && v < self.nodes, "endpoint out of range");
        self.edges.push((u, v));
        self.edges.len() - 1
    }
    pub fn node_it(&self) -> NodeIt {
        ItemIt::new(self.nodes())
    }
    pub fn edge_it(&self) -> EdgeIt {
        ItemIt::new(self.edges())
    }
    pub fn arc_it(&self) -> ArcIt {
        ItemIt::new(self.arcs())
    }
    pub fn out_arc_it(&self, n: Node) -> OutArcIt {
        ItemIt::new(self.out_arcs(n))
    }
    pub fn in_arc_it(&self, n: Node) -> InArcIt {
        ItemIt::new(self.in_arcs(n))
    }
    pub fn inc_edge_it(&self, n: Node) -> IncEdgeIt {
        ItemIt::new(self.inc_edges(n))
    }
    /// Consistency check standing in for the C++ `Constraints` class.
    pub fn check_constraints(&self) -> bool {
        for (e, &(u, v)) in self.edges.iter().enumerate() {
            if u >= self.nodes || v >= self.nodes {
                return false;
            }
            let (f, b) = (2 * e, 2 * e + 1);
            if self.source(f) != u
                || self.target(f) != v
                || self.source(b) != v
                || self.target(b) != u
                || self.opposite_arc(f) != b
            {
                return false;
            }
        }
        true
    }
}
impl GraphConcept for SimpleGraph {
    fn node_count(&self) -> usize {
        self.nodes
    }
    fn edge_count(&self) -> usize {
        self.edges.len()
    }
    fn edge_ends(&self, e: Edge) -> (Node, Node) {
        self.edges[e]
    }
    fn source(&self, a: Arc) -> Node {
        let (u, v) = self.edges[a / 2];
        if a % 2 == 0 { u } else { v }
    }
    fn target(&self, a: Arc) -> Node {
        let (u, v) = self.edges[a / 2];
        if a % 2 == 0 { v } else { u }
    }
    fn direct(&self, e: Edge, n: Node, dir: Direction) -> Option<Arc> {
        let (u, v) = self.edges[e];
        match dir {
            Direction::Forward if n == u => Some(2 * e),
            Direction::Forward if n == v => Some(2 * e + 1),
            Direction::Backward if n == v => Some(2 * e),
            Direction::Backward if n == u => Some(2 * e + 1),
            _ => None,
        }
    }
    fn out_arcs(&self, n: Node) -> Vec<Arc> {
        (0..self.arc_count())
            .filter(|&a| self.source(a) == n)
            .collect()
    }
    fn in_arcs(&self, n: Node) -> Vec<Arc> {
        (0..self.arc_count())
            .filter(|&a| self.target(a) == n)
            .collect()
    }
    fn inc_edges(&self, n: Node) -> Vec<Edge> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, &(u, v))| u == n || v == n)
            .map(|(e, _)| e)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arcs_mirror_edges() {
        let mut g = SimpleGraph::new(3);
        let e = g.add_edge(0, 1);
        g.add_edge(1, 2);
        assert!(g.check_constraints());
        assert_eq!(g.arc_count(), 4);
        assert_eq!(g.opposite_node(0, e), Some(1));
        assert_eq!(g.out_arcs(1), vec![3, 2]);
        assert_eq!(g.direct(e, 1, Direction::Forward), Some(1));
        assert_eq!(g.max_arc_id(), 3);
        assert_eq!(g.node_from_id(9), None);
        let mut m: NodeMap<i32> = ItemMap::new(3, -1);
        m.set(2, 7);
        assert_eq!(*m.get(2), 7);
        assert_eq!(g.node_it().count(), 3);
    }
}

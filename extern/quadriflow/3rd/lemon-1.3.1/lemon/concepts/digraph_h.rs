//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/digraph.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Original is a compile-time concept (documentation + Constraints
//! template). Here: the Digraph trait with the same required surface,
//! a concrete index digraph satisfying it, and runtime constraint checks.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/digraph.h";
pub const ORIGINAL_LINES: u32 = 491;
pub const STATUS: &str = "written-partial: C++ concept Constraints template replaced by Rust trait + runtime checks";
pub type Node = usize;
pub type Arc = usize;
pub const INVALID: i32 = -1;
/// The digraph concept: nodes, arcs, iteration, ids, maps.
pub trait Digraph {
    fn node_num(&self) -> usize;
    fn arc_num(&self) -> usize;
    fn max_node_id(&self) -> i32;
    fn max_arc_id(&self) -> i32;
    fn valid_node(&self, n: Node) -> bool;
    fn valid_arc(&self, a: Arc) -> bool;
    fn source(&self, a: Arc) -> Node;
    fn target(&self, a: Arc) -> Node;
    fn opposite_node(&self, n: Node, a: Arc) -> Option<Node> {
        if n == self.source(a) { Some(self.target(a)) }
        else if n == self.target(a) { Some(self.source(a)) }
        else { None }
    }
    fn node_it(&self) -> Vec<Node>;
    fn arc_it(&self) -> Vec<Arc>;
    fn out_arc_it(&self, n: Node) -> Vec<Arc>;
    fn in_arc_it(&self, n: Node) -> Vec<Arc>;
    fn node_from_id(&self, id: i32) -> Option<Node> {
        if id >= 0 && self.valid_node(id as usize) { Some(id as usize) } else { None }
    }
    fn arc_from_id(&self, id: i32) -> Option<Arc> {
        if id >= 0 && self.valid_arc(id as usize) { Some(id as usize) } else { None }
    }
    fn id_node(&self, n: Node) -> i32 { n as i32 }
    fn id_arc(&self, a: Arc) -> i32 { a as i32 }
    fn find_arc(&self, from: Node, to: Node) -> Option<Arc> {
        self.out_arc_it(from).into_iter().find(|&a| self.target(a) == to)
    }
    fn out_degree(&self, n: Node) -> usize { self.out_arc_it(n).len() }
    fn in_degree(&self, n: Node) -> usize { self.in_arc_it(n).len() }
}
/// Dense node/arc maps (concept NodeMap/ArcMap).
#[derive(Debug, Clone, PartialEq)]
pub struct NodeMap<V> { pub data: Vec<V> }
#[derive(Debug, Clone, PartialEq)]
pub struct ArcMap<V> { pub data: Vec<V> }
impl<V: Clone> NodeMap<V> {
    pub fn new<G: Digraph>(g: &G, v: V) -> Self {
        Self { data: vec![v; (g.max_node_id() + 1).max(0) as usize] }
    }
    pub fn get(&self, n: Node) -> &V { &self.data[n] }
    pub fn set(&mut self, n: Node, v: V) { self.data[n] = v; }
}
impl<V: Clone> ArcMap<V> {
    pub fn new<G: Digraph>(g: &G, v: V) -> Self {
        Self { data: vec![v; (g.max_arc_id() + 1).max(0) as usize] }
    }
    pub fn get(&self, a: Arc) -> &V { &self.data[a] }
    pub fn set(&mut self, a: Arc, v: V) { self.data[a] = v; }
}
/// Concrete digraph satisfying the concept (also the Constraints witness).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConceptDigraph {
    node_alive: Vec<bool>,
    arcs: Vec<(Node, Node)>,
    arc_alive: Vec<bool>,
}
impl ConceptDigraph {
    pub fn new() -> Self { Self::default() }
    pub fn add_node(&mut self) -> Node { self.node_alive.push(true); self.node_alive.len() - 1 }
    pub fn add_arc(&mut self, from: Node, to: Node) -> Arc {
        assert!(self.valid_node(from) && self.valid_node(to));
        self.arcs.push((from, to)); self.arc_alive.push(true); self.arcs.len() - 1
    }
    pub fn erase_node(&mut self, n: Node) {
        for a in 0..self.arcs.len() {
            if self.arcs[a].0 == n || self.arcs[a].1 == n { self.arc_alive[a] = false; }
        }
        if n < self.node_alive.len() { self.node_alive[n] = false; }
    }
    pub fn erase_arc(&mut self, a: Arc) { if a < self.arc_alive.len() { self.arc_alive[a] = false; } }
    pub fn clear(&mut self) { *self = Self::new(); }
}
impl Digraph for ConceptDigraph {
    fn node_num(&self) -> usize { self.node_alive.iter().filter(|a| **a).count() }
    fn arc_num(&self) -> usize { self.arc_alive.iter().filter(|a| **a).count() }
    fn max_node_id(&self) -> i32 { self.node_alive.len() as i32 - 1 }
    fn max_arc_id(&self) -> i32 { self.arcs.len() as i32 - 1 }
    fn valid_node(&self, n: Node) -> bool { self.node_alive.get(n) == Some(&true) }
    fn valid_arc(&self, a: Arc) -> bool { self.arc_alive.get(a) == Some(&true) }
    fn source(&self, a: Arc) -> Node { self.arcs[a].0 }
    fn target(&self, a: Arc) -> Node { self.arcs[a].1 }
    fn node_it(&self) -> Vec<Node> {
        self.node_alive.iter().enumerate().filter(|(_, a)| **a).map(|(i, _)| i).collect()
    }
    fn arc_it(&self) -> Vec<Arc> {
        self.arc_alive.iter().enumerate().filter(|(_, a)| **a).map(|(i, _)| i).collect()
    }
    fn out_arc_it(&self, n: Node) -> Vec<Arc> {
        self.arc_it().into_iter().filter(|&a| self.arcs[a].0 == n).collect()
    }
    fn in_arc_it(&self, n: Node) -> Vec<Arc> {
        self.arc_it().into_iter().filter(|&a| self.arcs[a].1 == n).collect()
    }
}
/// Runtime form of Constraints<G>: structural invariants of the concept.
pub fn check_constraints<G: Digraph>(g: &G) -> Result<(), &'static str> {
    if g.node_it().len() != g.node_num() { return Err("node iteration count"); }
    if g.arc_it().len() != g.arc_num() { return Err("arc iteration count"); }
    for a in g.arc_it() {
        if !g.valid_node(g.source(a)) || !g.valid_node(g.target(a)) {
            return Err("arc endpoint invalid");
        }
        if g.arc_from_id(g.id_arc(a)) != Some(a) { return Err("arc id roundtrip"); }
        if !g.out_arc_it(g.source(a)).contains(&a) { return Err("out-arc iteration"); }
        if !g.in_arc_it(g.target(a)).contains(&a) { return Err("in-arc iteration"); }
    }
    for n in g.node_it() {
        if g.node_from_id(g.id_node(n)) != Some(n) { return Err("node id roundtrip"); }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concept_digraph() {
        let mut g = ConceptDigraph::new();
        let a = g.add_node(); let b = g.add_node(); let c = g.add_node();
        g.add_arc(a, b); g.add_arc(b, c); g.add_arc(a, c);
        assert_eq!(check_constraints(&g), Ok(()));
        assert_eq!(g.out_degree(a), 2);
        assert!(g.find_arc(a, c).is_some());
        let mut nm = NodeMap::new(&g, 0i32);
        nm.set(b, 7);
        assert_eq!(*nm.get(b), 7);
        g.erase_node(b);
        assert_eq!(g.arc_num(), 1);
        assert_eq!(check_constraints(&g), Ok(()));
    }
}

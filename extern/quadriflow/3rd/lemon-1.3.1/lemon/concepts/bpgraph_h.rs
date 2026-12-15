//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/bpgraph.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Bipartite graph concept: red/blue nodes, edges, arc view (red->blue
//! and blue->red), maps. Trait + concrete witness + runtime checks.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/bpgraph.h";
pub const ORIGINAL_LINES: u32 = 1029;
pub const STATUS: &str = "written-partial: C++ concept Constraints template replaced by Rust trait + runtime checks";
/// Node identity: (is_red, index within colour class).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Node { pub red: bool, pub id: usize }
impl Node {
    pub fn red(id: usize) -> Self { Self { red: true, id } }
    pub fn blue(id: usize) -> Self { Self { red: false, id } }
}
pub type RedNode = usize;
pub type BlueNode = usize;
pub type Edge = usize;
/// Arc view of an edge: direction flag (true = red->blue).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Arc { pub edge: Edge, pub forward: bool }
pub trait BpGraph {
    fn red_num(&self) -> usize;
    fn blue_num(&self) -> usize;
    fn node_num(&self) -> usize { self.red_num() + self.blue_num() }
    fn edge_num(&self) -> usize;
    fn arc_num(&self) -> usize { 2 * self.edge_num() }
    fn max_red_id(&self) -> i32;
    fn max_blue_id(&self) -> i32;
    fn max_edge_id(&self) -> i32;
    fn valid_red(&self, n: RedNode) -> bool;
    fn valid_blue(&self, n: BlueNode) -> bool;
    fn valid_edge(&self, e: Edge) -> bool;
    fn valid_node(&self, n: Node) -> bool {
        if n.red { self.valid_red(n.id) } else { self.valid_blue(n.id) }
    }
    fn red_node(&self, e: Edge) -> RedNode;
    fn blue_node(&self, e: Edge) -> BlueNode;
    fn u(&self, e: Edge) -> Node { Node::red(self.red_node(e)) }
    fn v(&self, e: Edge) -> Node { Node::blue(self.blue_node(e)) }
    fn opposite_node(&self, n: Node, e: Edge) -> Option<Node> {
        if n == self.u(e) { Some(self.v(e)) }
        else if n == self.v(e) { Some(self.u(e)) }
        else { None }
    }
    fn source(&self, a: Arc) -> Node { if a.forward { self.u(a.edge) } else { self.v(a.edge) } }
    fn target(&self, a: Arc) -> Node { if a.forward { self.v(a.edge) } else { self.u(a.edge) } }
    fn red_node_it(&self) -> Vec<RedNode>;
    fn blue_node_it(&self) -> Vec<BlueNode>;
    fn node_it(&self) -> Vec<Node> {
        self.red_node_it().into_iter().map(Node::red)
            .chain(self.blue_node_it().into_iter().map(Node::blue)).collect()
    }
    fn edge_it(&self) -> Vec<Edge>;
    fn arc_it(&self) -> Vec<Arc> {
        self.edge_it().into_iter()
            .flat_map(|e| [Arc { edge: e, forward: true }, Arc { edge: e, forward: false }])
            .collect()
    }
    fn inc_edge_it(&self, n: Node) -> Vec<Edge>;
    fn out_arc_it(&self, n: Node) -> Vec<Arc> {
        self.inc_edge_it(n).into_iter()
            .map(|e| Arc { edge: e, forward: n.red }).collect()
    }
    fn in_arc_it(&self, n: Node) -> Vec<Arc> {
        self.inc_edge_it(n).into_iter()
            .map(|e| Arc { edge: e, forward: !n.red }).collect()
    }
    fn find_edge(&self, red: RedNode, blue: BlueNode) -> Option<Edge> {
        self.inc_edge_it(Node::red(red)).into_iter().find(|&e| self.blue_node(e) == blue)
    }
    fn degree(&self, n: Node) -> usize { self.inc_edge_it(n).len() }
}
#[derive(Debug, Clone, PartialEq)]
pub struct RedNodeMap<V> { pub data: Vec<V> }
#[derive(Debug, Clone, PartialEq)]
pub struct BlueNodeMap<V> { pub data: Vec<V> }
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeMap<V> { pub data: Vec<V> }
#[derive(Debug, Clone, PartialEq)]
pub struct NodeMap<V> { pub red: Vec<V>, pub blue: Vec<V> }
impl<V: Clone> RedNodeMap<V> {
    pub fn new<G: BpGraph>(g: &G, v: V) -> Self { Self { data: vec![v; (g.max_red_id() + 1).max(0) as usize] } }
    pub fn get(&self, n: RedNode) -> &V { &self.data[n] }
    pub fn set(&mut self, n: RedNode, v: V) { self.data[n] = v; }
}
impl<V: Clone> BlueNodeMap<V> {
    pub fn new<G: BpGraph>(g: &G, v: V) -> Self { Self { data: vec![v; (g.max_blue_id() + 1).max(0) as usize] } }
    pub fn get(&self, n: BlueNode) -> &V { &self.data[n] }
    pub fn set(&mut self, n: BlueNode, v: V) { self.data[n] = v; }
}
impl<V: Clone> EdgeMap<V> {
    pub fn new<G: BpGraph>(g: &G, v: V) -> Self { Self { data: vec![v; (g.max_edge_id() + 1).max(0) as usize] } }
    pub fn get(&self, e: Edge) -> &V { &self.data[e] }
    pub fn set(&mut self, e: Edge, v: V) { self.data[e] = v; }
}
impl<V: Clone> NodeMap<V> {
    pub fn new<G: BpGraph>(g: &G, v: V) -> Self {
        Self { red: vec![v.clone(); (g.max_red_id() + 1).max(0) as usize],
               blue: vec![v; (g.max_blue_id() + 1).max(0) as usize] }
    }
    pub fn get(&self, n: Node) -> &V { if n.red { &self.red[n.id] } else { &self.blue[n.id] } }
    pub fn set(&mut self, n: Node, v: V) {
        if n.red { self.red[n.id] = v; } else { self.blue[n.id] = v; }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConceptBpGraph {
    red_alive: Vec<bool>,
    blue_alive: Vec<bool>,
    edges: Vec<(RedNode, BlueNode)>,
    edge_alive: Vec<bool>,
}
impl ConceptBpGraph {
    pub fn new() -> Self { Self::default() }
    pub fn add_red_node(&mut self) -> RedNode { self.red_alive.push(true); self.red_alive.len() - 1 }
    pub fn add_blue_node(&mut self) -> BlueNode { self.blue_alive.push(true); self.blue_alive.len() - 1 }
    pub fn add_edge(&mut self, r: RedNode, b: BlueNode) -> Edge {
        assert!(self.valid_red(r) && self.valid_blue(b));
        self.edges.push((r, b)); self.edge_alive.push(true); self.edges.len() - 1
    }
    pub fn erase_red_node(&mut self, n: RedNode) {
        for e in 0..self.edges.len() { if self.edges[e].0 == n { self.edge_alive[e] = false; } }
        if n < self.red_alive.len() { self.red_alive[n] = false; }
    }
    pub fn erase_blue_node(&mut self, n: BlueNode) {
        for e in 0..self.edges.len() { if self.edges[e].1 == n { self.edge_alive[e] = false; } }
        if n < self.blue_alive.len() { self.blue_alive[n] = false; }
    }
    pub fn erase_edge(&mut self, e: Edge) { if e < self.edge_alive.len() { self.edge_alive[e] = false; } }
    pub fn clear(&mut self) { *self = Self::new(); }
}
impl BpGraph for ConceptBpGraph {
    fn red_num(&self) -> usize { self.red_alive.iter().filter(|a| **a).count() }
    fn blue_num(&self) -> usize { self.blue_alive.iter().filter(|a| **a).count() }
    fn edge_num(&self) -> usize { self.edge_alive.iter().filter(|a| **a).count() }
    fn max_red_id(&self) -> i32 { self.red_alive.len() as i32 - 1 }
    fn max_blue_id(&self) -> i32 { self.blue_alive.len() as i32 - 1 }
    fn max_edge_id(&self) -> i32 { self.edges.len() as i32 - 1 }
    fn valid_red(&self, n: RedNode) -> bool { self.red_alive.get(n) == Some(&true) }
    fn valid_blue(&self, n: BlueNode) -> bool { self.blue_alive.get(n) == Some(&true) }
    fn valid_edge(&self, e: Edge) -> bool { self.edge_alive.get(e) == Some(&true) }
    fn red_node(&self, e: Edge) -> RedNode { self.edges[e].0 }
    fn blue_node(&self, e: Edge) -> BlueNode { self.edges[e].1 }
    fn red_node_it(&self) -> Vec<RedNode> {
        self.red_alive.iter().enumerate().filter(|(_, a)| **a).map(|(i, _)| i).collect()
    }
    fn blue_node_it(&self) -> Vec<BlueNode> {
        self.blue_alive.iter().enumerate().filter(|(_, a)| **a).map(|(i, _)| i).collect()
    }
    fn edge_it(&self) -> Vec<Edge> {
        self.edge_alive.iter().enumerate().filter(|(_, a)| **a).map(|(i, _)| i).collect()
    }
    fn inc_edge_it(&self, n: Node) -> Vec<Edge> {
        self.edge_it().into_iter().filter(|&e| {
            if n.red { self.edges[e].0 == n.id } else { self.edges[e].1 == n.id }
        }).collect()
    }
}
pub fn check_constraints<G: BpGraph>(g: &G) -> Result<(), &'static str> {
    if g.node_it().len() != g.node_num() { return Err("node count"); }
    if g.arc_it().len() != g.arc_num() { return Err("arc count"); }
    for e in g.edge_it() {
        if !g.valid_red(g.red_node(e)) || !g.valid_blue(g.blue_node(e)) {
            return Err("edge endpoint colour/validity");
        }
        if g.opposite_node(g.u(e), e) != Some(g.v(e)) { return Err("opposite node"); }
        if !g.inc_edge_it(g.u(e)).contains(&e) || !g.inc_edge_it(g.v(e)).contains(&e) {
            return Err("incident iteration");
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concept_bpgraph() {
        let mut g = ConceptBpGraph::new();
        let r0 = g.add_red_node(); let r1 = g.add_red_node();
        let b0 = g.add_blue_node(); let b1 = g.add_blue_node();
        g.add_edge(r0, b0); g.add_edge(r0, b1); g.add_edge(r1, b1);
        assert_eq!(check_constraints(&g), Ok(()));
        assert_eq!(g.degree(Node::red(r0)), 2);
        assert_eq!(g.arc_num(), 6);
        assert!(g.find_edge(r1, b1).is_some());
        assert!(g.find_edge(r1, b0).is_none());
        let mut nm = NodeMap::new(&g, 0i32);
        nm.set(Node::blue(b1), 5);
        assert_eq!(*nm.get(Node::blue(b1)), 5);
        g.erase_blue_node(b1);
        assert_eq!(g.edge_num(), 1);
        assert_eq!(check_constraints(&g), Ok(()));
    }
}

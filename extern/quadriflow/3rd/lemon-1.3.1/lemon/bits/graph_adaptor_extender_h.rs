//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/graph_adaptor_extender.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Extenders that add full iterator/map interface (NodeIt, ArcIt,
//! OutArcIt, InArcIt, EdgeIt, IncEdgeIt, opposite/direction, id
//! conversions) on top of a base adaptor exposing node/arc lists.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/graph_adaptor_extender.h";
pub const ORIGINAL_LINES: u32 = 401;
pub const STATUS: &str = "written-partial: CRTP extender templates replaced by concrete extender structs over plain node/arc/edge lists; notifier-backed maps replaced by dense Vec maps";
/// Base digraph data an adaptor exposes: live nodes and arcs
/// (arc id = index, endpoints as node ids).
#[derive(Debug, Clone, Default)]
pub struct DigraphBase {
    pub nodes: Vec<usize>,
    pub arcs: Vec<(usize, usize)>,
}
/// `DigraphAdaptorExtender`: full digraph interface over the base.
#[derive(Debug, Clone, Default)]
pub struct DigraphAdaptorExtender {
    pub base: DigraphBase,
}
impl DigraphAdaptorExtender {
    pub fn new(nodes: Vec<usize>, arcs: Vec<(usize, usize)>) -> Self {
        Self { base: DigraphBase { nodes, arcs } }
    }
    pub fn node_num(&self) -> usize { self.base.nodes.len() }
    pub fn arc_num(&self) -> usize { self.base.arcs.len() }
    pub fn max_node_id(&self) -> i32 {
        self.base.nodes.iter().max().map(|&n| n as i32).unwrap_or(-1)
    }
    pub fn max_arc_id(&self) -> i32 { self.base.arcs.len() as i32 - 1 }
    pub fn node_from_id(&self, id: usize) -> Option<usize> {
        self.base.nodes.contains(&id).then_some(id)
    }
    pub fn arc_from_id(&self, id: usize) -> Option<usize> {
        (id < self.base.arcs.len()).then_some(id)
    }
    pub fn id_of_node(&self, node: usize) -> i32 { node as i32 }
    pub fn id_of_arc(&self, arc: usize) -> i32 { arc as i32 }
    pub fn source(&self, arc: usize) -> usize { self.base.arcs[arc].0 }
    pub fn target(&self, arc: usize) -> usize { self.base.arcs[arc].1 }
    pub fn opposite_node(&self, node: usize, arc: usize) -> usize {
        let (u, v) = self.base.arcs[arc];
        if u == node { v } else { u }
    }
    pub fn nodes(&self) -> NodeIt<'_> { NodeIt { items: &self.base.nodes, pos: 0 } }
    pub fn arcs(&self) -> ArcIt { ArcIt { count: self.base.arcs.len(), pos: 0 } }
    pub fn out_arcs(&self, node: usize) -> OutArcIt<'_> {
        OutArcIt { graph: self, node, pos: 0 }
    }
    pub fn in_arcs(&self, node: usize) -> InArcIt<'_> {
        InArcIt { graph: self, node, pos: 0 }
    }
    pub fn first_out(&self, node: usize) -> Option<usize> { self.out_arcs(node).next() }
    pub fn first_in(&self, node: usize) -> Option<usize> { self.in_arcs(node).next() }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.base.arcs.iter().position(|&a| a == (u, v))
    }
    /// Dense node map sized max_id+1.
    pub fn node_map<V: Clone>(&self, value: V) -> Vec<V> {
        vec![value; (self.max_node_id() + 1).max(0) as usize]
    }
    pub fn arc_map<V: Clone>(&self, value: V) -> Vec<V> {
        vec![value; self.base.arcs.len()]
    }
}
#[derive(Debug, Clone)]
pub struct NodeIt<'a> { items: &'a [usize], pos: usize }
impl Iterator for NodeIt<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        let item = self.items.get(self.pos).copied();
        self.pos += 1;
        item
    }
}
#[derive(Debug, Clone)]
pub struct ArcIt { count: usize, pos: usize }
impl Iterator for ArcIt {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.pos < self.count { let p = self.pos; self.pos += 1; Some(p) } else { None }
    }
}
#[derive(Debug, Clone)]
pub struct OutArcIt<'a> { graph: &'a DigraphAdaptorExtender, node: usize, pos: usize }
impl Iterator for OutArcIt<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        while self.pos < self.graph.base.arcs.len() {
            let arc = self.pos;
            self.pos += 1;
            if self.graph.source(arc) == self.node { return Some(arc); }
        }
        None
    }
}
#[derive(Debug, Clone)]
pub struct InArcIt<'a> { graph: &'a DigraphAdaptorExtender, node: usize, pos: usize }
impl Iterator for InArcIt<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        while self.pos < self.graph.base.arcs.len() {
            let arc = self.pos;
            self.pos += 1;
            if self.graph.target(arc) == self.node { return Some(arc); }
        }
        None
    }
}
/// Base graph data: live nodes and undirected edges.
#[derive(Debug, Clone, Default)]
pub struct GraphBase {
    pub nodes: Vec<usize>,
    pub edges: Vec<(usize, usize)>,
}
/// `GraphAdaptorExtender`: edges plus directed arc view (arc 2e is
/// u->v, arc 2e+1 is v->u, as in LEMON graph adaptors).
#[derive(Debug, Clone, Default)]
pub struct GraphAdaptorExtender {
    pub base: GraphBase,
}
impl GraphAdaptorExtender {
    pub fn new(nodes: Vec<usize>, edges: Vec<(usize, usize)>) -> Self {
        Self { base: GraphBase { nodes, edges } }
    }
    pub fn node_num(&self) -> usize { self.base.nodes.len() }
    pub fn edge_num(&self) -> usize { self.base.edges.len() }
    pub fn arc_num(&self) -> usize { self.base.edges.len() * 2 }
    pub fn max_node_id(&self) -> i32 {
        self.base.nodes.iter().max().map(|&n| n as i32).unwrap_or(-1)
    }
    pub fn max_edge_id(&self) -> i32 { self.base.edges.len() as i32 - 1 }
    pub fn max_arc_id(&self) -> i32 { self.arc_num() as i32 - 1 }
    pub fn node_from_id(&self, id: usize) -> Option<usize> {
        self.base.nodes.contains(&id).then_some(id)
    }
    pub fn edge_from_id(&self, id: usize) -> Option<usize> {
        (id < self.base.edges.len()).then_some(id)
    }
    pub fn arc_from_id(&self, id: usize) -> Option<usize> {
        (id < self.arc_num()).then_some(id)
    }
    pub fn u(&self, edge: usize) -> usize { self.base.edges[edge].0 }
    pub fn v(&self, edge: usize) -> usize { self.base.edges[edge].1 }
    /// Arc endpoints: even arc u->v, odd arc v->u.
    pub fn source(&self, arc: usize) -> usize {
        let (u, v) = self.base.edges[arc / 2];
        if arc % 2 == 0 { u } else { v }
    }
    pub fn target(&self, arc: usize) -> usize {
        let (u, v) = self.base.edges[arc / 2];
        if arc % 2 == 0 { v } else { u }
    }
    /// The arc of `edge` leaving `node` (`direct(edge, node)`).
    pub fn direct(&self, edge: usize, node: usize) -> usize {
        if self.u(edge) == node { edge * 2 } else { edge * 2 + 1 }
    }
    pub fn opposite_arc(&self, arc: usize) -> usize { arc ^ 1 }
    pub fn opposite_node(&self, node: usize, edge: usize) -> usize {
        let (u, v) = self.base.edges[edge];
        if u == node { v } else { u }
    }
    /// True if arc direction agrees with edge orientation (u->v).
    pub fn direction(&self, arc: usize) -> bool { arc % 2 == 0 }
    pub fn nodes(&self) -> NodeIt<'_> { NodeIt { items: &self.base.nodes, pos: 0 } }
    pub fn edges(&self) -> EdgeIt { EdgeIt { count: self.base.edges.len(), pos: 0 } }
    pub fn arcs(&self) -> ArcIt { ArcIt { count: self.arc_num(), pos: 0 } }
    pub fn inc_edges(&self, node: usize) -> IncEdgeIt<'_> {
        IncEdgeIt { graph: self, node, pos: 0 }
    }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs().filter(|&a| self.source(a) == node).collect()
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs().filter(|&a| self.target(a) == node).collect()
    }
    pub fn find_edge(&self, u: usize, v: usize) -> Option<usize> {
        self.base.edges.iter().position(|&e| e == (u, v) || e == (v, u))
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.find_edge(u, v).map(|e| self.direct(e, u))
    }
    pub fn node_map<V: Clone>(&self, value: V) -> Vec<V> {
        vec![value; (self.max_node_id() + 1).max(0) as usize]
    }
    pub fn edge_map<V: Clone>(&self, value: V) -> Vec<V> {
        vec![value; self.base.edges.len()]
    }
    pub fn arc_map<V: Clone>(&self, value: V) -> Vec<V> {
        vec![value; self.arc_num()]
    }
}
#[derive(Debug, Clone)]
pub struct EdgeIt { count: usize, pos: usize }
impl Iterator for EdgeIt {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.pos < self.count { let p = self.pos; self.pos += 1; Some(p) } else { None }
    }
}
#[derive(Debug, Clone)]
pub struct IncEdgeIt<'a> { graph: &'a GraphAdaptorExtender, node: usize, pos: usize }
impl Iterator for IncEdgeIt<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        while self.pos < self.graph.base.edges.len() {
            let edge = self.pos;
            self.pos += 1;
            let (u, v) = self.graph.base.edges[edge];
            if u == self.node || v == self.node { return Some(edge); }
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digraph_extender() {
        let g = DigraphAdaptorExtender::new(vec![0, 1, 2], vec![(0, 1), (1, 2), (0, 2)]);
        assert_eq!(g.nodes().collect::<Vec<_>>(), vec![0, 1, 2]);
        assert_eq!(g.out_arcs(0).collect::<Vec<_>>(), vec![0, 2]);
        assert_eq!(g.in_arcs(2).collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(g.first_out(1), Some(1));
        assert_eq!(g.find_arc(0, 2), Some(2));
        assert_eq!(g.opposite_node(0, 2), 2);
        assert_eq!(g.max_arc_id(), 2);
        assert_eq!(g.node_map(0i32).len(), 3);
    }
    #[test]
    fn graph_extender() {
        let g = GraphAdaptorExtender::new(vec![0, 1, 2], vec![(0, 1), (1, 2)]);
        assert_eq!(g.arc_num(), 4);
        assert_eq!((g.source(0), g.target(0)), (0, 1));
        assert_eq!((g.source(1), g.target(1)), (1, 0));
        assert_eq!(g.direct(0, 1), 1);
        assert_eq!(g.opposite_arc(2), 3);
        assert!(g.direction(2) && !g.direction(3));
        assert_eq!(g.inc_edges(1).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!(g.out_arcs(1), vec![1, 2]);
        assert_eq!(g.find_arc(2, 1), Some(3));
        assert_eq!(g.edge_map(0i32).len(), 2);
    }
}

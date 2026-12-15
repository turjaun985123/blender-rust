//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/edge_set_extender.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! ArcSetExtender / EdgeSetExtender: turn a bare arc/edge set over a
//! fixed node set into a full digraph/graph interface, with add/erase/
//! clear and alteration notifications recorded as an event log.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/edge_set_extender.h";
pub const ORIGINAL_LINES: u32 = 627;
pub const STATUS: &str = "written-partial: CRTP extender templates and notifier objects replaced by concrete structs over plain lists with an event log; maps are dense Vecs";
/// Alteration events the extender would notify observers about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alteration { AddArc(usize), EraseArc(usize), AddEdge(usize), EraseEdge(usize), Clear }
/// `ArcSetExtender`: digraph interface over a mutable arc set.
#[derive(Debug, Clone)]
pub struct ArcSetExtender {
    node_count: usize,
    arcs: Vec<Option<(usize, usize)>>,
    pub events: Vec<Alteration>,
}
impl ArcSetExtender {
    pub fn new(node_count: usize) -> Self {
        Self { node_count, arcs: Vec::new(), events: Vec::new() }
    }
    pub fn with_arcs(node_count: usize, arcs: Vec<(usize, usize)>) -> Self {
        let mut s = Self::new(node_count);
        for (u, v) in arcs { s.add_arc(u, v); }
        s.events.clear();
        s
    }
    pub fn add_arc(&mut self, u: usize, v: usize) -> usize {
        assert!(u < self.node_count && v < self.node_count);
        let id = match self.arcs.iter().position(|a| a.is_none()) {
            Some(slot) => { self.arcs[slot] = Some((u, v)); slot }
            None => { self.arcs.push(Some((u, v))); self.arcs.len() - 1 }
        };
        self.events.push(Alteration::AddArc(id));
        id
    }
    pub fn erase(&mut self, arc: usize) {
        if self.arcs.get(arc).map(|a| a.is_some()).unwrap_or(false) {
            self.arcs[arc] = None;
            self.events.push(Alteration::EraseArc(arc));
        }
    }
    pub fn clear(&mut self) {
        self.arcs.clear();
        self.events.push(Alteration::Clear);
    }
    pub fn node_num(&self) -> usize { self.node_count }
    pub fn arc_num(&self) -> usize { self.arcs.iter().filter(|a| a.is_some()).count() }
    pub fn max_node_id(&self) -> i32 { self.node_count as i32 - 1 }
    pub fn max_arc_id(&self) -> i32 { self.arcs.len() as i32 - 1 }
    pub fn node_from_id(&self, id: usize) -> Option<usize> {
        (id < self.node_count).then_some(id)
    }
    pub fn arc_from_id(&self, id: usize) -> Option<usize> {
        self.arcs.get(id).and_then(|a| a.map(|_| id))
    }
    pub fn source(&self, arc: usize) -> usize { self.arcs[arc].unwrap().0 }
    pub fn target(&self, arc: usize) -> usize { self.arcs[arc].unwrap().1 }
    pub fn opposite_node(&self, node: usize, arc: usize) -> usize {
        let (u, v) = self.arcs[arc].unwrap();
        if u == node { v } else { u }
    }
    pub fn nodes(&self) -> Vec<usize> { (0..self.node_count).collect() }
    pub fn arcs(&self) -> Vec<usize> {
        self.arcs.iter().enumerate()
            .filter_map(|(i, a)| a.map(|_| i)).collect()
    }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs().into_iter().filter(|&a| self.source(a) == node).collect()
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs().into_iter().filter(|&a| self.target(a) == node).collect()
    }
    pub fn first_out(&self, node: usize) -> Option<usize> {
        self.out_arcs(node).first().copied()
    }
    pub fn first_in(&self, node: usize) -> Option<usize> {
        self.in_arcs(node).first().copied()
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.arcs.iter().position(|&a| a == Some((u, v)))
    }
    pub fn node_map<V: Clone>(&self, value: V) -> Vec<V> { vec![value; self.node_count] }
    pub fn arc_map<V: Clone>(&self, value: V) -> Vec<V> { vec![value; self.arcs.len()] }
    /// Snapshot as plain arc list (live arcs only, ids compacted).
    pub fn to_arc_list(&self) -> Vec<(usize, usize)> {
        self.arcs.iter().flatten().copied().collect()
    }
}
/// `EdgeSetExtender`: graph interface over a mutable edge set; arc
/// 2e is u->v and 2e+1 is v->u.
#[derive(Debug, Clone)]
pub struct EdgeSetExtender {
    node_count: usize,
    edges: Vec<Option<(usize, usize)>>,
    pub events: Vec<Alteration>,
}
impl EdgeSetExtender {
    pub fn new(node_count: usize) -> Self {
        Self { node_count, edges: Vec::new(), events: Vec::new() }
    }
    pub fn with_edges(node_count: usize, edges: Vec<(usize, usize)>) -> Self {
        let mut s = Self::new(node_count);
        for (u, v) in edges { s.add_edge(u, v); }
        s.events.clear();
        s
    }
    pub fn add_edge(&mut self, u: usize, v: usize) -> usize {
        assert!(u < self.node_count && v < self.node_count);
        let id = match self.edges.iter().position(|e| e.is_none()) {
            Some(slot) => { self.edges[slot] = Some((u, v)); slot }
            None => { self.edges.push(Some((u, v))); self.edges.len() - 1 }
        };
        self.events.push(Alteration::AddEdge(id));
        id
    }
    pub fn erase(&mut self, edge: usize) {
        if self.edges.get(edge).map(|e| e.is_some()).unwrap_or(false) {
            self.edges[edge] = None;
            self.events.push(Alteration::EraseEdge(edge));
        }
    }
    pub fn clear(&mut self) {
        self.edges.clear();
        self.events.push(Alteration::Clear);
    }
    pub fn node_num(&self) -> usize { self.node_count }
    pub fn edge_num(&self) -> usize { self.edges.iter().filter(|e| e.is_some()).count() }
    pub fn arc_num(&self) -> usize { self.edge_num() * 2 }
    pub fn max_node_id(&self) -> i32 { self.node_count as i32 - 1 }
    pub fn max_edge_id(&self) -> i32 { self.edges.len() as i32 - 1 }
    pub fn max_arc_id(&self) -> i32 { self.edges.len() as i32 * 2 - 1 }
    pub fn node_from_id(&self, id: usize) -> Option<usize> {
        (id < self.node_count).then_some(id)
    }
    pub fn edge_from_id(&self, id: usize) -> Option<usize> {
        self.edges.get(id).and_then(|e| e.map(|_| id))
    }
    pub fn arc_from_id(&self, id: usize) -> Option<usize> {
        self.edge_from_id(id / 2).map(|_| id)
    }
    pub fn u(&self, edge: usize) -> usize { self.edges[edge].unwrap().0 }
    pub fn v(&self, edge: usize) -> usize { self.edges[edge].unwrap().1 }
    pub fn source(&self, arc: usize) -> usize {
        let (u, v) = self.edges[arc / 2].unwrap();
        if arc % 2 == 0 { u } else { v }
    }
    pub fn target(&self, arc: usize) -> usize {
        let (u, v) = self.edges[arc / 2].unwrap();
        if arc % 2 == 0 { v } else { u }
    }
    pub fn direct(&self, edge: usize, node: usize) -> usize {
        if self.u(edge) == node { edge * 2 } else { edge * 2 + 1 }
    }
    pub fn opposite_arc(&self, arc: usize) -> usize { arc ^ 1 }
    pub fn opposite_node(&self, node: usize, edge: usize) -> usize {
        let (u, v) = self.edges[edge].unwrap();
        if u == node { v } else { u }
    }
    pub fn direction(&self, arc: usize) -> bool { arc % 2 == 0 }
    pub fn nodes(&self) -> Vec<usize> { (0..self.node_count).collect() }
    pub fn edges(&self) -> Vec<usize> {
        self.edges.iter().enumerate()
            .filter_map(|(i, e)| e.map(|_| i)).collect()
    }
    pub fn arcs(&self) -> Vec<usize> {
        self.edges().into_iter().flat_map(|e| [e * 2, e * 2 + 1]).collect()
    }
    pub fn inc_edges(&self, node: usize) -> Vec<usize> {
        self.edges().into_iter()
            .filter(|&e| self.u(e) == node || self.v(e) == node).collect()
    }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs().into_iter().filter(|&a| self.source(a) == node).collect()
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        self.arcs().into_iter().filter(|&a| self.target(a) == node).collect()
    }
    pub fn find_edge(&self, u: usize, v: usize) -> Option<usize> {
        self.edges.iter().position(|&e| e == Some((u, v)) || e == Some((v, u)))
    }
    pub fn find_arc(&self, u: usize, v: usize) -> Option<usize> {
        self.find_edge(u, v).map(|e| self.direct(e, u))
    }
    pub fn node_map<V: Clone>(&self, value: V) -> Vec<V> { vec![value; self.node_count] }
    pub fn edge_map<V: Clone>(&self, value: V) -> Vec<V> { vec![value; self.edges.len()] }
    pub fn arc_map<V: Clone>(&self, value: V) -> Vec<V> { vec![value; self.edges.len() * 2] }
    pub fn to_edge_list(&self) -> Vec<(usize, usize)> {
        self.edges.iter().flatten().copied().collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arc_set() {
        let mut s = ArcSetExtender::with_arcs(3, vec![(0, 1), (1, 2)]);
        let a = s.add_arc(0, 2);
        assert_eq!(s.arc_num(), 3);
        assert_eq!(s.out_arcs(0), vec![0, a]);
        assert_eq!(s.in_arcs(2), vec![1, a]);
        s.erase(0);
        assert_eq!(s.find_arc(0, 1), None);
        assert_eq!(s.events, vec![Alteration::AddArc(a), Alteration::EraseArc(0)]);
        let reused = s.add_arc(2, 0);
        assert_eq!(reused, 0); // freed slot reused
        s.clear();
        assert_eq!(s.arc_num(), 0);
    }
    #[test]
    fn edge_set() {
        let mut s = EdgeSetExtender::with_edges(3, vec![(0, 1), (1, 2)]);
        assert_eq!(s.arc_num(), 4);
        assert_eq!((s.source(1), s.target(1)), (1, 0));
        assert_eq!(s.inc_edges(1), vec![0, 1]);
        assert_eq!(s.out_arcs(1), vec![1, 2]);
        assert_eq!(s.find_arc(2, 1), Some(3));
        assert_eq!(s.direct(1, 2), 3);
        s.erase(0);
        assert_eq!(s.edges(), vec![1]);
        assert_eq!(s.to_edge_list(), vec![(1, 2)]);
    }
}

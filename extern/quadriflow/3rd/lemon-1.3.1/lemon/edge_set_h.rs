//! Arc/edge sets over a graph — Rust port of LEMON 1.3.1 `lemon/edge_set.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/edge_set.h";
pub const ORIGINAL_LINES: u32 = 1420;
pub const STATUS: &str = "written-partial: ArcSetExtender/EdgeSetExtender, ItemSetTraits notifiers and NodeMap template machinery not ported; List/Smart arc and edge set storage and iteration ported";

/// One stored arc with intrusive out/in adjacency links (arc ids).
#[derive(Clone, Copy, Debug)]
struct ArcRec { source: usize, target: usize, next_out: Option<usize>, next_in: Option<usize>, alive: bool }

/// Port of `ListArcSetBase`/`ListArcSet`: arcs added over a fixed node set,
/// individually erasable, with out/in adjacency iteration.
#[derive(Clone, Debug)]
pub struct ListArcSet {
    node_count: usize, arcs: Vec<ArcRec>,
    first_out: Vec<Option<usize>>, first_in: Vec<Option<usize>>,
}
impl ListArcSet {
    pub fn new(node_count: usize) -> Self {
        Self { node_count, arcs: Vec::new(),
               first_out: vec![None; node_count], first_in: vec![None; node_count] }
    }
    pub fn node_count(&self) -> usize { self.node_count }
    pub fn add_arc(&mut self, u: usize, v: usize) -> usize {
        let id = self.arcs.len();
        self.arcs.push(ArcRec { source: u, target: v,
            next_out: self.first_out[u], next_in: self.first_in[v], alive: true });
        self.first_out[u] = Some(id); self.first_in[v] = Some(id);
        id
    }
    fn unlink(&mut self, arc: usize) {
        let (u, v) = (self.arcs[arc].source, self.arcs[arc].target);
        let (no, ni) = (self.arcs[arc].next_out, self.arcs[arc].next_in);
        if self.first_out[u] == Some(arc) { self.first_out[u] = no; }
        else { let mut c = self.first_out[u];
            while let Some(a) = c { if self.arcs[a].next_out == Some(arc) { self.arcs[a].next_out = no; break; } c = self.arcs[a].next_out; } }
        if self.first_in[v] == Some(arc) { self.first_in[v] = ni; }
        else { let mut c = self.first_in[v];
            while let Some(a) = c { if self.arcs[a].next_in == Some(arc) { self.arcs[a].next_in = ni; break; } c = self.arcs[a].next_in; } }
    }
    pub fn erase(&mut self, arc: usize) {
        if arc < self.arcs.len() && self.arcs[arc].alive {
            self.unlink(arc); self.arcs[arc].alive = false;
        }
    }
    pub fn erase_node(&mut self, node: usize) {
        let doomed: Vec<usize> = self.arcs.iter().enumerate()
            .filter(|(_, a)| a.alive && (a.source == node || a.target == node))
            .map(|(i, _)| i).collect();
        for a in doomed { self.erase(a); }
    }
    pub fn clear(&mut self) {
        self.arcs.clear();
        for f in self.first_out.iter_mut().chain(self.first_in.iter_mut()) { *f = None; }
    }
    pub fn source(&self, arc: usize) -> usize { self.arcs[arc].source }
    pub fn target(&self, arc: usize) -> usize { self.arcs[arc].target }
    pub fn alive(&self, arc: usize) -> bool { arc < self.arcs.len() && self.arcs[arc].alive }
    pub fn max_arc_id(&self) -> i64 { self.arcs.len() as i64 - 1 }
    pub fn arc_count(&self) -> usize { self.arcs.iter().filter(|a| a.alive).count() }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> {
        let mut v = Vec::new(); let mut c = self.first_out[node];
        while let Some(a) = c { v.push(a); c = self.arcs[a].next_out; }
        v
    }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> {
        let mut v = Vec::new(); let mut c = self.first_in[node];
        while let Some(a) = c { v.push(a); c = self.arcs[a].next_in; }
        v
    }
    pub fn arcs(&self) -> Vec<usize> {
        self.arcs.iter().enumerate().filter(|(_, a)| a.alive).map(|(i, _)| i).collect()
    }
}

/// Port of `ListEdgeSetBase`/`ListEdgeSet`: each undirected edge is stored
/// as a pair of opposite arcs `2e` and `2e+1` (LEMON's convention).
#[derive(Clone, Debug)]
pub struct ListEdgeSet { inner: ListArcSet }
impl ListEdgeSet {
    pub fn new(node_count: usize) -> Self { Self { inner: ListArcSet::new(node_count) } }
    pub fn add_edge(&mut self, u: usize, v: usize) -> usize {
        let a = self.inner.add_arc(u, v);
        let b = self.inner.add_arc(v, u);
        debug_assert_eq!(b, a + 1);
        a / 2
    }
    pub fn erase(&mut self, edge: usize) {
        self.inner.erase(2 * edge); self.inner.erase(2 * edge + 1);
    }
    pub fn erase_node(&mut self, node: usize) { self.inner.erase_node(node); }
    pub fn clear(&mut self) { self.inner.clear(); }
    pub fn u(&self, edge: usize) -> usize { self.inner.target(2 * edge + 1) }
    pub fn v(&self, edge: usize) -> usize { self.inner.target(2 * edge) }
    /// Arc `2e` runs u->v, arc `2e+1` runs v->u.
    pub fn source(&self, arc: usize) -> usize { self.inner.source(arc) }
    pub fn target(&self, arc: usize) -> usize { self.inner.target(arc) }
    pub fn opposite_arc(&self, arc: usize) -> usize { arc ^ 1 }
    pub fn max_edge_id(&self) -> i64 { self.inner.arcs.len() as i64 / 2 - 1 }
    pub fn max_arc_id(&self) -> i64 { self.inner.max_arc_id() }
    pub fn edge_count(&self) -> usize { self.inner.arc_count() / 2 }
    pub fn out_arcs(&self, node: usize) -> Vec<usize> { self.inner.out_arcs(node) }
    pub fn in_arcs(&self, node: usize) -> Vec<usize> { self.inner.in_arcs(node) }
    /// Incident edges of `node` with direction flags (true = node is u).
    pub fn incident_edges(&self, node: usize) -> Vec<(usize, bool)> {
        self.inner.out_arcs(node).into_iter().map(|a| (a / 2, a % 2 == 0)).collect()
    }
}

/// Port of `SmartArcSetBase`/`SmartArcSet`: append-only arcs, no erase.
#[derive(Clone, Debug, Default)]
pub struct SmartArcSet { arcs: Vec<(usize, usize)> }
impl SmartArcSet {
    pub fn new() -> Self { Self::default() }
    pub fn add_arc(&mut self, u: usize, v: usize) -> usize {
        self.arcs.push((u, v)); self.arcs.len() - 1
    }
    pub fn clear(&mut self) { self.arcs.clear(); }
    pub fn source(&self, arc: usize) -> usize { self.arcs[arc].0 }
    pub fn target(&self, arc: usize) -> usize { self.arcs[arc].1 }
    pub fn arc_count(&self) -> usize { self.arcs.len() }
    pub fn max_arc_id(&self) -> i64 { self.arcs.len() as i64 - 1 }
}

/// Port of `SmartEdgeSetBase`/`SmartEdgeSet`: append-only edges as arc pairs.
#[derive(Clone, Debug, Default)]
pub struct SmartEdgeSet { arcs: Vec<(usize, usize)> }
impl SmartEdgeSet {
    pub fn new() -> Self { Self::default() }
    pub fn add_edge(&mut self, u: usize, v: usize) -> usize {
        self.arcs.push((u, v)); self.arcs.push((v, u));
        self.arcs.len() / 2 - 1
    }
    pub fn clear(&mut self) { self.arcs.clear(); }
    pub fn u(&self, edge: usize) -> usize { self.arcs[2 * edge].0 }
    pub fn v(&self, edge: usize) -> usize { self.arcs[2 * edge].1 }
    pub fn source(&self, arc: usize) -> usize { self.arcs[arc].0 }
    pub fn target(&self, arc: usize) -> usize { self.arcs[arc].1 }
    pub fn opposite_arc(&self, arc: usize) -> usize { arc ^ 1 }
    pub fn edge_count(&self) -> usize { self.arcs.len() / 2 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn list_arc_set() {
        let mut s = ListArcSet::new(3);
        let a = s.add_arc(0, 1); let b = s.add_arc(0, 2); s.add_arc(1, 2);
        assert_eq!(s.out_arcs(0).len(), 2); assert_eq!(s.in_arcs(2).len(), 2);
        s.erase(a); assert!(!s.alive(a)); assert_eq!(s.out_arcs(0), vec![b]);
        s.erase_node(2); assert_eq!(s.arc_count(), 0);
    }
    #[test] fn list_edge_set() {
        let mut s = ListEdgeSet::new(3);
        let e = s.add_edge(0, 1); s.add_edge(1, 2);
        assert_eq!((s.u(e), s.v(e)), (0, 1));
        assert_eq!(s.opposite_arc(0), 1);
        assert_eq!(s.incident_edges(1).len(), 2);
        s.erase(e); assert_eq!(s.edge_count(), 1);
        let mut sm = SmartEdgeSet::new(); let e2 = sm.add_edge(2, 0);
        assert_eq!((sm.u(e2), sm.v(e2)), (2, 0));
    }
}

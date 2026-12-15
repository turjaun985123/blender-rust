//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/graph_extender.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Original adds iterators/maps/notifiers atop a base graph via CRTP.
//! Here the three extenders own plain-index storage (alive flags +
//! endpoint lists) and provide the same iterator/map surface; ids are
//! stable, erased slots are not reused (matching LEMON id semantics).
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/graph_extender.h";
pub const ORIGINAL_LINES: u32 = 1332;
pub const STATUS: &str = "written-partial: CRTP base-graph/notifier-observer template machinery replaced by owned plain-index storage";
pub const INVALID_ID: i32 = -1;
fn live_ids(alive: &[bool]) -> Vec<usize> {
    alive.iter().enumerate().filter(|(_, a)| **a).map(|(i, _)| i).collect()
}
/// Dense map over item ids, auto-grown (extender NodeMap/ArcMap/...).
#[derive(Debug, Clone, PartialEq)]
pub struct ItemMap<V> { data: Vec<V>, default: V }
impl<V: Clone> ItemMap<V> {
    pub fn new(max_id: i32, value: V) -> Self {
        let n = if max_id < 0 { 0 } else { max_id as usize + 1 };
        Self { data: vec![value.clone(); n], default: value }
    }
    pub fn get(&self, id: usize) -> &V { &self.data[id] }
    pub fn set(&mut self, id: usize, v: V) {
        if id >= self.data.len() { self.data.resize(id + 1, self.default.clone()); }
        self.data[id] = v;
    }
    pub fn on_add(&mut self, id: usize) {
        if id >= self.data.len() { self.data.resize(id + 1, self.default.clone()); }
    }
    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
}
pub type NodeMap<V> = ItemMap<V>;
pub type ArcMap<V> = ItemMap<V>;
pub type EdgeMap<V> = ItemMap<V>;
pub type RedNodeMap<V> = ItemMap<V>;
pub type BlueNodeMap<V> = ItemMap<V>;

/// Digraph extender: nodes + directed arcs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DigraphExtender {
    node_alive: Vec<bool>,
    arcs: Vec<(usize, usize)>,
    arc_alive: Vec<bool>,
}
impl DigraphExtender {
    pub fn new() -> Self { Self::default() }
    pub fn add_node(&mut self) -> usize { self.node_alive.push(true); self.node_alive.len() - 1 }
    pub fn add_arc(&mut self, from: usize, to: usize) -> usize {
        assert!(self.valid_node(from) && self.valid_node(to));
        self.arcs.push((from, to)); self.arc_alive.push(true); self.arcs.len() - 1
    }
    pub fn valid_node(&self, n: usize) -> bool { self.node_alive.get(n) == Some(&true) }
    pub fn valid_arc(&self, a: usize) -> bool { self.arc_alive.get(a) == Some(&true) }
    pub fn erase_node(&mut self, n: usize) {
        if !self.valid_node(n) { return; }
        for a in 0..self.arcs.len() {
            if self.arc_alive[a] && (self.arcs[a].0 == n || self.arcs[a].1 == n) { self.arc_alive[a] = false; }
        }
        self.node_alive[n] = false;
    }
    pub fn erase_arc(&mut self, a: usize) { if a < self.arc_alive.len() { self.arc_alive[a] = false; } }
    pub fn clear(&mut self) { *self = Self::new(); }
    pub fn source(&self, a: usize) -> usize { self.arcs[a].0 }
    pub fn target(&self, a: usize) -> usize { self.arcs[a].1 }
    pub fn opposite_node(&self, node: usize, arc: usize) -> Option<usize> {
        let (s, t) = self.arcs[arc];
        if node == s { Some(t) } else if node == t { Some(s) } else { None }
    }
    pub fn node_num(&self) -> usize { self.node_alive.iter().filter(|a| **a).count() }
    pub fn arc_num(&self) -> usize { self.arc_alive.iter().filter(|a| **a).count() }
    pub fn max_node_id(&self) -> i32 { self.node_alive.len() as i32 - 1 }
    pub fn max_arc_id(&self) -> i32 { self.arcs.len() as i32 - 1 }
    pub fn node_from_id(&self, id: i32) -> Option<usize> {
        if id >= 0 && self.valid_node(id as usize) { Some(id as usize) } else { None }
    }
    pub fn arc_from_id(&self, id: i32) -> Option<usize> {
        if id >= 0 && self.valid_arc(id as usize) { Some(id as usize) } else { None }
    }
    pub fn node_it(&self) -> Vec<usize> { live_ids(&self.node_alive) }
    pub fn arc_it(&self) -> Vec<usize> { live_ids(&self.arc_alive) }
    pub fn out_arc_it(&self, n: usize) -> Vec<usize> {
        self.arc_it().into_iter().filter(|&a| self.arcs[a].0 == n).collect()
    }
    pub fn in_arc_it(&self, n: usize) -> Vec<usize> {
        self.arc_it().into_iter().filter(|&a| self.arcs[a].1 == n).collect()
    }
    pub fn base_node_out(&self, a: usize) -> usize { self.source(a) }
    pub fn running_node_out(&self, a: usize) -> usize { self.target(a) }
    pub fn base_node_in(&self, a: usize) -> usize { self.target(a) }
    pub fn running_node_in(&self, a: usize) -> usize { self.source(a) }
    pub fn find_arc(&self, from: usize, to: usize) -> Option<usize> {
        self.arc_it().into_iter().find(|&a| self.arcs[a] == (from, to))
    }
    pub fn out_degree(&self, n: usize) -> usize { self.out_arc_it(n).len() }
    pub fn in_degree(&self, n: usize) -> usize { self.in_arc_it(n).len() }
    pub fn node_map<V: Clone>(&self, v: V) -> NodeMap<V> { ItemMap::new(self.max_node_id(), v) }
    pub fn arc_map<V: Clone>(&self, v: V) -> ArcMap<V> { ItemMap::new(self.max_arc_id(), v) }
}
/// Undirected graph extender: nodes + edges (arc view = both directions).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GraphExtender {
    node_alive: Vec<bool>,
    edges: Vec<(usize, usize)>,
    edge_alive: Vec<bool>,
}
impl GraphExtender {
    pub fn new() -> Self { Self::default() }
    pub fn add_node(&mut self) -> usize { self.node_alive.push(true); self.node_alive.len() - 1 }
    pub fn add_edge(&mut self, u: usize, v: usize) -> usize {
        assert!(self.valid_node(u) && self.valid_node(v));
        self.edges.push((u, v)); self.edge_alive.push(true); self.edges.len() - 1
    }
    pub fn valid_node(&self, n: usize) -> bool { self.node_alive.get(n) == Some(&true) }
    pub fn valid_edge(&self, e: usize) -> bool { self.edge_alive.get(e) == Some(&true) }
    pub fn erase_node(&mut self, n: usize) {
        if !self.valid_node(n) { return; }
        for e in 0..self.edges.len() {
            if self.edge_alive[e] && (self.edges[e].0 == n || self.edges[e].1 == n) { self.edge_alive[e] = false; }
        }
        self.node_alive[n] = false;
    }
    pub fn erase_edge(&mut self, e: usize) { if e < self.edge_alive.len() { self.edge_alive[e] = false; } }
    pub fn clear(&mut self) { *self = Self::new(); }
    pub fn u(&self, e: usize) -> usize { self.edges[e].0 }
    pub fn v(&self, e: usize) -> usize { self.edges[e].1 }
    pub fn opposite_node(&self, node: usize, e: usize) -> Option<usize> {
        let (a, b) = self.edges[e];
        if node == a { Some(b) } else if node == b { Some(a) } else { None }
    }
    pub fn node_num(&self) -> usize { self.node_alive.iter().filter(|a| **a).count() }
    pub fn edge_num(&self) -> usize { self.edge_alive.iter().filter(|a| **a).count() }
    pub fn max_node_id(&self) -> i32 { self.node_alive.len() as i32 - 1 }
    pub fn max_edge_id(&self) -> i32 { self.edges.len() as i32 - 1 }
    pub fn node_it(&self) -> Vec<usize> { live_ids(&self.node_alive) }
    pub fn edge_it(&self) -> Vec<usize> { live_ids(&self.edge_alive) }
    pub fn inc_edge_it(&self, n: usize) -> Vec<usize> {
        self.edge_it().into_iter().filter(|&e| self.edges[e].0 == n || self.edges[e].1 == n).collect()
    }
    pub fn find_edge(&self, a: usize, b: usize) -> Option<usize> {
        self.edge_it().into_iter().find(|&e| self.edges[e] == (a, b) || self.edges[e] == (b, a))
    }
    pub fn degree(&self, n: usize) -> usize {
        self.inc_edge_it(n).iter().map(|&e| if self.edges[e] == (n, n) { 2 } else { 1 }).sum()
    }
    pub fn node_map<V: Clone>(&self, v: V) -> NodeMap<V> { ItemMap::new(self.max_node_id(), v) }
    pub fn edge_map<V: Clone>(&self, v: V) -> EdgeMap<V> { ItemMap::new(self.max_edge_id(), v) }
}
/// Bipartite graph extender: red/blue node sets, edges red-blue.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BpGraphExtender {
    red_alive: Vec<bool>,
    blue_alive: Vec<bool>,
    edges: Vec<(usize, usize)>, // (red, blue)
    edge_alive: Vec<bool>,
}
impl BpGraphExtender {
    pub fn new() -> Self { Self::default() }
    pub fn add_red_node(&mut self) -> usize { self.red_alive.push(true); self.red_alive.len() - 1 }
    pub fn add_blue_node(&mut self) -> usize { self.blue_alive.push(true); self.blue_alive.len() - 1 }
    pub fn add_edge(&mut self, red: usize, blue: usize) -> usize {
        assert!(self.valid_red(red) && self.valid_blue(blue));
        self.edges.push((red, blue)); self.edge_alive.push(true); self.edges.len() - 1
    }
    pub fn valid_red(&self, n: usize) -> bool { self.red_alive.get(n) == Some(&true) }
    pub fn valid_blue(&self, n: usize) -> bool { self.blue_alive.get(n) == Some(&true) }
    pub fn valid_edge(&self, e: usize) -> bool { self.edge_alive.get(e) == Some(&true) }
    pub fn erase_red_node(&mut self, n: usize) {
        for e in 0..self.edges.len() { if self.edges[e].0 == n { self.edge_alive[e] = false; } }
        if n < self.red_alive.len() { self.red_alive[n] = false; }
    }
    pub fn erase_blue_node(&mut self, n: usize) {
        for e in 0..self.edges.len() { if self.edges[e].1 == n { self.edge_alive[e] = false; } }
        if n < self.blue_alive.len() { self.blue_alive[n] = false; }
    }
    pub fn erase_edge(&mut self, e: usize) { if e < self.edge_alive.len() { self.edge_alive[e] = false; } }
    pub fn clear(&mut self) { *self = Self::new(); }
    pub fn red_node(&self, e: usize) -> usize { self.edges[e].0 }
    pub fn blue_node(&self, e: usize) -> usize { self.edges[e].1 }
    pub fn red_num(&self) -> usize { self.red_alive.iter().filter(|a| **a).count() }
    pub fn blue_num(&self) -> usize { self.blue_alive.iter().filter(|a| **a).count() }
    pub fn edge_num(&self) -> usize { self.edge_alive.iter().filter(|a| **a).count() }
    pub fn max_red_id(&self) -> i32 { self.red_alive.len() as i32 - 1 }
    pub fn max_blue_id(&self) -> i32 { self.blue_alive.len() as i32 - 1 }
    pub fn max_edge_id(&self) -> i32 { self.edges.len() as i32 - 1 }
    pub fn red_node_it(&self) -> Vec<usize> { live_ids(&self.red_alive) }
    pub fn blue_node_it(&self) -> Vec<usize> { live_ids(&self.blue_alive) }
    pub fn edge_it(&self) -> Vec<usize> { live_ids(&self.edge_alive) }
    pub fn inc_edge_it_red(&self, n: usize) -> Vec<usize> {
        self.edge_it().into_iter().filter(|&e| self.edges[e].0 == n).collect()
    }
    pub fn inc_edge_it_blue(&self, n: usize) -> Vec<usize> {
        self.edge_it().into_iter().filter(|&e| self.edges[e].1 == n).collect()
    }
    pub fn find_edge(&self, red: usize, blue: usize) -> Option<usize> {
        self.edge_it().into_iter().find(|&e| self.edges[e] == (red, blue))
    }
    pub fn red_map<V: Clone>(&self, v: V) -> RedNodeMap<V> { ItemMap::new(self.max_red_id(), v) }
    pub fn blue_map<V: Clone>(&self, v: V) -> BlueNodeMap<V> { ItemMap::new(self.max_blue_id(), v) }
    pub fn edge_map<V: Clone>(&self, v: V) -> EdgeMap<V> { ItemMap::new(self.max_edge_id(), v) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extenders() {
        let mut d = DigraphExtender::new();
        let a = d.add_node(); let b = d.add_node(); let c = d.add_node();
        let ab = d.add_arc(a, b); d.add_arc(b, c); d.add_arc(a, c);
        assert_eq!(d.out_arc_it(a).len(), 2);
        assert_eq!(d.in_arc_it(c).len(), 2);
        assert_eq!(d.opposite_node(a, ab), Some(b));
        d.erase_node(b);
        assert_eq!(d.arc_num(), 1);
        assert_eq!(d.node_it(), vec![a, c]);
        let mut g = GraphExtender::new();
        let x = g.add_node(); let y = g.add_node();
        g.add_edge(x, y); g.add_edge(x, x);
        assert_eq!(g.degree(x), 3);
        assert!(g.find_edge(y, x).is_some());
        let mut bp = BpGraphExtender::new();
        let r = bp.add_red_node(); let bl = bp.add_blue_node();
        bp.add_edge(r, bl);
        assert_eq!((bp.red_num(), bp.blue_num(), bp.edge_num()), (1, 1, 1));
        assert_eq!(bp.inc_edge_it_blue(bl).len(), 1);
    }
}

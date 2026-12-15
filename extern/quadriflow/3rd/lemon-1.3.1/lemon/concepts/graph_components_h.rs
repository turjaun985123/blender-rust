//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/graph_components.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Component concepts (Base/IDable/Iterable/Alterable/Mappable/
//! Extendable/Erasable/Clearable x Digraph/Graph/BpGraph) as Rust
//! traits, with concrete witnesses and runtime constraint checks.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/graph_components.h";
pub const ORIGINAL_LINES: u32 = 2134;
pub const STATUS: &str = "written-partial: C++ concept Constraints templates replaced by Rust component traits + runtime checks";
/// Graph item: id + validity (original GraphItem, INVALID = -1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GraphItem(pub i32);
impl GraphItem {
    pub const INVALID: GraphItem = GraphItem(-1);
    pub fn new(id: usize) -> Self { Self(id as i32) }
    pub fn id(&self) -> i32 { self.0 }
    pub fn valid(&self) -> bool { self.0 >= 0 }
}
impl Default for GraphItem { fn default() -> Self { Self::INVALID } }
/// Placeholder type used by concept definitions (original Dummy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dummy;
/// Iterator over items (GraphItemIt) and incident items (GraphIncIt):
/// both are plain id sequences in this conversion.
pub type GraphItemIt = std::vec::IntoIter<usize>;
pub type GraphIncIt = std::vec::IntoIter<usize>;
/// Dense map over item ids (GraphMap).
#[derive(Debug, Clone, PartialEq)]
pub struct GraphMap<V> { pub data: Vec<V>, default: V }
impl<V: Clone> GraphMap<V> {
    pub fn new(max_id: i32, v: V) -> Self {
        Self { data: vec![v.clone(); (max_id + 1).max(0) as usize], default: v }
    }
    pub fn get(&self, id: usize) -> &V { &self.data[id] }
    pub fn set(&mut self, id: usize, v: V) {
        if id >= self.data.len() { self.data.resize(id + 1, self.default.clone()); }
        self.data[id] = v;
    }
}
// ---- Component traits -------------------------------------------------
pub trait BaseDigraphComponent {
    fn source(&self, arc: usize) -> usize;
    fn target(&self, arc: usize) -> usize;
    fn valid_node(&self, n: usize) -> bool;
    fn valid_arc(&self, a: usize) -> bool;
    fn opposite_node(&self, n: usize, a: usize) -> Option<usize> {
        if n == self.source(a) { Some(self.target(a)) }
        else if n == self.target(a) { Some(self.source(a)) }
        else { None }
    }
}
pub trait BaseGraphComponent {
    fn u(&self, edge: usize) -> usize;
    fn v(&self, edge: usize) -> usize;
    fn valid_node(&self, n: usize) -> bool;
    fn valid_edge(&self, e: usize) -> bool;
    fn opposite_node(&self, n: usize, e: usize) -> Option<usize> {
        if n == self.u(e) { Some(self.v(e)) }
        else if n == self.v(e) { Some(self.u(e)) }
        else { None }
    }
}
pub trait BaseBpGraphComponent {
    fn red_node(&self, edge: usize) -> usize;
    fn blue_node(&self, edge: usize) -> usize;
    fn valid_red(&self, n: usize) -> bool;
    fn valid_blue(&self, n: usize) -> bool;
    fn valid_edge(&self, e: usize) -> bool;
}
pub trait IDableDigraphComponent: BaseDigraphComponent {
    fn max_node_id(&self) -> i32;
    fn max_arc_id(&self) -> i32;
    fn node_from_id(&self, id: i32) -> Option<usize> {
        if id >= 0 && self.valid_node(id as usize) { Some(id as usize) } else { None }
    }
    fn arc_from_id(&self, id: i32) -> Option<usize> {
        if id >= 0 && self.valid_arc(id as usize) { Some(id as usize) } else { None }
    }
}
pub trait IDableGraphComponent: BaseGraphComponent {
    fn max_node_id(&self) -> i32;
    fn max_edge_id(&self) -> i32;
    fn node_from_id(&self, id: i32) -> Option<usize> {
        if id >= 0 && self.valid_node(id as usize) { Some(id as usize) } else { None }
    }
    fn edge_from_id(&self, id: i32) -> Option<usize> {
        if id >= 0 && self.valid_edge(id as usize) { Some(id as usize) } else { None }
    }
}
pub trait IDableBpGraphComponent: BaseBpGraphComponent {
    fn max_red_id(&self) -> i32;
    fn max_blue_id(&self) -> i32;
    fn max_edge_id(&self) -> i32;
}
pub trait IterableDigraphComponent: IDableDigraphComponent {
    fn node_it(&self) -> Vec<usize>;
    fn arc_it(&self) -> Vec<usize>;
    fn out_arc_it(&self, n: usize) -> Vec<usize>;
    fn in_arc_it(&self, n: usize) -> Vec<usize>;
    fn node_num(&self) -> usize { self.node_it().len() }
    fn arc_num(&self) -> usize { self.arc_it().len() }
}
pub trait IterableGraphComponent: IDableGraphComponent {
    fn node_it(&self) -> Vec<usize>;
    fn edge_it(&self) -> Vec<usize>;
    fn inc_edge_it(&self, n: usize) -> Vec<usize>;
    fn node_num(&self) -> usize { self.node_it().len() }
    fn edge_num(&self) -> usize { self.edge_it().len() }
}
pub trait IterableBpGraphComponent: IDableBpGraphComponent {
    fn red_node_it(&self) -> Vec<usize>;
    fn blue_node_it(&self) -> Vec<usize>;
    fn edge_it(&self) -> Vec<usize>;
    fn inc_edge_it_red(&self, n: usize) -> Vec<usize>;
    fn inc_edge_it_blue(&self, n: usize) -> Vec<usize>;
}
pub trait AlterableDigraphComponent: IterableDigraphComponent {
    fn add_node(&mut self) -> usize;
    fn add_arc(&mut self, from: usize, to: usize) -> usize;
}
pub trait AlterableGraphComponent: IterableGraphComponent {
    fn add_node(&mut self) -> usize;
    fn add_edge(&mut self, u: usize, v: usize) -> usize;
}
pub trait AlterableBpGraphComponent: IterableBpGraphComponent {
    fn add_red_node(&mut self) -> usize;
    fn add_blue_node(&mut self) -> usize;
    fn add_edge(&mut self, red: usize, blue: usize) -> usize;
}
pub trait ErasableDigraphComponent: AlterableDigraphComponent {
    fn erase_node(&mut self, n: usize);
    fn erase_arc(&mut self, a: usize);
}
pub trait ErasableGraphComponent: AlterableGraphComponent {
    fn erase_node(&mut self, n: usize);
    fn erase_edge(&mut self, e: usize);
}
pub trait ErasableBpGraphComponent: AlterableBpGraphComponent {
    fn erase_red_node(&mut self, n: usize);
    fn erase_blue_node(&mut self, n: usize);
    fn erase_edge(&mut self, e: usize);
}
pub trait ClearableDigraphComponent: ErasableDigraphComponent { fn clear(&mut self); }
pub trait ClearableGraphComponent: ErasableGraphComponent { fn clear(&mut self); }
pub trait ClearableBpGraphComponent: ErasableBpGraphComponent { fn clear(&mut self); }
/// Mappable: can create maps over its item sets.
pub trait MappableDigraphComponent: IDableDigraphComponent {
    fn node_map<V: Clone>(&self, v: V) -> GraphMap<V> { GraphMap::new(self.max_node_id(), v) }
    fn arc_map<V: Clone>(&self, v: V) -> GraphMap<V> { GraphMap::new(self.max_arc_id(), v) }
}
pub trait MappableGraphComponent: IDableGraphComponent {
    fn node_map<V: Clone>(&self, v: V) -> GraphMap<V> { GraphMap::new(self.max_node_id(), v) }
    fn edge_map<V: Clone>(&self, v: V) -> GraphMap<V> { GraphMap::new(self.max_edge_id(), v) }
}
pub trait MappableBpGraphComponent: IDableBpGraphComponent {
    fn red_map<V: Clone>(&self, v: V) -> GraphMap<V> { GraphMap::new(self.max_red_id(), v) }
    fn blue_map<V: Clone>(&self, v: V) -> GraphMap<V> { GraphMap::new(self.max_blue_id(), v) }
    fn edge_map<V: Clone>(&self, v: V) -> GraphMap<V> { GraphMap::new(self.max_edge_id(), v) }
}
/// Extendable: alterable + mappable (extender-ready).
pub trait ExtendableDigraphComponent: AlterableDigraphComponent + MappableDigraphComponent {}
pub trait ExtendableGraphComponent: AlterableGraphComponent + MappableGraphComponent {}
pub trait ExtendableBpGraphComponent: AlterableBpGraphComponent + MappableBpGraphComponent {}
// ---- Concrete witnesses ----------------------------------------------
fn live(alive: &[bool]) -> Vec<usize> {
    alive.iter().enumerate().filter(|(_, a)| **a).map(|(i, _)| i).collect()
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DigraphComponents {
    node_alive: Vec<bool>, arcs: Vec<(usize, usize)>, arc_alive: Vec<bool>,
}
impl BaseDigraphComponent for DigraphComponents {
    fn source(&self, a: usize) -> usize { self.arcs[a].0 }
    fn target(&self, a: usize) -> usize { self.arcs[a].1 }
    fn valid_node(&self, n: usize) -> bool { self.node_alive.get(n) == Some(&true) }
    fn valid_arc(&self, a: usize) -> bool { self.arc_alive.get(a) == Some(&true) }
}
impl IDableDigraphComponent for DigraphComponents {
    fn max_node_id(&self) -> i32 { self.node_alive.len() as i32 - 1 }
    fn max_arc_id(&self) -> i32 { self.arcs.len() as i32 - 1 }
}
impl IterableDigraphComponent for DigraphComponents {
    fn node_it(&self) -> Vec<usize> { live(&self.node_alive) }
    fn arc_it(&self) -> Vec<usize> { live(&self.arc_alive) }
    fn out_arc_it(&self, n: usize) -> Vec<usize> {
        self.arc_it().into_iter().filter(|&a| self.arcs[a].0 == n).collect()
    }
    fn in_arc_it(&self, n: usize) -> Vec<usize> {
        self.arc_it().into_iter().filter(|&a| self.arcs[a].1 == n).collect()
    }
}
impl AlterableDigraphComponent for DigraphComponents {
    fn add_node(&mut self) -> usize { self.node_alive.push(true); self.node_alive.len() - 1 }
    fn add_arc(&mut self, from: usize, to: usize) -> usize {
        assert!(self.valid_node(from) && self.valid_node(to));
        self.arcs.push((from, to)); self.arc_alive.push(true); self.arcs.len() - 1
    }
}
impl ErasableDigraphComponent for DigraphComponents {
    fn erase_node(&mut self, n: usize) {
        for a in 0..self.arcs.len() {
            if self.arcs[a].0 == n || self.arcs[a].1 == n { self.arc_alive[a] = false; }
        }
        if n < self.node_alive.len() { self.node_alive[n] = false; }
    }
    fn erase_arc(&mut self, a: usize) { if a < self.arc_alive.len() { self.arc_alive[a] = false; } }
}
impl ClearableDigraphComponent for DigraphComponents {
    fn clear(&mut self) { *self = Self::default(); }
}
impl MappableDigraphComponent for DigraphComponents {}
impl ExtendableDigraphComponent for DigraphComponents {}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GraphComponents {
    node_alive: Vec<bool>, edges: Vec<(usize, usize)>, edge_alive: Vec<bool>,
}
impl BaseGraphComponent for GraphComponents {
    fn u(&self, e: usize) -> usize { self.edges[e].0 }
    fn v(&self, e: usize) -> usize { self.edges[e].1 }
    fn valid_node(&self, n: usize) -> bool { self.node_alive.get(n) == Some(&true) }
    fn valid_edge(&self, e: usize) -> bool { self.edge_alive.get(e) == Some(&true) }
}
impl IDableGraphComponent for GraphComponents {
    fn max_node_id(&self) -> i32 { self.node_alive.len() as i32 - 1 }
    fn max_edge_id(&self) -> i32 { self.edges.len() as i32 - 1 }
}
impl IterableGraphComponent for GraphComponents {
    fn node_it(&self) -> Vec<usize> { live(&self.node_alive) }
    fn edge_it(&self) -> Vec<usize> { live(&self.edge_alive) }
    fn inc_edge_it(&self, n: usize) -> Vec<usize> {
        self.edge_it().into_iter()
            .filter(|&e| self.edges[e].0 == n || self.edges[e].1 == n).collect()
    }
}
impl AlterableGraphComponent for GraphComponents {
    fn add_node(&mut self) -> usize { self.node_alive.push(true); self.node_alive.len() - 1 }
    fn add_edge(&mut self, u: usize, v: usize) -> usize {
        assert!(self.valid_node(u) && self.valid_node(v));
        self.edges.push((u, v)); self.edge_alive.push(true); self.edges.len() - 1
    }
}
impl ErasableGraphComponent for GraphComponents {
    fn erase_node(&mut self, n: usize) {
        for e in 0..self.edges.len() {
            if self.edges[e].0 == n || self.edges[e].1 == n { self.edge_alive[e] = false; }
        }
        if n < self.node_alive.len() { self.node_alive[n] = false; }
    }
    fn erase_edge(&mut self, e: usize) { if e < self.edge_alive.len() { self.edge_alive[e] = false; } }
}
impl ClearableGraphComponent for GraphComponents {
    fn clear(&mut self) { *self = Self::default(); }
}
impl MappableGraphComponent for GraphComponents {}
impl ExtendableGraphComponent for GraphComponents {}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BpGraphComponents {
    red_alive: Vec<bool>, blue_alive: Vec<bool>,
    edges: Vec<(usize, usize)>, edge_alive: Vec<bool>,
}
impl BaseBpGraphComponent for BpGraphComponents {
    fn red_node(&self, e: usize) -> usize { self.edges[e].0 }
    fn blue_node(&self, e: usize) -> usize { self.edges[e].1 }
    fn valid_red(&self, n: usize) -> bool { self.red_alive.get(n) == Some(&true) }
    fn valid_blue(&self, n: usize) -> bool { self.blue_alive.get(n) == Some(&true) }
    fn valid_edge(&self, e: usize) -> bool { self.edge_alive.get(e) == Some(&true) }
}
impl IDableBpGraphComponent for BpGraphComponents {
    fn max_red_id(&self) -> i32 { self.red_alive.len() as i32 - 1 }
    fn max_blue_id(&self) -> i32 { self.blue_alive.len() as i32 - 1 }
    fn max_edge_id(&self) -> i32 { self.edges.len() as i32 - 1 }
}
impl IterableBpGraphComponent for BpGraphComponents {
    fn red_node_it(&self) -> Vec<usize> { live(&self.red_alive) }
    fn blue_node_it(&self) -> Vec<usize> { live(&self.blue_alive) }
    fn edge_it(&self) -> Vec<usize> { live(&self.edge_alive) }
    fn inc_edge_it_red(&self, n: usize) -> Vec<usize> {
        self.edge_it().into_iter().filter(|&e| self.edges[e].0 == n).collect()
    }
    fn inc_edge_it_blue(&self, n: usize) -> Vec<usize> {
        self.edge_it().into_iter().filter(|&e| self.edges[e].1 == n).collect()
    }
}
impl AlterableBpGraphComponent for BpGraphComponents {
    fn add_red_node(&mut self) -> usize { self.red_alive.push(true); self.red_alive.len() - 1 }
    fn add_blue_node(&mut self) -> usize { self.blue_alive.push(true); self.blue_alive.len() - 1 }
    fn add_edge(&mut self, red: usize, blue: usize) -> usize {
        assert!(self.valid_red(red) && self.valid_blue(blue));
        self.edges.push((red, blue)); self.edge_alive.push(true); self.edges.len() - 1
    }
}
impl ErasableBpGraphComponent for BpGraphComponents {
    fn erase_red_node(&mut self, n: usize) {
        for e in 0..self.edges.len() { if self.edges[e].0 == n { self.edge_alive[e] = false; } }
        if n < self.red_alive.len() { self.red_alive[n] = false; }
    }
    fn erase_blue_node(&mut self, n: usize) {
        for e in 0..self.edges.len() { if self.edges[e].1 == n { self.edge_alive[e] = false; } }
        if n < self.blue_alive.len() { self.blue_alive[n] = false; }
    }
    fn erase_edge(&mut self, e: usize) { if e < self.edge_alive.len() { self.edge_alive[e] = false; } }
}
impl ClearableBpGraphComponent for BpGraphComponents {
    fn clear(&mut self) { *self = Self::default(); }
}
impl MappableBpGraphComponent for BpGraphComponents {}
impl ExtendableBpGraphComponent for BpGraphComponents {}
/// Runtime Constraints checks per component family.
pub fn check_digraph_constraints<G: IterableDigraphComponent>(g: &G) -> Result<(), &'static str> {
    for a in g.arc_it() {
        if !g.valid_node(g.source(a)) || !g.valid_node(g.target(a)) { return Err("endpoint"); }
        if !g.out_arc_it(g.source(a)).contains(&a) { return Err("out iteration"); }
        if !g.in_arc_it(g.target(a)).contains(&a) { return Err("in iteration"); }
    }
    Ok(())
}
pub fn check_graph_constraints<G: IterableGraphComponent>(g: &G) -> Result<(), &'static str> {
    for e in g.edge_it() {
        if !g.valid_node(g.u(e)) || !g.valid_node(g.v(e)) { return Err("endpoint"); }
        if !g.inc_edge_it(g.u(e)).contains(&e) { return Err("incident iteration"); }
    }
    Ok(())
}
pub fn check_bpgraph_constraints<G: IterableBpGraphComponent>(g: &G) -> Result<(), &'static str> {
    for e in g.edge_it() {
        if !g.valid_red(g.red_node(e)) || !g.valid_blue(g.blue_node(e)) { return Err("endpoint"); }
        if !g.inc_edge_it_red(g.red_node(e)).contains(&e) { return Err("red incident"); }
        if !g.inc_edge_it_blue(g.blue_node(e)).contains(&e) { return Err("blue incident"); }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn components() {
        let mut d = DigraphComponents::default();
        let a = d.add_node(); let b = d.add_node();
        d.add_arc(a, b);
        assert_eq!(check_digraph_constraints(&d), Ok(()));
        let mut nm = d.node_map(0i32);
        nm.set(a, 3);
        assert_eq!(*nm.get(a), 3);
        d.erase_node(a);
        assert_eq!(d.arc_num(), 0);
        d.clear();
        assert_eq!(d.node_num(), 0);
        let mut g = GraphComponents::default();
        let x = g.add_node(); let y = g.add_node();
        g.add_edge(x, y);
        assert_eq!(check_graph_constraints(&g), Ok(()));
        let mut bp = BpGraphComponents::default();
        let r = bp.add_red_node(); let bl = bp.add_blue_node();
        let e = bp.add_edge(r, bl);
        assert!(bp.valid_edge(e));
        assert_eq!(check_bpgraph_constraints(&bp), Ok(()));
        assert!(!GraphItem::INVALID.valid());
    }
}

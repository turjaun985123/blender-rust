//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/traits.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! SFINAE indicator/traits machinery becomes Rust traits + const flags.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/traits.h";
pub const ORIGINAL_LINES: u32 = 388;
pub const STATUS: &str = "written-partial: SFINAE indicator detection replaced by trait bounds and const flags";
/// Sentinel for "no such type" (original InvalidType).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InvalidType;
pub const INVALID: InvalidType = InvalidType;
/// Tag types mirroring LEMON's True/False tag dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrueTag;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FalseTag;
pub trait TagValue { const VALUE: bool; }
impl TagValue for TrueTag { const VALUE: bool = true; }
impl TagValue for FalseTag { const VALUE: bool = false; }

/// Item-set traits: which notifier/map a graph item kind uses.
/// Original ItemSetTraits<Graph, Item> specialisations per indicator.
pub trait ItemSetTraits {
    type Item;
    const HAS_NOTIFIER: bool;
    const HAS_NUM_TAG: bool;
    fn max_id(&self) -> i32;
    fn id_of(&self, item: Self::Item) -> i32;
    fn item_from_id(&self, id: i32) -> Option<Self::Item>;
}
macro_rules! indicator {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        pub struct $name;
    };
}
indicator!(NodeNotifierIndicator, "Graph provides a node notifier.");
indicator!(ArcNotifierIndicator, "Digraph provides an arc notifier.");
indicator!(EdgeNotifierIndicator, "Graph provides an edge notifier.");
indicator!(RedNodeNotifierIndicator, "BpGraph provides a red-node notifier.");
indicator!(BlueNodeNotifierIndicator, "BpGraph provides a blue-node notifier.");
indicator!(NodeNumTagIndicator, "Graph can report node count in O(1).");
indicator!(ArcNumTagIndicator, "Digraph can report arc count in O(1).");
indicator!(EdgeNumTagIndicator, "Graph can report edge count in O(1).");
indicator!(FindArcTagIndicator, "Digraph supports findArc(u,v).");
indicator!(FindEdgeTagIndicator, "Graph supports findEdge(u,v).");
indicator!(UndirectedTagIndicator, "Graph is undirected.");
indicator!(BuildTagIndicator, "Graph supports build() bulk construction.");

/// Capability flags a graph type advertises (runtime form of indicators).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GraphCapabilities {
    pub node_notifier: bool,
    pub arc_notifier: bool,
    pub edge_notifier: bool,
    pub red_node_notifier: bool,
    pub blue_node_notifier: bool,
    pub node_num: bool,
    pub arc_num: bool,
    pub edge_num: bool,
    pub find_arc: bool,
    pub find_edge: bool,
    pub undirected: bool,
    pub build: bool,
}
impl GraphCapabilities {
    pub fn full_digraph() -> Self {
        Self { node_notifier: true, arc_notifier: true, node_num: true,
               arc_num: true, find_arc: true, build: true, ..Default::default() }
    }
    pub fn full_graph() -> Self {
        Self { node_notifier: true, edge_notifier: true, node_num: true,
               edge_num: true, find_edge: true, undirected: true, build: true,
               ..Default::default() }
    }
    pub fn full_bpgraph() -> Self {
        Self { node_notifier: true, red_node_notifier: true, blue_node_notifier: true,
               edge_notifier: true, node_num: true, edge_num: true,
               find_edge: true, undirected: true, build: true, ..Default::default() }
    }
}
/// Map traits (original MapTraits): key/value + reference-map flag.
pub trait MapTraits {
    type Key;
    type Value;
    const REFERENCE_MAP: bool;
}
/// Matrix map traits: two keys.
pub trait MatrixMapTraits {
    type FirstKey;
    type SecondKey;
    type Value;
    const REFERENCE_MAP: bool;
}
/// Generic readable map over plain ids.
pub trait ReadMap<V> {
    fn get(&self, id: usize) -> Option<&V>;
}
/// Generic writable map over plain ids.
pub trait WriteMap<V>: ReadMap<V> {
    fn set(&mut self, id: usize, value: V);
}
impl<V> ReadMap<V> for Vec<V> {
    fn get(&self, id: usize) -> Option<&V> { self.get(id) }
}
impl<V> WriteMap<V> for Vec<V> {
    fn set(&mut self, id: usize, value: V) { if id < self.len() { self[id] = value; } }
}
impl<V> MapTraits for Vec<V> {
    type Key = usize;
    type Value = V;
    const REFERENCE_MAP: bool = true;
}
/// Dense matrix map, row-major (original MatrixMapTraits consumer).
#[derive(Debug, Clone, PartialEq)]
pub struct DenseMatrixMap<V> { pub n: usize, pub data: Vec<V> }
impl<V: Clone> DenseMatrixMap<V> {
    pub fn new(n: usize, value: V) -> Self { Self { n, data: vec![value; n * n] } }
    pub fn get(&self, i: usize, j: usize) -> &V { &self.data[i * self.n + j] }
    pub fn set(&mut self, i: usize, j: usize, v: V) { self.data[i * self.n + j] = v; }
}
impl<V> MatrixMapTraits for DenseMatrixMap<V> {
    type FirstKey = usize;
    type SecondKey = usize;
    type Value = V;
    const REFERENCE_MAP: bool = true;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn traits_flags() {
        assert!(TrueTag::VALUE && !FalseTag::VALUE);
        assert!(GraphCapabilities::full_graph().undirected);
        assert!(!GraphCapabilities::full_digraph().undirected);
        let mut m = DenseMatrixMap::new(3, 0i32);
        m.set(1, 2, 9);
        assert_eq!(*m.get(1, 2), 9);
        let mut v = vec![1, 2];
        WriteMap::set(&mut v, 1, 5);
        assert_eq!(ReadMap::get(&v, 1), Some(&5));
    }
}

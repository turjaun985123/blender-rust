//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/core.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! Core graph utilities over plain indices: item counting and degrees,
//! graph/digraph/bipartite-graph copying with reference and cross-
//! reference maps, arc/edge lookup (linear, dynamic hash, sorted and
//! all-pairs variants), and auto-growing node maps.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/core.h";
pub const ORIGINAL_LINES: u32 = 2506;
pub const STATUS: &str =
    "written-partial: template selector/copy-builder machinery (Count*Selector, MapCopy, *CopySelector) replaced by plain functions and structs; splay-tree internals of DynArcLookUp replaced by a hash map";

use std::collections::HashMap;

/// Invalid item marker (LEMON's `Invalid` / `INVALID`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Invalid;
pub const INVALID: Invalid = Invalid;

pub fn count_nodes(n: usize) -> usize {
    n
}
pub fn count_arcs(arcs: &[(usize, usize)]) -> usize {
    arcs.len()
}
pub fn count_edges(edges: &[(usize, usize)]) -> usize {
    edges.len()
}
/// Red/blue node counts for bipartite graphs (`is_red` per node).
pub fn count_red_nodes(is_red: &[bool]) -> usize {
    is_red.iter().filter(|&&r| r).count()
}
pub fn count_blue_nodes(is_red: &[bool]) -> usize {
    is_red.len() - count_red_nodes(is_red)
}
pub fn count_out_arcs(arcs: &[(usize, usize)], node: usize) -> usize {
    arcs.iter().filter(|&&(u, _)| u == node).count()
}
pub fn count_in_arcs(arcs: &[(usize, usize)], node: usize) -> usize {
    arcs.iter().filter(|&&(_, v)| v == node).count()
}
pub fn count_inc_edges(edges: &[(usize, usize)], node: usize) -> usize {
    edges
        .iter()
        .filter(|&&(u, v)| u == node || v == node)
        .count()
}
/// Degree in an undirected graph; a loop counts twice.
pub fn count_node_degree(edges: &[(usize, usize)], node: usize) -> usize {
    edges
        .iter()
        .map(|&(u, v)| (u == node) as usize + (v == node) as usize)
        .sum()
}

/// Copy a value map through an item correspondence (`None` = unmapped,
/// keeps the target default). Stands in for `MapCopy`/`ItemCopy`.
pub fn map_copy<T: Clone>(
    source: &[T],
    correspondence: &[Option<usize>],
    target: &mut [T],
) {
    for (src, mapped) in correspondence.iter().enumerate() {
        if let (Some(&dst), Some(value)) = (mapped.as_ref(), source.get(src)) {
            if dst < target.len() {
                target[dst] = value.clone();
            }
        }
    }
}

/// Result of copying a digraph: new arc list plus node/arc reference
/// maps (old -> new) and cross-references (new -> old).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigraphCopy {
    pub node_count: usize,
    pub arcs: Vec<(usize, usize)>,
    pub node_ref: Vec<usize>,
    pub node_cross_ref: Vec<usize>,
    pub arc_ref: Vec<usize>,
    pub arc_cross_ref: Vec<usize>,
}
/// Copy, optionally keeping only `keep_node` nodes (arcs touching a
/// dropped node are dropped). Identity copy when `keep_node` is `None`.
pub fn digraph_copy(
    n: usize,
    arcs: &[(usize, usize)],
    keep_node: Option<&[bool]>,
) -> DigraphCopy {
    let mut node_ref = vec![usize::MAX; n];
    let mut node_cross_ref = Vec::new();
    for u in 0..n {
        if keep_node.map(|k| k.get(u).copied().unwrap_or(false)).unwrap_or(true) {
            node_ref[u] = node_cross_ref.len();
            node_cross_ref.push(u);
        }
    }
    let mut new_arcs = Vec::new();
    let mut arc_ref = vec![usize::MAX; arcs.len()];
    let mut arc_cross_ref = Vec::new();
    for (i, &(u, v)) in arcs.iter().enumerate() {
        if u < n && v < n && node_ref[u] != usize::MAX && node_ref[v] != usize::MAX {
            arc_ref[i] = new_arcs.len();
            arc_cross_ref.push(i);
            new_arcs.push((node_ref[u], node_ref[v]));
        }
    }
    DigraphCopy {
        node_count: node_cross_ref.len(),
        arcs: new_arcs,
        node_ref,
        node_cross_ref,
        arc_ref,
        arc_cross_ref,
    }
}

/// Undirected analogue of [`DigraphCopy`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphCopy {
    pub node_count: usize,
    pub edges: Vec<(usize, usize)>,
    pub node_ref: Vec<usize>,
    pub node_cross_ref: Vec<usize>,
    pub edge_ref: Vec<usize>,
    pub edge_cross_ref: Vec<usize>,
}
pub fn graph_copy(
    n: usize,
    edges: &[(usize, usize)],
    keep_node: Option<&[bool]>,
) -> GraphCopy {
    let d = digraph_copy(n, edges, keep_node);
    GraphCopy {
        node_count: d.node_count,
        edges: d.arcs,
        node_ref: d.node_ref,
        node_cross_ref: d.node_cross_ref,
        edge_ref: d.arc_ref,
        edge_cross_ref: d.arc_cross_ref,
    }
}

/// Bipartite copy: red nodes first (in original order), then blue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BpGraphCopy {
    pub red_count: usize,
    pub blue_count: usize,
    pub edges: Vec<(usize, usize)>,
    pub node_ref: Vec<usize>,
    pub node_cross_ref: Vec<usize>,
    pub edge_ref: Vec<usize>,
    pub edge_cross_ref: Vec<usize>,
}
pub fn bp_graph_copy(
    is_red: &[bool],
    edges: &[(usize, usize)],
) -> BpGraphCopy {
    let n = is_red.len();
    let mut node_ref = vec![usize::MAX; n];
    let mut node_cross_ref = Vec::with_capacity(n);
    for want_red in [true, false] {
        for u in 0..n {
            if is_red[u] == want_red {
                node_ref[u] = node_cross_ref.len();
                node_cross_ref.push(u);
            }
        }
    }
    let red_count = count_red_nodes(is_red);
    let mut new_edges = Vec::new();
    let mut edge_ref = vec![usize::MAX; edges.len()];
    let mut edge_cross_ref = Vec::new();
    for (i, &(u, v)) in edges.iter().enumerate() {
        if u < n && v < n {
            edge_ref[i] = new_edges.len();
            edge_cross_ref.push(i);
            new_edges.push((node_ref[u], node_ref[v]));
        }
    }
    BpGraphCopy {
        red_count,
        blue_count: n - red_count,
        edges: new_edges,
        node_ref,
        node_cross_ref,
        edge_ref,
        edge_cross_ref,
    }
}

/// Reference map view: `ref_map[old] = new` as a plain slice wrapper.
#[derive(Clone, Copy, Debug)]
pub struct RefMap<'a>(pub &'a [usize]);
impl RefMap<'_> {
    pub fn get(&self, old: usize) -> Option<usize> {
        self.0
            .get(old)
            .copied()
            .filter(|&x| x != usize::MAX)
    }
}
pub type NodeRefMap<'a> = RefMap<'a>;
pub type ArcRefMap<'a> = RefMap<'a>;

/// First arc `u -> v`, if any (linear `findArc`).
pub fn find_arc(arcs: &[(usize, usize)], u: usize, v: usize) -> Option<usize> {
    arcs.iter().position(|&a| a == (u, v))
}
/// First edge joining `u` and `v` in either direction (`findEdge`).
pub fn find_edge(edges: &[(usize, usize)], u: usize, v: usize) -> Option<usize> {
    edges
        .iter()
        .position(|&e| e == (u, v) || e == (v, u))
}

/// Iterator over all arcs `u -> v` (`ConArcIt`).
#[derive(Clone, Debug)]
pub struct ConArcIt {
    matches: Vec<usize>,
    pos: usize,
}
impl ConArcIt {
    pub fn new(arcs: &[(usize, usize)], u: usize, v: usize) -> Self {
        Self {
            matches: arcs
                .iter()
                .enumerate()
                .filter(|(_, &a)| a == (u, v))
                .map(|(i, _)| i)
                .collect(),
            pos: 0,
        }
    }
    pub fn current(&self) -> Option<usize> {
        self.matches.get(self.pos).copied()
    }
}
impl Iterator for ConArcIt {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        let c = self.current();
        self.pos += 1;
        c
    }
}
/// Iterator over all edges joining `u` and `v` (`ConEdgeIt`).
#[derive(Clone, Debug)]
pub struct ConEdgeIt {
    matches: Vec<usize>,
    pos: usize,
}
impl ConEdgeIt {
    pub fn new(edges: &[(usize, usize)], u: usize, v: usize) -> Self {
        Self {
            matches: edges
                .iter()
                .enumerate()
                .filter(|(_, &e)| e == (u, v) || e == (v, u))
                .map(|(i, _)| i)
                .collect(),
            pos: 0,
        }
    }
    pub fn current(&self) -> Option<usize> {
        self.matches.get(self.pos).copied()
    }
}
impl Iterator for ConEdgeIt {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        let c = self.current();
        self.pos += 1;
        c
    }
}

/// Dynamic arc lookup: hash map from endpoint pair to arc list,
/// supporting insert/erase as the graph changes.
#[derive(Clone, Debug, Default)]
pub struct DynArcLookUp {
    map: HashMap<(usize, usize), Vec<usize>>,
    arcs: Vec<Option<(usize, usize)>>,
}
impl DynArcLookUp {
    pub fn new(arcs: &[(usize, usize)]) -> Self {
        let mut s = Self::default();
        for &a in arcs {
            s.insert(a.0, a.1);
        }
        s
    }
    pub fn insert(&mut self, u: usize, v: usize) -> usize {
        let id = self.arcs.len();
        self.arcs.push(Some((u, v)));
        self.map.entry((u, v)).or_default().push(id);
        id
    }
    pub fn erase(&mut self, arc: usize) {
        if let Some(Some(pair)) = self.arcs.get_mut(arc) {
            let pair = *pair;
            if let Some(list) = self.map.get_mut(&pair) {
                list.retain(|&x| x != arc);
            }
            self.arcs[arc] = None;
        }
    }
    pub fn clear(&mut self) {
        self.map.clear();
        self.arcs.clear();
    }
    pub fn find(&self, u: usize, v: usize) -> Option<usize> {
        self.map.get(&(u, v)).and_then(|l| l.first().copied())
    }
    pub fn find_all(&self, u: usize, v: usize) -> Vec<usize> {
        self.map.get(&(u, v)).cloned().unwrap_or_default()
    }
}

/// Static arc lookup: arcs sorted by `(source, target)`, binary search.
#[derive(Clone, Debug)]
pub struct ArcLookUp {
    sorted: Vec<((usize, usize), usize)>,
}
/// Ordering key for arcs (`ArcLess`).
pub fn arc_less(a: (usize, usize), b: (usize, usize)) -> bool {
    a < b
}
impl ArcLookUp {
    pub fn new(arcs: &[(usize, usize)]) -> Self {
        let mut sorted: Vec<_> = arcs.iter().copied().enumerate().map(|(i, a)| (a, i)).collect();
        sorted.sort_unstable();
        Self { sorted }
    }
    pub fn find(&self, u: usize, v: usize) -> Option<usize> {
        self.sorted
            .binary_search_by(|probe| probe.0.cmp(&(u, v)))
            .ok()
            .map(|i| self.sorted[i].1)
    }
    pub fn find_all(&self, u: usize, v: usize) -> Vec<usize> {
        let start = self.sorted.partition_point(|p| p.0 < (u, v));
        self.sorted[start..]
            .iter()
            .take_while(|p| p.0 == (u, v))
            .map(|p| p.1)
            .collect()
    }
}

/// All-pairs arc lookup: dense `n x n` table of first arc or `None`.
#[derive(Clone, Debug)]
pub struct AllArcLookUp {
    n: usize,
    table: Vec<Option<usize>>,
}
impl AllArcLookUp {
    pub fn new(n: usize, arcs: &[(usize, usize)]) -> Self {
        let mut table = vec![None; n * n];
        for (i, &(u, v)) in arcs.iter().enumerate() {
            if u < n && v < n && table[u * n + v].is_none() {
                table[u * n + v] = Some(i);
            }
        }
        Self { n, table }
    }
    pub fn find(&self, u: usize, v: usize) -> Option<usize> {
        if u < self.n && v < self.n {
            self.table[u * self.n + v]
        } else {
            None
        }
    }
}

/// Node map that grows automatically when new nodes appear.
#[derive(Clone, Debug)]
pub struct AutoNodeMap<T: Clone> {
    values: Vec<T>,
    default: T,
}
impl<T: Clone> AutoNodeMap<T> {
    pub fn new(default: T) -> Self {
        Self {
            values: Vec::new(),
            default,
        }
    }
    /// Register a node id, growing storage to cover it.
    pub fn add(&mut self, node: usize) {
        if node >= self.values.len() {
            self.values.resize(node + 1, self.default.clone());
        }
    }
    pub fn get(&self, node: usize) -> &T {
        self.values.get(node).unwrap_or(&self.default)
    }
    pub fn set(&mut self, node: usize, value: T) {
        self.add(node);
        self.values[node] = value;
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_copies_and_lookups() {
        let arcs = [(0, 1), (1, 2), (0, 1), (2, 2)];
        assert_eq!(count_out_arcs(&arcs, 0), 2);
        assert_eq!(count_in_arcs(&arcs, 1), 2);
        assert_eq!(count_node_degree(&arcs, 2), 3);
        assert_eq!(find_arc(&arcs, 0, 1), Some(0));
        assert_eq!(ConArcIt::new(&arcs, 0, 1).collect::<Vec<_>>(), vec![0, 2]);
        assert_eq!(find_edge(&arcs, 1, 0), Some(0));

        let copy = digraph_copy(3, &arcs, Some(&[true, true, false]));
        assert_eq!(copy.arcs, vec![(0, 1), (0, 1)]);
        assert_eq!(copy.node_cross_ref, vec![0, 1]);
        assert_eq!(RefMap(&copy.arc_ref).get(1), None);

        let bp = bp_graph_copy(&[true, false, true], &[(0, 1), (2, 1)]);
        assert_eq!((bp.red_count, bp.blue_count), (2, 1));
        assert_eq!(bp.edges, vec![(0, 2), (1, 2)]);

        let mut dyn_lookup = DynArcLookUp::new(&arcs);
        assert_eq!(dyn_lookup.find_all(0, 1), vec![0, 2]);
        dyn_lookup.erase(0);
        assert_eq!(dyn_lookup.find(0, 1), Some(2));
        assert_eq!(ArcLookUp::new(&arcs).find_all(0, 1), vec![0, 2]);
        assert_eq!(AllArcLookUp::new(3, &arcs).find(1, 2), Some(1));

        let mut m: AutoNodeMap<i32> = AutoNodeMap::new(-1);
        m.set(4, 9);
        assert_eq!(*m.get(4), 9);
        assert_eq!(*m.get(2), -1);
        let mut target = vec![0; 3];
        map_copy(&[10, 20], &[Some(2), None], &mut target);
        assert_eq!(target, vec![0, 0, 10]);
    }
}

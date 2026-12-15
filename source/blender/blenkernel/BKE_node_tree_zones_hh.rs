//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_tree_zones.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Zones (simulation/repeat/closure bodies) inside a node tree and
//! the rules for links crossing zone borders.
//! Omissions: zone discovery from the tree (zones are supplied);
//! containment and link-allowance logic is ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_tree_zones.hh";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct BNodeTreeZone {
    pub index: i32,
    pub depth: i32,
    pub input_node_id: Option<i32>,
    pub output_node_id: Option<i32>,
    pub parent_zone: Option<usize>,
    pub child_zones: Vec<usize>,
    pub child_node_ids: Vec<i32>,
    pub border_link_count: usize,
}
#[derive(Clone, Debug, Default)]
pub struct BNodeTreeZones {
    pub zones: Vec<BNodeTreeZone>,
    pub root_zones: Vec<usize>,
    pub node_ids_outside_zones: Vec<i32>,
    pub zone_by_node_id: HashMap<i32, usize>,
}
impl BNodeTreeZones {
    pub fn input_node(&self, zone: usize) -> Option<i32> { self.zones.get(zone)?.input_node_id }
    pub fn output_node(&self, zone: usize) -> Option<i32> { self.zones.get(zone)?.output_node_id }
    pub fn child_nodes(&self, zone: usize) -> &[i32] {
        self.zones.get(zone).map(|z| z.child_node_ids.as_slice()).unwrap_or(&[])
    }
    pub fn contains_node_recursively(&self, zone: usize, node_id: i32) -> bool {
        match self.zones.get(zone) {
            None => false,
            Some(z) => z.child_node_ids.contains(&node_id)
                || z.input_node_id == Some(node_id) || z.output_node_id == Some(node_id)
                || z.child_zones.iter().any(|c| self.contains_node_recursively(*c, node_id)),
        }
    }
    pub fn contains_zone_recursively(&self, zone: usize, other: usize) -> bool {
        if zone == other { return true; }
        match self.zones.get(zone) {
            None => false,
            Some(z) => z.child_zones.iter().any(|c| self.contains_zone_recursively(*c, other)),
        }
    }
    pub fn nodes_outside_zones(&self) -> &[i32] { &self.node_ids_outside_zones }
    pub fn get_zone_by_node(&self, node_id: i32) -> Option<usize> {
        self.zone_by_node_id.get(&node_id).copied()
    }
    pub fn get_zone_by_socket(&self, node_id: i32, _is_output: bool) -> Option<usize> {
        self.get_zone_by_node(node_id)
    }
    /// Links may enter zones but not leave them (except via border nodes,
    /// handled by callers mapping border sockets to the parent zone).
    pub fn link_between_zones_is_allowed(&self, from: Option<usize>, to: Option<usize>) -> bool {
        match (from, to) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(f), Some(t)) => f == t || self.contains_zone_recursively(f, t),
        }
    }
    pub fn link_between_sockets_is_allowed(&self, from_node: i32, to_node: i32) -> bool {
        self.link_between_zones_is_allowed(self.get_zone_by_node(from_node),
                                           self.get_zone_by_node(to_node))
    }
    /// Zones a link enters going from `outer` (None = root) into `inner`.
    pub fn get_zones_to_enter(&self, outer: Option<usize>, inner: usize) -> Vec<usize> {
        let mut chain = Vec::new();
        let mut cur = Some(inner);
        while let Some(z) = cur {
            if Some(z) == outer { break; }
            chain.push(z);
            cur = self.zones.get(z).and_then(|zone| zone.parent_zone);
        }
        chain.reverse(); chain
    }
    pub fn get_zones_to_enter_from_root(&self, zone: usize) -> Vec<usize> {
        self.get_zones_to_enter(None, zone)
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn zone_rules() {
    let mut zs = BNodeTreeZones::default();
    zs.zones.push(BNodeTreeZone { index: 0, depth: 0, child_zones: vec![1], child_node_ids: vec![10], ..Default::default() });
    zs.zones.push(BNodeTreeZone { index: 1, depth: 1, parent_zone: Some(0), child_node_ids: vec![11], ..Default::default() });
    zs.zone_by_node_id.insert(11, 1);
    assert!(zs.contains_node_recursively(0, 11));
    assert!(!zs.link_between_zones_is_allowed(Some(1), None));
    assert!(zs.link_between_zones_is_allowed(None, Some(1)));
    assert_eq!(zs.get_zones_to_enter_from_root(1), vec![0, 1]);
} }

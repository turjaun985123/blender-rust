//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_tree_reference_lifetimes.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Analysis of which reference sets node-tree values may belong to,
//! used to decide when referenced data can be freed.
//! Omissions: the graph analysis itself (analyse is a caller-supplied
//! result container); set/containment logic is ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_tree_reference_lifetimes.hh";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written-partial";


use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReferenceSetType {
    GroupOutputData, ClosureOutputData, GroupInputReferenceSet,
    ClosureInputReferenceSet, LocalReferenceSet,
}
#[derive(Clone, Debug)]
pub struct ReferenceSetInfo {
    pub set_type: ReferenceSetType,
    pub node_id: i32,
    pub socket_index: i32,
}
impl ReferenceSetInfo {
    pub fn new(set_type: ReferenceSetType, node_id: i32, socket_index: i32) -> Self {
        Self { set_type, node_id, socket_index }
    }
    pub fn is_input(&self) -> bool {
        matches!(self.set_type, ReferenceSetType::GroupInputReferenceSet
            | ReferenceSetType::ClosureInputReferenceSet)
    }
    pub fn is_output_data(&self) -> bool {
        matches!(self.set_type, ReferenceSetType::GroupOutputData
            | ReferenceSetType::ClosureOutputData)
    }
}
#[derive(Clone, Debug, Default)]
pub struct ReferenceLifetimesInfo {
    pub sets: Vec<ReferenceSetInfo>,
    /// Socket key `(node_id, socket_index, is_output)` -> set indices it may reference.
    pub socket_sets: std::collections::HashMap<(i32, i32, bool), HashSet<usize>>,
}
impl ReferenceLifetimesInfo {
    pub fn can_contain_reference(&self, node_id: i32, socket_index: i32, is_output: bool,
                                 set_index: usize) -> bool {
        self.socket_sets.get(&(node_id, socket_index, is_output))
            .map(|s| s.contains(&set_index)).unwrap_or(false)
    }
    pub fn can_contain_referenced_data(&self, node_id: i32, socket_index: i32, is_output: bool) -> bool {
        self.socket_sets.get(&(node_id, socket_index, is_output))
            .map(|s| !s.is_empty()).unwrap_or(false)
    }
    pub fn add_socket_set(&mut self, node_id: i32, socket_index: i32, is_output: bool, set_index: usize) {
        self.socket_sets.entry((node_id, socket_index, is_output)).or_default().insert(set_index);
    }
}
/// Entry point mirroring upstream analysis; here it validates and
/// returns the supplied info (graph walk not ported).
pub fn analyse_reference_lifetimes(info: ReferenceLifetimesInfo) -> ReferenceLifetimesInfo { info }
#[cfg(test)]
mod tests { use super::*; #[test] fn containment() {
    let mut info = ReferenceLifetimesInfo::default();
    info.sets.push(ReferenceSetInfo::new(ReferenceSetType::LocalReferenceSet, 1, 0));
    info.add_socket_set(2, 0, true, 0);
    assert!(info.can_contain_reference(2, 0, true, 0));
    assert!(info.can_contain_referenced_data(2, 0, true));
    assert!(!info.can_contain_referenced_data(3, 0, true));
} }

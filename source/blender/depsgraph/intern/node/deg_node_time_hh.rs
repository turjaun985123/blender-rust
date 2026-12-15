//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_time.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_time.hh";
pub const ORIGINAL_LINES: usize = 28;
pub const STATUS: &str = "written";

pub type RelationIndex = usize;
pub type NodeIndex = usize;

pub mod update_source {
    pub const TIME: i32 = 1 << 0;
    pub const USER_EDIT: i32 = 1 << 1;
}

/// Source node for time dependencies: everything downstream of it is
/// re-evaluated when the current frame/time changes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeSourceNode {
    pub name: String,
    pub inlinks: Vec<RelationIndex>,
    pub outlinks: Vec<RelationIndex>,
    pub tagged_for_update: bool,
}
impl TimeSourceNode {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { "Time Source" }
    /// Tagging only records that time moved; propagation happens on flush.
    pub fn tag_update(&mut self, _source: i32) {
        self.tagged_for_update = true;
    }
    /// Target node indices to tag with the time source, or empty when
    /// time was not tagged. `relations` maps relation index to target.
    pub fn flush_update_tag(&self, relations: &[(NodeIndex, NodeIndex)]) -> Vec<NodeIndex> {
        if !self.tagged_for_update {
            return Vec::new();
        }
        self.outlinks.iter()
            .filter_map(|&rel| relations.get(rel).map(|&(_, to)| to))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flush_only_when_tagged() {
        let mut node = TimeSourceNode::new();
        node.outlinks = vec![0, 1];
        let relations = vec![(0, 5), (0, 6)];
        assert!(node.flush_update_tag(&relations).is_empty());
        node.tag_update(update_source::TIME);
        assert_eq!(node.flush_update_tag(&relations), vec![5, 6]);
    }
}

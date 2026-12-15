//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_time.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_time.cc";
pub const ORIGINAL_LINES: usize = 32;
pub const STATUS: &str = "written";

pub type NodeIndex = usize;

pub const UPDATE_SOURCE_TIME: i32 = 1 << 0;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Relation {
    pub from: NodeIndex,
    pub to: NodeIndex,
    pub name: &'static str,
    pub flag: i32,
}

/// A downstream node that can receive an update tag.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaggableNode {
    pub tagged_sources: i32,
    pub tag_count: usize,
}
impl TaggableNode {
    pub fn tag_update(&mut self, source: i32) {
        self.tagged_sources |= source;
        self.tag_count += 1;
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeSourceNode {
    pub outlinks: Vec<usize>,
    pub tagged_for_update: bool,
}
impl TimeSourceNode {
    /// Any tag on the time source just records that time changed.
    pub fn tag_update(&mut self, _source: i32) {
        self.tagged_for_update = true;
    }
    /// Propagate the tag to every downstream node with the time source.
    /// Does nothing when time was not tagged. Faithful to upstream, the
    /// flag itself is left set; clearing is the flush/clear-tags pass's
    /// job. Returns how many nodes were tagged.
    pub fn flush_update_tag(
        &self,
        relations: &[Relation],
        nodes: &mut [TaggableNode],
    ) -> usize {
        if !self.tagged_for_update {
            return 0;
        }
        let mut count = 0;
        for &rel_index in &self.outlinks {
            if let Some(rel) = relations.get(rel_index) {
                if let Some(node) = nodes.get_mut(rel.to) {
                    node.tag_update(UPDATE_SOURCE_TIME);
                    count += 1;
                }
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flush_tags_downstream_with_time_source() {
        let relations = vec![
            Relation { from: 0, to: 1, name: "time", flag: 0 },
            Relation { from: 0, to: 2, name: "time", flag: 0 },
        ];
        let mut nodes = vec![TaggableNode::default(); 3];
        let mut source = TimeSourceNode { outlinks: vec![0, 1], tagged_for_update: false };
        assert_eq!(source.flush_update_tag(&relations, &mut nodes), 0);
        source.tag_update(UPDATE_SOURCE_TIME);
        assert_eq!(source.flush_update_tag(&relations, &mut nodes), 2);
        assert_eq!(nodes[1].tagged_sources, UPDATE_SOURCE_TIME);
        assert_eq!(nodes[2].tag_count, 1);
        assert_eq!(nodes[0].tag_count, 0);
    }
}

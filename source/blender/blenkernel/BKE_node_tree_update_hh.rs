//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_tree_update.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Tagging node trees/nodes/sockets/links as needing updates.
//! Omissions: Main/depsgraph propagation; tags accumulate in a record.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_tree_update.hh";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeTreeUpdateExtraParams {
    pub do_id_user_decrement: bool,
    pub is_new_node: bool,
}
#[derive(Clone, Debug, Default)]
pub struct NodeTreeUpdateTags {
    pub all: bool,
    pub node_property: Vec<i32>, pub node_new: Vec<i32>, pub node_removed: Vec<i32>,
    pub node_mute: Vec<i32>, pub node_internal_link: Vec<i32>, pub node_type: Vec<i32>,
    pub socket_property: Vec<i32>, pub socket_new: Vec<i32>, pub socket_type: Vec<i32>,
    pub socket_availability: Vec<i32>, pub socket_removed: Vec<i32>,
    pub link_changed: bool, pub link_removed: bool, pub link_added: bool, pub link_mute: bool,
    pub active_output_changed: bool, pub missing_runtime_data: bool,
    pub parent_change: Vec<i32>, pub id_changed: Vec<i32>, pub image_user_changed: Vec<i32>,
    pub topology_changed: bool,
}
impl NodeTreeUpdateTags {
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn needs_topology_update(&self) -> bool {
        self.all || self.topology_changed || !self.node_new.is_empty()
            || !self.node_removed.is_empty() || self.link_added || self.link_removed
    }
}
macro_rules! tag_fn { ($name:ident, $field:ident) => {
    pub fn $name(tags: &mut NodeTreeUpdateTags, id: i32) { tags.$field.push(id); }
} }
pub fn bke_ntree_update_tag_all(tags: &mut NodeTreeUpdateTags) { tags.all = true; tags.topology_changed = true; }
tag_fn!(bke_ntree_update_tag_node_property, node_property);
tag_fn!(bke_ntree_update_tag_node_new, node_new);
tag_fn!(bke_ntree_update_tag_node_removed, node_removed);
tag_fn!(bke_ntree_update_tag_node_mute, node_mute);
tag_fn!(bke_ntree_update_tag_node_internal_link, node_internal_link);
tag_fn!(bke_ntree_update_tag_node_type, node_type);
tag_fn!(bke_ntree_update_tag_socket_property, socket_property);
tag_fn!(bke_ntree_update_tag_socket_new, socket_new);
tag_fn!(bke_ntree_update_tag_socket_type, socket_type);
tag_fn!(bke_ntree_update_tag_socket_availability, socket_availability);
tag_fn!(bke_ntree_update_tag_socket_removed, socket_removed);
tag_fn!(bke_ntree_update_tag_parent_change, parent_change);
tag_fn!(bke_ntree_update_tag_id_changed, id_changed);
tag_fn!(bke_ntree_update_tag_image_user_changed, image_user_changed);
pub fn bke_ntree_update_tag_link_changed(tags: &mut NodeTreeUpdateTags) { tags.link_changed = true; }
pub fn bke_ntree_update_tag_link_removed(tags: &mut NodeTreeUpdateTags) { tags.link_removed = true; tags.topology_changed = true; }
pub fn bke_ntree_update_tag_link_added(tags: &mut NodeTreeUpdateTags) { tags.link_added = true; tags.topology_changed = true; }
pub fn bke_ntree_update_tag_link_mute(tags: &mut NodeTreeUpdateTags) { tags.link_mute = true; }
pub fn bke_ntree_update_tag_active_output_changed(tags: &mut NodeTreeUpdateTags) { tags.active_output_changed = true; }
pub fn bke_ntree_update_tag_missing_runtime_data(tags: &mut NodeTreeUpdateTags) { tags.missing_runtime_data = true; }
/// Update without a Main database: just reports whether work is pending.
pub fn bke_ntree_update_without_main(tags: &NodeTreeUpdateTags) -> bool { tags.needs_topology_update() }
#[cfg(test)]
mod tests { use super::*; #[test] fn tags() {
    let mut t = NodeTreeUpdateTags::default();
    bke_ntree_update_tag_node_new(&mut t, 3);
    assert!(t.needs_topology_update());
    t.clear(); assert!(!t.needs_topology_update());
} }

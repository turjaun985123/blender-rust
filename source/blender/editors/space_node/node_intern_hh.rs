//! Rust equivalent of upstream `node_intern.hh`: shared internal types,
//! layout constants and the declaration inventory of the node editor.
//! Implementations live in their own modules; this file carries the
//! data definitions and small inline logic from the header.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_intern.hh";
pub const ORIGINAL_LINES: u32 = 847;
pub const STATUS: &str =
    "written-partial: declarations inventoried as tables; implementations live in sibling modules, live Blender types are stand-ins";

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// Socket direction (DNA_node_types.h eNodeSocketInOut).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NodeSocketInOut {
    In = 1 << 0,
    Out = 1 << 1,
}

/// Minimal socket stand-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeSocket {
    pub identifier: String,
    pub in_out: NodeSocketInOut,
    pub owner_node_id: i32,
}

/// Minimal node stand-in: identity plus its sockets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Node {
    pub identifier: i32,
    pub sockets: Vec<NodeSocket>,
}

impl Node {
    pub fn find_socket(&self, identifier: &str, in_out: NodeSocketInOut) -> Option<&NodeSocket> {
        self.sockets
            .iter()
            .find(|s| s.identifier == identifier && s.in_out == in_out)
    }
    pub fn find_socket_mut(
        &mut self,
        identifier: &str,
        in_out: NodeSocketInOut,
    ) -> Option<&mut NodeSocket> {
        self.sockets
            .iter_mut()
            .find(|s| s.identifier == identifier && s.in_out == in_out)
    }
}

/// Reference to a socket by owner node id + identifier, stable across
/// topology changes that would invalidate a direct socket pointer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeAndSocket {
    pub node_id: i32,
    pub socket_identifier: String,
    pub in_out: NodeSocketInOut,
    pub link_muted: bool,
    pub multi_input_sort_id: Option<i32>,
}

impl NodeAndSocket {
    pub fn new(
        node_id: i32,
        socket_identifier: &str,
        in_out: NodeSocketInOut,
        link_muted: bool,
        multi_input_sort_id: Option<i32>,
    ) -> Self {
        Self {
            node_id,
            socket_identifier: socket_identifier.to_string(),
            in_out,
            link_muted,
            multi_input_sort_id,
        }
    }
    pub fn from_socket(socket: &NodeSocket, link_muted: bool) -> Self {
        Self::new(
            socket.owner_node_id,
            &socket.identifier,
            socket.in_out,
            link_muted,
            None,
        )
    }
    pub fn is_input(&self) -> bool {
        self.in_out == NodeSocketInOut::In
    }
    pub fn is_output(&self) -> bool {
        self.in_out == NodeSocketInOut::Out
    }
    pub fn find_socket_in_node<'a>(&self, node: &'a Node) -> Option<&'a NodeSocket> {
        if node.identifier != self.node_id {
            return None;
        }
        node.find_socket(&self.socket_identifier, self.in_out)
    }
    /// Hash matching the upstream field combination.
    pub fn default_hash(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.node_id.hash(&mut h);
        (self.in_out as i32).hash(&mut h);
        self.socket_identifier.hash(&mut h);
        self.link_muted.hash(&mut h);
        self.multi_input_sort_id.unwrap_or(0).hash(&mut h);
        h.finish()
    }
}

/// Mutable counterpart; converts to the const form.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MutableNodeAndSocket {
    pub node_id: i32,
    pub socket_identifier: String,
    pub in_out: NodeSocketInOut,
    pub link_muted: bool,
    pub multi_input_sort_id: Option<i32>,
}

impl MutableNodeAndSocket {
    pub fn as_const(&self) -> NodeAndSocket {
        NodeAndSocket {
            node_id: self.node_id,
            socket_identifier: self.socket_identifier.clone(),
            in_out: self.in_out,
            link_muted: self.link_muted,
            multi_input_sort_id: self.multi_input_sort_id,
        }
    }
    pub fn is_input(&self) -> bool {
        self.in_out == NodeSocketInOut::In
    }
    pub fn is_output(&self) -> bool {
        self.in_out == NodeSocketInOut::Out
    }
    pub fn find_socket_in_node_mut<'a>(&self, node: &'a mut Node) -> Option<&'a mut NodeSocket> {
        if node.identifier != self.node_id {
            return None;
        }
        node.find_socket_mut(&self.socket_identifier, self.in_out)
    }
}

/// A link being dragged by the modal link operator.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeLinkDrag {
    pub link_count: usize,
    pub in_out: Option<NodeSocketInOut>,
    pub has_draw_handle: bool,
    pub last_picked_multi_input_link: Option<usize>,
    pub last_hovered_node: Option<i32>,
    pub hovered_socket: Option<NodeAndSocket>,
    pub cursor: [i32; 2],
    pub start_node: Option<i32>,
    pub start_socket: Option<NodeAndSocket>,
    pub start_link_count: i32,
    pub swap_links: bool,
}

/// Temporary data for node insert offset (auto-offset).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeInsertOfsData {
    pub has_tree: bool,
    pub insert: Option<i32>,
    pub prev: Option<i32>,
    pub next: Option<i32>,
    pub has_anim_timer: bool,
}

/// Runtime state attached to a node-editor space.
#[derive(Clone, Debug, Default)]
pub struct SpaceNodeRuntime {
    pub aspect: f32,
    pub cursor: [f32; 2],
    pub frame_identifier_to_highlight: Option<i32>,
    pub comment_identifier_to_edit: Option<i32>,
    pub linkdrag: Option<Box<NodeLinkDrag>>,
    pub iofsd: Option<Box<NodeInsertOfsData>>,
    /// Nested-group preview caches keyed by compute-context hash.
    pub tree_previews_per_context: HashMap<u64, usize>,
    pub has_assets_for_menu: bool,
    /// Cached per-node socket-sync eligibility, reset on change.
    pub node_can_sync_states: HashMap<i32, bool>,
}

impl SpaceNodeRuntime {
    pub fn reset_sync_cache(&mut self) {
        self.node_can_sync_states.clear();
    }
    pub fn can_sync(&mut self, node_id: i32, compute: impl FnOnce() -> bool) -> bool {
        *self.node_can_sync_states.entry(node_id).or_insert_with(compute)
    }
}

/// Resize directions as bit flags.
pub mod resize_direction {
    pub const NONE: u32 = 0;
    pub const TOP: u32 = 1 << 0;
    pub const BOTTOM: u32 = 1 << 1;
    pub const RIGHT: u32 = 1 << 2;
    pub const LEFT: u32 = 1 << 3;
}

/// Layout metrics derived from the widget unit (upstream macros).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeLayoutMetrics {
    pub basis_rad: f32,
    pub node_dys: f32,
    pub node_dy: f32,
    pub item_spacing_y: f32,
    pub margin_x: f32,
    pub socksize: f32,
    pub multi_input_link_gap: f32,
    pub resize_margin: f32,
}

pub const NODE_LINK_RESOL: usize = 12;

impl NodeLayoutMetrics {
    pub fn from_widget_unit(widget_unit: f32) -> Self {
        Self {
            basis_rad: 0.2 * widget_unit,
            node_dys: widget_unit / 2.0,
            node_dy: widget_unit,
            item_spacing_y: 0.1 * widget_unit,
            margin_x: 1.2 * widget_unit,
            socksize: 0.25 * widget_unit,
            multi_input_link_gap: 0.25 * widget_unit,
            resize_margin: 0.20 * widget_unit,
        }
    }
    pub fn node_width(&self, width: f32, ui_scale: f32) -> f32 {
        width * ui_scale
    }
    pub fn node_height(&self, height: f32, ui_scale: f32) -> f32 {
        height * ui_scale
    }
}

/// Controls interface generation when copying node sets into a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeSetInterfaceParams {
    pub skip_hidden: bool,
    pub skip_unconnected: bool,
    pub add_external_links: bool,
    pub use_unique_input: bool,
    pub use_unique_output: bool,
}

impl Default for NodeSetInterfaceParams {
    fn default() -> Self {
        Self {
            skip_hidden: false,
            skip_unconnected: true,
            add_external_links: true,
            use_unique_input: true,
            use_unique_output: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InterfaceSocketData {
    pub internal_sockets: Vec<NodeAndSocket>,
    pub external_sockets: Vec<MutableNodeAndSocket>,
    pub hidden: bool,
    pub collapsed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InterfacePanelData {
    pub collapsed: bool,
}

/// Maps interface items (by identifier) to internal/external sockets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeTreeInterfaceMapping {
    pub socket_data: HashMap<String, InterfaceSocketData>,
    pub panel_data: HashMap<String, InterfacePanelData>,
}

/// Nodes copied into a destination tree, with original->copy mapping.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeSetCopy {
    pub dst_tree_id: i32,
    pub node_map: HashMap<i32, i32>,
    pub node_identifier_map: HashMap<i32, i32>,
}

impl NodeSetCopy {
    pub fn from_nodes(dst_tree_id: i32, src_node_ids: &[i32], first_new_id: i32) -> Self {
        let mut copy = Self { dst_tree_id, ..Default::default() };
        for (i, src) in src_node_ids.iter().enumerate() {
            let new_id = first_new_id + i as i32;
            copy.node_map.insert(*src, new_id);
            copy.node_identifier_map.insert(*src, new_id);
        }
        copy
    }
    pub fn copied_id(&self, src_id: i32) -> Option<i32> {
        self.node_map.get(&src_id).copied()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupInputOutputNodes {
    pub input_node: Option<i32>,
    pub output_node: Option<i32>,
}

/// Proxy nodes replacing a group interface after ungrouping, keyed by
/// interface socket identifier; values may be absent.
pub type InterfaceProxyNodes = HashMap<String, Option<i32>>;

/// One declared function in the header inventory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub source_file: &'static str,
    pub name: &'static str,
}

const fn decl(source_file: &'static str, name: &'static str) -> Declaration {
    Declaration { source_file, name }
}

/// Declaration inventory grouped by implementing file (upstream order).
pub const DECLARATIONS: &[Declaration] = &[
    decl("space_node.cc", "space_node_group_offset"),
    decl("space_node.cc", "node_get_resize_cursor"),
    decl("node_draw.cc", "node_socket_color_get"),
    decl("node_draw.cc", "node_draw_space"),
    decl("node_draw.cc", "node_socket_add_tooltip"),
    decl("node_draw.cc", "tree_draw_order_update"),
    decl("node_draw.cc", "tree_draw_order_calc_nodes"),
    decl("node_draw.cc", "tree_draw_order_calc_nodes_reversed"),
    decl("node_draw.cc", "node_set_cursor"),
    decl("node_draw.cc", "node_to_view"),
    decl("node_draw.cc", "node_to_updated_rect"),
    decl("node_draw.cc", "node_from_view"),
    decl("node_ops.cc", "node_operatortypes"),
    decl("node_ops.cc", "node_keymap"),
    decl("node_select.cc", "node_frame_rect_inside"),
    decl("node_select.cc", "node_or_socket_isect_event"),
    decl("node_select.cc", "node_under_mouse_get"),
    decl("node_select.cc", "node_deselect_all"),
    decl("node_select.cc", "node_socket_select"),
    decl("node_select.cc", "node_socket_deselect"),
    decl("node_select.cc", "node_deselect_all_input_sockets"),
    decl("node_select.cc", "node_deselect_all_output_sockets"),
    decl("node_select.cc", "node_select_paired"),
    decl("node_select.cc", "node_select_single"),
    decl("node_view.cc", "space_node_view_flag"),
    decl("drawnode.cc", "socket_link_connection_location"),
    decl("drawnode.cc", "node_get_resize_direction"),
    decl("drawnode.cc", "UI_node_socket_draw_cache_flush"),
    decl("drawnode.cc", "nodesocket_batch_start"),
    decl("drawnode.cc", "nodesocket_batch_end"),
    decl("drawnode.cc", "nodelink_batch_start"),
    decl("drawnode.cc", "nodelink_batch_end"),
    decl("drawnode.cc", "node_draw_link"),
    decl("drawnode.cc", "node_draw_link_dragged"),
    decl("drawnode.cc", "node_draw_link_bezier"),
    decl("drawnode.cc", "node_link_bezier_points_dragged"),
    decl("drawnode.cc", "node_link_bezier_points_evaluated"),
    decl("drawnode.cc", "link_path_intersection"),
    decl("drawnode.cc", "draw_nodespace_back_pix"),
    decl("node_group.cc", "node_group_idname"),
    decl("node_relationships.cc", "update_multi_input_indices_for_removed_links"),
    decl("node_relationships.cc", "all_links_muted"),
    decl("node_relationships.cc", "get_main_socket"),
    decl("node_relationships.cc", "node_link_modal_keymap"),
    decl("node_relationships.cc", "node_resize_modal_keymap"),
    decl("node_edit.cc", "node_link_calculate_multi_input_position"),
    decl("node_edit.cc", "node_socket_calculate_height"),
    decl("node_edit.cc", "composite_node_active"),
    decl("node_edit.cc", "composite_node_editable"),
    decl("node_edit.cc", "node_has_hidden_sockets"),
    decl("node_edit.cc", "node_set_hidden_sockets"),
    decl("node_edit.cc", "node_is_previewable"),
    decl("node_edit.cc", "node_render_changed_exec"),
    decl("node_edit.cc", "node_find_indicated_socket"),
    decl("node_edit.cc", "node_link_dim_factor"),
    decl("node_edit.cc", "node_link_is_hidden_or_dimmed"),
    decl("node_edit.cc", "remap_node_pairing"),
    decl("node_geometry_attribute_search.cc", "node_geometry_add_attribute_search_button"),
    decl("node_geometry_layer_search.cc", "node_geometry_add_layer_search_button"),
    decl("node_geometry_volume_grid_search.cc", "node_geometry_add_volume_grid_search_button"),
    decl("node_bundle_type_search.cc", "node_bundle_type_add_string_search_button"),
    decl("node_context_path.cc", "context_path_for_space_node"),
    decl("link_drag_search.cc", "invoke_node_link_drag_add_menu"),
    decl("link_drag_search.cc", "NODE_OT_link_drag_operation_test"),
    decl("node_sync_sockets.cc", "NODE_OT_sockets_sync"),
    decl("node_socket_tooltip.cc", "build_socket_tooltip"),
    decl("node_tree_interface_ui.cc", "node_tree_interface_panel_register"),
    decl("node_copy_util.cc", "build_node_set_interface"),
    decl("node_copy_util.cc", "build_node_declaration_interface"),
    decl("node_copy_util.cc", "map_group_node_interface"),
    decl("node_copy_util.cc", "connect_copied_nodes_to_interface"),
    decl("node_copy_util.cc", "connect_copied_nodes_to_external_sockets"),
    decl("node_copy_util.cc", "connect_group_node_to_external_sockets"),
    decl("node_copy_util.cc", "update_nested_node_refs_after_moving_nodes_into_group"),
    decl("node_copy_util.cc", "update_nested_node_refs_after_ungroup"),
];

/// Operator registration callbacks declared in the header.
pub const OPERATOR_DECLARATIONS: &[&str] = &[
    "NODE_OT_select", "NODE_OT_select_all", "NODE_OT_select_linked_to",
    "NODE_OT_select_linked_from", "NODE_OT_select_box", "NODE_OT_select_circle",
    "NODE_OT_select_lasso", "NODE_OT_select_grouped", "NODE_OT_select_same_type_step",
    "NODE_OT_find_node", "NODE_OT_view_all", "NODE_OT_view_selected",
    "NODE_OT_backimage_move", "NODE_OT_backimage_zoom", "NODE_OT_backimage_fit",
    "NODE_OT_backimage_sample", "NODE_OT_add_reroute", "NODE_OT_add_group",
    "NODE_OT_add_group_asset", "NODE_OT_add_object", "NODE_OT_add_collection",
    "NODE_OT_add_image", "NODE_OT_add_mask", "NODE_OT_add_material",
    "NODE_OT_add_color", "NODE_OT_add_import_node", "NODE_OT_swap_group_asset",
    "NODE_OT_new_node_tree", "NODE_OT_new_compositing_node_group",
    "NODE_OT_duplicate_compositing_modifier_node_group",
    "NODE_OT_new_compositor_sequencer_node_group", "NODE_OT_add_group_input_node",
    "NODE_OT_group_make", "NODE_OT_group_insert", "NODE_OT_group_ungroup",
    "NODE_OT_group_separate", "NODE_OT_group_edit", "NODE_OT_group_enter_exit",
    "NODE_OT_default_group_width_set", "NODE_OT_link", "NODE_OT_link_make",
    "NODE_OT_links_cut", "NODE_OT_links_detach", "NODE_OT_links_mute",
    "NODE_OT_parent_set", "NODE_OT_join", "NODE_OT_attach", "NODE_OT_detach",
    "NODE_OT_join_nodes", "NODE_OT_link_viewer", "NODE_OT_insert_offset",
    "NODE_OT_duplicate", "NODE_OT_delete", "NODE_OT_delete_reconnect",
    "NODE_OT_resize", "NODE_OT_mute_toggle", "NODE_OT_comment_edit",
    "NODE_OT_collapse_toggle", "NODE_OT_hide_socket_toggle", "NODE_OT_preview_toggle",
    "NODE_OT_options_toggle", "NODE_OT_node_copy_color", "NODE_OT_deactivate_viewer",
    "NODE_OT_activate_viewer", "NODE_OT_toggle_viewer",
    "NODE_OT_test_inlining_shader_nodes", "NODE_OT_read_viewlayers",
    "NODE_OT_render_changed", "NODE_OT_clipboard_copy", "NODE_OT_clipboard_paste",
    "NODE_OT_shader_script_update", "NODE_OT_viewer_border",
    "NODE_OT_clear_viewer_border", "NODE_OT_cryptomatte_layer_add",
    "NODE_OT_cryptomatte_layer_remove",
];

/// Gizmo group registration callbacks declared in the header.
pub const GIZMO_DECLARATIONS: &[&str] = &[
    "NODE_GGT_backdrop_transform",
    "NODE_GGT_backdrop_crop",
    "NODE_GGT_backdrop_glare",
    "NODE_GGT_backdrop_corner_pin",
    "NODE_GGT_backdrop_box_mask",
    "NODE_GGT_backdrop_ellipse_mask",
    "NODE_GGT_backdrop_split",
    "NODE_GGT_compositor_translate",
    "NODE_GGT_compositor_transform",
    "NODE_GGT_compositor_scale",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_and_socket_lookup_and_hash() {
        let node = Node {
            identifier: 4,
            sockets: vec![NodeSocket {
                identifier: "Value".into(),
                in_out: NodeSocketInOut::Out,
                owner_node_id: 4,
            }],
        };
        let ref_ = NodeAndSocket::from_socket(&node.sockets[0], false);
        assert!(ref_.is_output() && !ref_.is_input());
        assert!(ref_.find_socket_in_node(&node).is_some());
        let other = Node { identifier: 9, sockets: vec![] };
        assert!(ref_.find_socket_in_node(&other).is_none());
        assert_eq!(ref_.default_hash(), ref_.clone().default_hash());
        let muted = NodeAndSocket::new(4, "Value", NodeSocketInOut::Out, true, None);
        assert_ne!(ref_, muted);
    }

    #[test]
    fn metrics_and_defaults() {
        let m = NodeLayoutMetrics::from_widget_unit(20.0);
        assert_eq!(m.node_dy, 20.0);
        assert_eq!(m.node_dys, 10.0);
        assert!((m.socksize - 5.0).abs() < 1e-6);
        let p = NodeSetInterfaceParams::default();
        assert!(!p.skip_hidden && p.skip_unconnected && p.add_external_links);
        assert!(p.use_unique_input && !p.use_unique_output);
        assert_eq!(resize_direction::TOP | resize_direction::RIGHT, 0b0101);
    }

    #[test]
    fn runtime_cache_and_copy() {
        let mut rt = SpaceNodeRuntime::default();
        assert!(rt.can_sync(1, || true));
        assert!(rt.can_sync(1, || false)); // cached
        rt.reset_sync_cache();
        assert!(!rt.can_sync(1, || false));
        let copy = NodeSetCopy::from_nodes(7, &[10, 11], 100);
        assert_eq!(copy.copied_id(11), Some(101));
        assert_eq!(copy.copied_id(12), None);
    }

    #[test]
    fn inventories() {
        assert!(DECLARATIONS.iter().any(|d| d.name == "tree_draw_order_update"));
        assert_eq!(GIZMO_DECLARATIONS.len(), 10);
        assert!(OPERATOR_DECLARATIONS.contains(&"NODE_OT_group_make"));
    }
}

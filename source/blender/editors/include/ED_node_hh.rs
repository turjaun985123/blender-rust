//! Node editor API: operators, keymaps, selection, clipboard and node-tree utilities.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_node.hh";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str = "written-partial: node selection/clipboard logic over stand-ins; node-tree storage and UI execution recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "SpaceNode"),
    ("struct", "ARegion"),
    ("struct", "Main"),
    ("struct", "bContext"),
    ("struct", "bNodeSocket"),
    ("struct", "bNodeTree"),
    ("struct", "bNodeTreeInterfacePanel"),
    ("struct", "bNodeTreeInterfaceSocket"),
    ("struct", "Object"),
    ("struct", "rcti"),
    ("struct", "rctf"),
    ("struct", "NodesModifierData"),
    ("class", "bNodeTreeZone"),
    ("struct", "Layout"),
    ("class", "ItemDeclaration"),
    ("struct", "ObjectAndModifier"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "tree_update", signature: "void tree_update(const bContext *C)", category: "editor" },
    FunctionSpec { name: "grid_size_get", signature: "float grid_size_get()", category: "editor" },
    FunctionSpec { name: "nearest_node_grid_coord", signature: "float nearest_node_grid_coord(float co)", category: "editor" },
    FunctionSpec { name: "snode_set_context", signature: "void snode_set_context(const bContext &C)", category: "editor" },
    FunctionSpec { name: "get_selected_nodes", signature: "VectorSet<bNode *> get_selected_nodes(bNodeTree &node_tree)", category: "selection" },
    FunctionSpec { name: "node_insert_on_link_flags_set", signature: "void node_insert_on_link_flags_set(SpaceNode &snode, const ARegion &region, bool attach_enabled, bool is_new_node)", category: "editor" },
    FunctionSpec { name: "node_insert_on_frame_flag_set", signature: "void node_insert_on_frame_flag_set(SpaceNode &snode, ARegion &region, const int2 &cursor)", category: "editor" },
    FunctionSpec { name: "node_insert_on_frame_flag_clear", signature: "void node_insert_on_frame_flag_clear(SpaceNode &snode)", category: "editor" },
    FunctionSpec { name: "node_insert_on_link_flags", signature: "void node_insert_on_link_flags(Main &bmain, SpaceNode &snode, bool is_new_node)", category: "editor" },
    FunctionSpec { name: "node_insert_on_link_flags_clear", signature: "void node_insert_on_link_flags_clear(bNodeTree &node_tree)", category: "editor" },
    FunctionSpec { name: "node_socket_draw", signature: "void node_socket_draw(bNodeSocket *sock, const rcti *rect, const float color[4], float scale)", category: "draw" },
    FunctionSpec { name: "node_draw_nodesocket", signature: "void node_draw_nodesocket(const rctf *rect, const float color_inner[4], const float color_outline[4], float outline_thickness, int shape, float aspect)", category: "draw" },
    FunctionSpec { name: "std_node_socket_colors_get", signature: "void std_node_socket_colors_get(int socket_type, float *r_color)", category: "editor" },
    FunctionSpec { name: "find_nested_node_id_in_root", signature: "std::optional<nodes::FoundNestedNodeID> find_nested_node_id_in_root(const SpaceNode &snode, const bNode &node)", category: "editor" },
    FunctionSpec { name: "find_nested_node_id_in_root", signature: "std::optional<nodes::FoundNestedNodeID> find_nested_node_id_in_root(const bNodeTree &root_tree, const ComputeContext *compute_context, const int node_id)", category: "editor" },
    FunctionSpec { name: "get_space_editor_object", signature: "Object * get_space_editor_object(const bContext *C)", category: "editor" },
    FunctionSpec { name: "get_geometry_nodes_modifier_for_node_editor", signature: "std::optional<ObjectAndModifier> get_geometry_nodes_modifier_for_node_editor(const SpaceNode &snode)", category: "editor" },
    FunctionSpec { name: "node_editor_is_for_geometry_nodes_modifier", signature: "bool node_editor_is_for_geometry_nodes_modifier(const SpaceNode &snode, const Object &object, const NodesModifierData &nmd)", category: "editor" },
    FunctionSpec { name: "compute_context_for_edittree", signature: "const ComputeContext * compute_context_for_edittree(const SpaceNode &snode, bke::ComputeContextCache &compute_context_cache)", category: "editor" },
    FunctionSpec { name: "compute_context_for_edittree_socket", signature: "const ComputeContext * compute_context_for_edittree_socket(const SpaceNode &snode, bke::ComputeContextCache &compute_context_cache, const bNodeSocket &socket)", category: "editor" },
    FunctionSpec { name: "compute_context_for_edittree_node", signature: "const ComputeContext * compute_context_for_edittree_node(const SpaceNode &snode, bke::ComputeContextCache &compute_context_cache, const bNode &node)", category: "editor" },
    FunctionSpec { name: "compute_context_for_zone", signature: "const ComputeContext * compute_context_for_zone(const bke::bNodeTreeZone &zone, bke::ComputeContextCache &compute_context_cache, const ComputeContext *parent_compute_context)", category: "editor" },
    FunctionSpec { name: "compute_context_for_zones", signature: "const ComputeContext * compute_context_for_zones(const Span<const bke::bNodeTreeZone *> zones, bke::ComputeContextCache &compute_context_cache, const ComputeContext *parent_compute_context)", category: "editor" },
    FunctionSpec { name: "ui_template_node_asset_menu_items", signature: "void ui_template_node_asset_menu_items(ui::Layout &layout, const bContext &C, StringRef catalog_path, const ui::NodeAssetMenuOperatorType operator_type)", category: "menu" },
    FunctionSpec { name: "node_can_sync_cache_get", signature: "Map<int, bool> & node_can_sync_cache_get(SpaceNode &snode)", category: "editor" },
    FunctionSpec { name: "node_tree_interface_draw", signature: "void node_tree_interface_draw(bContext &C, ui::Layout &layout, bNodeTree &tree)", category: "draw" },
    FunctionSpec { name: "node_socket_get_label", signature: "const char * node_socket_get_label(const bNodeSocket *socket, const char *panel_label = nullptr)", category: "editor" },
    FunctionSpec { name: "node_socket_get_description", signature: "const char * node_socket_get_description(const bNodeSocket *socket)", category: "editor" },
    FunctionSpec { name: "node_bounds", signature: "std::optional<Bounds<float2>> node_bounds(Span<const bNode *> nodes)", category: "editor" },
    FunctionSpec { name: "node_location_bounds", signature: "std::optional<Bounds<float2>> node_location_bounds(Span<const bNode *> nodes)", category: "editor" },
    FunctionSpec { name: "find_common_parent_node", signature: "bNode * find_common_parent_node(Span<bNode *> nodes)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug)]
pub struct EditorNode { pub name: String, pub idname: String, pub location: [f32; 2],
    pub selected: bool, pub active: bool, pub parent: Option<String>, pub muted: bool }
#[derive(Clone, Debug, Default)]
pub struct NodeTreeEdit { pub nodes: Vec<EditorNode>, pub links: Vec<(String, String)> }
impl NodeTreeEdit {
    pub fn select_all(&mut self, action: i32) {
        for n in &mut self.nodes {
            n.selected = match action { 0 => false, 1 => true, _ => !n.selected };
        }
    }
    pub fn active_node(&self) -> Option<&EditorNode> { self.nodes.iter().find(|n| n.active) }
    pub fn set_active(&mut self, name: &str) -> bool {
        if !self.nodes.iter().any(|n| n.name == name) { return false; }
        for n in &mut self.nodes { n.active = n.name == name; }
        true
    }
    pub fn selected_names(&self) -> Vec<&str> {
        self.nodes.iter().filter(|n| n.selected).map(|n| n.name.as_str()).collect()
    }
    /// Clipboard copy: selected nodes plus links internal to the selection.
    pub fn clipboard_copy(&self) -> (Vec<EditorNode>, Vec<(String, String)>) {
        let names = self.selected_names();
        (self.nodes.iter().filter(|n| n.selected).cloned().collect(),
         self.links.iter().filter(|(a, b)| names.contains(&a.as_str())
             && names.contains(&b.as_str())).cloned().collect())
    }
    pub fn delete_selected(&mut self) -> usize {
        let names: Vec<String> = self.selected_names().iter().map(|s| s.to_string()).collect();
        let before = self.nodes.len();
        self.nodes.retain(|n| !n.selected);
        self.links.retain(|(a, b)| !names.contains(a) && !names.contains(b));
        before - self.nodes.len()
    }
    pub fn unique_name(&self, wanted: &str) -> String {
        if !self.nodes.iter().any(|n| n.name == wanted) { return wanted.to_string(); }
        for i in 1..1000 {
            let candidate = format!("{wanted}.{i:03}");
            if !self.nodes.iter().any(|n| n.name == candidate) { return candidate; }
        }
        wanted.to_string()
    }
    pub fn frame_children(&self, frame: &str) -> Vec<&EditorNode> {
        self.nodes.iter().filter(|n| n.parent.as_deref() == Some(frame)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("tree_update").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}

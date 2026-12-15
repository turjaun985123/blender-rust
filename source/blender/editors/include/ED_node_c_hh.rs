//! Node editor C API: tree path stack, node/socket type registration and grid constants.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_node_c.hh";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written-partial: node tree path/type logic over stand-ins; RNA node type registration recorded as actions";

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("NODE_GRID_UNIT", "20.0f"),
    ("NODE_GRID_STEP_SIZE", "(NODE_GRID_UNIT * UI_SCALE_FAC) /* Size of node snap grid. */"),
    ("NODE_EDGE_PAN_INSIDE_PAD", "2"),
    ("NODE_EDGE_PAN_OUTSIDE_PAD", "0 /* Disable clamping for node panning, use whole screen. */"),
    ("NODE_EDGE_PAN_SPEED_RAMP", "1"),
    ("NODE_EDGE_PAN_MAX_SPEED", "26 /* In UI units per second, slower than default. */"),
    ("NODE_EDGE_PAN_DELAY", "0.5f"),
    ("NODE_EDGE_PAN_ZOOM_INFLUENCE", "0.5f"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
pub const NODE_GRID_UNIT: f32 = 20.0;
pub const NODE_EDGE_PAN_INSIDE_PAD: i64 = 2;
pub const NODE_EDGE_PAN_OUTSIDE_PAD: i64 = 0;
pub const NODE_EDGE_PAN_SPEED_RAMP: i64 = 1;
pub const NODE_EDGE_PAN_MAX_SPEED: i64 = 26;
pub const NODE_EDGE_PAN_DELAY: f32 = 0.5;
pub const NODE_EDGE_PAN_ZOOM_INFLUENCE: f32 = 0.5;

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ARegion"),
    ("struct", "ID"),
    ("struct", "Main"),
    ("struct", "Scene"),
    ("struct", "SpaceNode"),
    ("struct", "wmWindow"),
    ("struct", "Tex"),
    ("struct", "View2D"),
    ("struct", "ViewLayer"),
    ("struct", "bContext"),
    ("struct", "bNode"),
    ("struct", "bNodeTree"),
    ("struct", "bNodeTreeType"),
    ("struct", "bNodeType"),
    ("struct", "bNodeSocketType"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_node_cursor_location_get", signature: "void ED_node_cursor_location_get(const SpaceNode *snode, float value[2])", category: "editor" },
    FunctionSpec { name: "ED_node_cursor_location_set", signature: "void ED_node_cursor_location_set(SpaceNode *snode, const float value[2])", category: "editor" },
    FunctionSpec { name: "ED_node_tree_path_length", signature: "int ED_node_tree_path_length(SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_tree_path_get", signature: "void ED_node_tree_path_get(SpaceNode *snode, char *value)", category: "editor" },
    FunctionSpec { name: "ED_node_tree_start", signature: "void ED_node_tree_start(ARegion *region, SpaceNode *snode, bNodeTree *ntree, ID *id, ID *from)", category: "editor" },
    FunctionSpec { name: "ED_node_tree_push", signature: "void ED_node_tree_push(ARegion *region, SpaceNode *snode, bNodeTree *ntree, bNode *gnode)", category: "editor" },
    FunctionSpec { name: "ED_node_tree_pop", signature: "void ED_node_tree_pop(ARegion *region, SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_tree_depth", signature: "int ED_node_tree_depth(SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_tree_get", signature: "bNodeTree * ED_node_tree_get(SpaceNode *snode, int level)", category: "editor" },
    FunctionSpec { name: "ED_node_set_active_viewer_key", signature: "void ED_node_set_active_viewer_key(SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_init_butfuncs", signature: "void ED_node_init_butfuncs()", category: "editor" },
    FunctionSpec { name: "ED_init_custom_node_type", signature: "void ED_init_custom_node_type(bke::bNodeType *ntype)", category: "editor" },
    FunctionSpec { name: "ED_init_custom_node_socket_type", signature: "void ED_init_custom_node_socket_type(bke::bNodeSocketType *stype)", category: "editor" },
    FunctionSpec { name: "ED_init_standard_node_socket_type", signature: "void ED_init_standard_node_socket_type(bke::bNodeSocketType *stype)", category: "editor" },
    FunctionSpec { name: "ED_init_node_socket_type_virtual", signature: "void ED_init_node_socket_type_virtual(bke::bNodeSocketType *stype)", category: "editor" },
    FunctionSpec { name: "ED_node_sample_set", signature: "void ED_node_sample_set(const float col[4])", category: "editor" },
    FunctionSpec { name: "ED_node_type_draw_color", signature: "void ED_node_type_draw_color(const char *idname, float *r_color)", category: "draw" },
    FunctionSpec { name: "ED_node_set_tree_type", signature: "void ED_node_set_tree_type(SpaceNode *snode, bke::bNodeTreeType *typeinfo)", category: "editor" },
    FunctionSpec { name: "ED_node_is_compositor", signature: "bool ED_node_is_compositor(const SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_is_shader", signature: "bool ED_node_is_shader(SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_is_texture", signature: "bool ED_node_is_texture(SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_is_geometry", signature: "bool ED_node_is_geometry(const SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_supports_preview", signature: "bool ED_node_supports_preview(SpaceNode *snode)", category: "editor" },
    FunctionSpec { name: "ED_node_texture_default", signature: "void ED_node_texture_default(const bContext *C, Tex *tex)", category: "editor" },
    FunctionSpec { name: "ED_node_post_apply_transform", signature: "void ED_node_post_apply_transform(bContext *C, bNodeTree *ntree)", category: "editor" },
    FunctionSpec { name: "ED_node_set_active", signature: "void ED_node_set_active(Main *bmain, SpaceNode *snode, bNodeTree *ntree, bNode *node, bool *r_active_texture_changed)", category: "editor" },
    FunctionSpec { name: "ED_node_compositor_job", signature: "void ED_node_compositor_job(Main *bmain, Scene *scene, ViewLayer *view_layer, bool triggered_by_user)", category: "editor" },
    FunctionSpec { name: "ED_operatormacros_node", signature: "void ED_operatormacros_node()", category: "operator-registration" },
    FunctionSpec { name: "ED_space_node_get_position", signature: "bool ED_space_node_get_position(Main *bmain, SpaceNode *snode, ARegion *region, const int mval[2], float fpos[2])", category: "editor" },
    FunctionSpec { name: "ED_space_node_color_sample", signature: "bool ED_space_node_color_sample(Main *bmain, SpaceNode *snode, ARegion *region, const int mval[2], float r_col[3])", category: "editor" },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeTreeKind { Shader, Compositor, Texture, Geometry }
impl NodeTreeKind {
    pub fn idname(self) -> &'static str {
        match self { NodeTreeKind::Shader => "ShaderNodeTree",
            NodeTreeKind::Compositor => "CompositorNodeTree",
            NodeTreeKind::Texture => "TextureNodeTree",
            NodeTreeKind::Geometry => "GeometryNodeTree" }
    }
    pub fn from_idname(idname: &str) -> Option<Self> {
        [NodeTreeKind::Shader, NodeTreeKind::Compositor, NodeTreeKind::Texture,
         NodeTreeKind::Geometry].into_iter().find(|k| k.idname() == idname)
    }
}
#[derive(Clone, Debug, Default)]
pub struct NodeTreePath { pub stack: Vec<String>, pub cursor: [f32; 2] }
impl NodeTreePath {
    pub fn depth(&self) -> i32 { self.stack.len() as i32 }
    pub fn path_length(&self) -> usize { self.stack.len() }
    pub fn start(&mut self, tree: &str) { self.stack = vec![tree.to_string()]; }
    pub fn push(&mut self, tree: &str) { self.stack.push(tree.to_string()); }
    pub fn pop(&mut self) -> Option<String> {
        if self.stack.len() > 1 { self.stack.pop() } else { None }
    }
    pub fn current(&self) -> Option<&str> { self.stack.last().map(|s| s.as_str()) }
    pub fn cursor_location_set(&mut self, pos: [f32; 2]) { self.cursor = pos; }
    pub fn cursor_location_get(&self) -> [f32; 2] { self.cursor }
}
pub fn snap_to_node_grid(pos: [f32; 2], ui_scale: f32) -> [f32; 2] {
    let step = NODE_GRID_UNIT * ui_scale.max(0.01);
    [(pos[0] / step).round() * step, (pos[1] / step).round() * step]
}
/// Edge-pan speed ramp: 0 inside the pad, capped at the max speed.
pub fn edge_pan_speed(distance_into_edge: f32, ui_scale: f32) -> f32 {
    if distance_into_edge <= NODE_EDGE_PAN_INSIDE_PAD as f32 { return 0.0; }
    let ramp = (distance_into_edge / (40.0 * ui_scale.max(0.01))).clamp(0.0, 1.0);
    NODE_EDGE_PAN_MAX_SPEED as f32 * ramp * ramp
}
#[derive(Clone, Debug)]
pub struct NodeTypeDef { pub idname: String, pub name: String, pub tree: NodeTreeKind,
    pub inputs: Vec<String>, pub outputs: Vec<String>, pub draw_color: [f32; 3] }
impl NodeTypeDef {
    pub fn is_compositor(&self) -> bool { self.tree == NodeTreeKind::Compositor }
    pub fn is_shader(&self) -> bool { self.tree == NodeTreeKind::Shader }
    pub fn is_geometry(&self) -> bool { self.tree == NodeTreeKind::Geometry }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_node_cursor_location_get").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}

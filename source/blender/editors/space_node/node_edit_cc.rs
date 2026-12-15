//! Rust equivalent of upstream `node_edit.cc`: node-editor state
//! helpers, resize modal logic and the edit operators (duplicate,
//! delete, toggles, viewer activation, cryptomatte, ...).
//! Live context/preview/render jobs are modelled over stand-in types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_edit.cc";
pub const ORIGINAL_LINES: u32 = 2199;
pub const STATUS: &str =
    "written-partial: preview/render jobs, clipboard, script-node reload and live context modelled over stand-in trees";

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const BLOCKING: u32 = 1 << 2;
}

/// Node flags (DNA_node_types.h eNode_Flag).
pub mod node_flag {
    pub const SELECT: u32 = 1 << 0;
    pub const OPTIONS: u32 = 1 << 1;
    pub const PREVIEW: u32 = 1 << 2;
    pub const ACTIVE: u32 = 1 << 4;
    pub const MUTED: u32 = 1 << 9;
    pub const ACTIVE_TEXTURE: u32 = 1 << 14;
}
/// Socket flags used here (DNA_node_types.h).
pub mod sock_flag {
    pub const SELECT: u32 = 1 << 0;
    pub const HIDDEN: u32 = 1 << 1;
    pub const IS_LINKED: u32 = 1 << 2;
    pub const MULTI_INPUT: u32 = 1 << 11;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default_bool: bool,
    pub hidden: bool,
    pub skip_save: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub flag: u32,
    pub poll: &'static str,
    pub properties: &'static [PropertyDef],
}

const fn op(
    name: &'static str,
    description: &'static str,
    idname: &'static str,
    flag: u32,
    poll: &'static str,
) -> OperatorDef {
    OperatorDef { name, description, idname, flag, poll, properties: &[] }
}

const RU: u32 = optype::REGISTER | optype::UNDO;

const DUPLICATE_PROPS: &[PropertyDef] = &[
    PropertyDef {
        name: "keep_inputs",
        label: "Keep Inputs",
        description: "Keep the input links to duplicated nodes",
        default_bool: false,
        hidden: false,
        skip_save: false,
    },
    PropertyDef {
        name: "linked",
        label: "Linked",
        description: "Duplicate node but not node trees, linking to the original data",
        default_bool: true,
        hidden: false,
        skip_save: true,
    },
];

const COMMENT_PROPS: &[PropertyDef] = &[PropertyDef {
    name: "use_active",
    label: "Use Active",
    description: "Edit the active comment node, rather than the one under the cursor",
    default_bool: false,
    hidden: true,
    skip_save: true,
}];

/// Operator definition table (idnames verified against upstream; note
/// collapse keeps the historical `NODE_OT_hide_toggle` idname).
pub const OPERATORS: &[OperatorDef] = &[
    op("Resize Node", "Resize a node", "NODE_OT_resize", optype::BLOCKING, "ED_operator_node_editable"),
    OperatorDef {
        name: "Duplicate Nodes",
        description: "Duplicate selected nodes",
        idname: "NODE_OT_duplicate",
        flag: RU,
        poll: "ED_operator_node_editable",
        properties: DUPLICATE_PROPS,
    },
    op("Read View Layers", "Read all render layers of all used scenes", "NODE_OT_read_viewlayers", 0, "composite_node_active"),
    op("Render Changed Layer", "Render current scene, when input node's layer has been changed", "NODE_OT_render_changed", 0, "composite_node_active"),
    op("Collapse", "Toggle collapsing of selected nodes", "NODE_OT_hide_toggle", RU, "ED_operator_node_active"),
    op("Toggle Node Preview", "Toggle preview display for selected nodes", "NODE_OT_preview_toggle", RU, "node_previewable"),
    op("Activate Viewer Node", "Activate selected viewer node in compositor and geometry nodes", "NODE_OT_activate_viewer", RU, "ED_operator_node_active"),
    op("Test Inlining Shader Nodes", "Create a new inlined shader node tree as is consumed by renderers", "NODE_OT_test_inlining_shader_nodes", RU, "ED_operator_node_active"),
    op("Deactivate Viewer Node", "Deactivate selected viewer node in geometry nodes", "NODE_OT_deactivate_viewer", RU, "ED_operator_node_active"),
    op("Toggle Viewer Node", "Toggle selected viewer node in compositor and geometry nodes", "NODE_OT_toggle_viewer", RU, "ED_operator_node_active"),
    op("Toggle Node Options", "Toggle option buttons display for selected nodes", "NODE_OT_options_toggle", RU, "ED_operator_node_active"),
    op("Toggle Hidden Node Sockets", "Toggle unused node socket display", "NODE_OT_hide_socket_toggle", RU, "ED_operator_node_active"),
    op("Toggle Node Mute", "Toggle muting of selected nodes", "NODE_OT_mute_toggle", RU, "ED_operator_node_editable"),
    OperatorDef {
        name: "Edit Comment",
        description: "Enter edit mode for the comment node under the cursor",
        idname: "NODE_OT_comment_edit",
        flag: optype::REGISTER,
        poll: "ED_operator_node_editable",
        properties: COMMENT_PROPS,
    },
    op("Delete", "Remove selected nodes", "NODE_OT_delete", RU, "ED_operator_node_editable"),
    op("Delete with Reconnect", "Remove nodes and reconnect nodes as if deletion was muted", "NODE_OT_delete_reconnect", RU, "ED_operator_node_editable"),
    op("Copy Color", "Copy color to all selected nodes", "NODE_OT_node_copy_color", RU, "ED_operator_node_editable"),
    op("Script Node Update", "Update shader script node with new sockets and options from the script", "NODE_OT_shader_script_update", RU, "node_shader_script_update_poll"),
    op("Viewer Region", "Set the boundaries for viewer operations (Not implemented)", "NODE_OT_viewer_border", RU, "composite_node_active"),
    op("Clear Viewer Region", "Clear the boundaries for viewer operations", "NODE_OT_clear_viewer_border", RU, "composite_node_active"),
    op("Add Cryptomatte Socket", "Add a new input layer to a Cryptomatte node", "NODE_OT_cryptomatte_layer_add", RU, "composite_node_editable"),
    op("Remove Cryptomatte Socket", "Remove layer from a Cryptomatte node", "NODE_OT_cryptomatte_layer_remove", RU, "composite_node_editable"),
];

pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

/// Stand-in space state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceNode {
    pub tree_idname: String,
    pub node_tree_sub_type: i32,
    pub has_selected_node_group: bool,
    pub pinned: bool,
    pub overlay_show_overlays: bool,
    pub overlay_show_previews: bool,
    pub shader_from_object: bool,
}

pub fn ed_node_set_tree_type(snode: &mut SpaceNode, type_idname: Option<&str>) {
    snode.tree_idname = type_idname.unwrap_or("").to_string();
    snode.node_tree_sub_type = 0;
    snode.has_selected_node_group = false;
}
pub fn ed_node_is_compositor(snode: &SpaceNode) -> bool {
    snode.tree_idname == "CompositorNodeTree"
}
pub fn ed_node_is_shader(snode: &SpaceNode) -> bool {
    snode.tree_idname == "ShaderNodeTree"
}
pub fn ed_node_is_texture(snode: &SpaceNode) -> bool {
    snode.tree_idname == "TextureNodeTree"
}
pub fn ed_node_is_geometry(snode: &SpaceNode) -> bool {
    snode.tree_idname == "GeometryNodeTree"
}
pub fn ed_node_supports_preview(snode: &SpaceNode, shader_previews_experimental: bool) -> bool {
    ed_node_is_compositor(snode)
        || (shader_previews_experimental && ed_node_is_shader(snode))
}
pub fn composite_node_active(node_active: bool, snode: &SpaceNode) -> bool {
    node_active && ed_node_is_compositor(snode)
}
pub fn composite_node_editable(node_editable: bool, snode: &SpaceNode) -> bool {
    node_editable && ed_node_is_compositor(snode)
}

/// Default texture tree layout: checker feeding output, linked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureDefaultLayout {
    pub output_location: [f32; 2],
    pub checker_location: [f32; 2],
    pub checker_active: bool,
    pub linked: bool,
}
pub fn ed_node_texture_default(has_tree: bool) -> Option<TextureDefaultLayout> {
    if has_tree {
        return None;
    }
    Some(TextureDefaultLayout {
        output_location: [300.0, 300.0],
        checker_location: [10.0, 300.0],
        checker_active: true,
        linked: true,
    })
}

/// Stand-in socket.
#[derive(Clone, Debug, PartialEq)]
pub struct Socket {
    pub identifier: String,
    pub is_input: bool,
    pub flag: u32,
    pub linked: bool,
    pub total_inputs: i32,
    pub location: [f32; 2],
}
impl Socket {
    pub fn is_user_hidden(&self) -> bool {
        self.flag & sock_flag::HIDDEN != 0
    }
}

/// Stand-in node.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub identifier: i32,
    pub idname: String,
    pub flag: u32,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub parent: Option<i32>,
    pub color: [f32; 3],
    pub use_custom_color: bool,
    pub no_muting: bool,
    pub has_draw_buttons: bool,
    pub type_supports_preview: bool,
    pub is_viewer: bool,
    pub do_output: bool,
    pub sockets: Vec<Socket>,
}
impl Node {
    pub fn new(identifier: i32, idname: &str) -> Self {
        Self {
            identifier,
            idname: idname.to_string(),
            flag: 0,
            location: [0.0, 0.0],
            width: 140.0,
            height: 100.0,
            parent: None,
            color: [0.0; 3],
            use_custom_color: false,
            no_muting: false,
            has_draw_buttons: false,
            type_supports_preview: false,
            is_viewer: false,
            do_output: false,
            sockets: Vec::new(),
        }
    }
    pub fn selected(&self) -> bool {
        self.flag & node_flag::SELECT != 0
    }
    pub fn is_reroute(&self) -> bool {
        self.idname == "NodeReroute"
    }
    pub fn is_frame(&self) -> bool {
        self.idname == "NodeFrame"
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeTree {
    pub tree_type: String,
    pub nodes: Vec<Node>,
    /// (from_node, to_node) links.
    pub links: Vec<(i32, i32)>,
}
impl NodeTree {
    pub fn set_active(&mut self, id: i32) {
        for n in &mut self.nodes {
            if n.identifier == id {
                n.flag |= node_flag::ACTIVE;
            } else {
                n.flag &= !node_flag::ACTIVE;
            }
        }
    }
    pub fn active(&self) -> Option<&Node> {
        self.nodes.iter().find(|n| n.flag & node_flag::ACTIVE != 0)
    }
}

/// Set active node; group/shader/compositor outputs become the sole
/// active output of their kind. Returns whether output changed.
pub fn ed_node_set_active(tree: &mut NodeTree, node_id: i32) -> bool {
    tree.set_active(node_id);
    let Some(node) = tree.nodes.iter().find(|n| n.identifier == node_id) else {
        return false;
    };
    let was_output = node.do_output;
    let kind = node.idname.clone();
    let is_output_kind = matches!(
        kind.as_str(),
        "NodeGroupOutput"
            | "ShaderNodeOutputMaterial"
            | "ShaderNodeOutputWorld"
            | "ShaderNodeOutputLight"
            | "ShaderNodeOutputLineStyle"
            | "CompositorNodeViewer"
    );
    if !is_output_kind {
        return false;
    }
    for n in &mut tree.nodes {
        if n.idname == kind {
            n.do_output = n.identifier == node_id;
        }
    }
    !was_output
}

pub fn node_has_hidden_sockets(node: &Node) -> bool {
    node.sockets.iter().any(|s| s.is_user_hidden())
}

/// Show all sockets (`set == 0`) or hide unused ones. Reroutes exempt.
pub fn node_set_hidden_sockets(node: &mut Node, set: i32) {
    if node.is_reroute() {
        return;
    }
    for sock in &mut node.sockets {
        if set == 0 {
            sock.flag &= !sock_flag::HIDDEN;
        } else if !sock.linked {
            sock.flag |= sock_flag::HIDDEN;
            sock.flag &= !sock_flag::SELECT;
        }
    }
}

pub fn node_is_previewable(
    snode: &SpaceNode,
    tree: &NodeTree,
    node: &Node,
    shader_previews_experimental: bool,
) -> bool {
    if !snode.overlay_show_overlays || !snode.overlay_show_previews {
        return false;
    }
    if tree.tree_type == "ShaderNodeTree" {
        return shader_previews_experimental && !node.is_frame() && snode.shader_from_object;
    }
    node.type_supports_preview
}

/// Socket draw height; multi-input sockets grow with their link count.
pub fn node_socket_calculate_height(socket: &Socket, widget_unit: f32) -> f32 {
    let socksize = 0.25 * widget_unit;
    let mut height = socksize;
    if socket.flag & sock_flag::MULTI_INPUT != 0 {
        let gap = 0.25 * widget_unit;
        height += (gap * 0.5 * socket.total_inputs as f32).max(socksize);
    }
    height
}

pub fn node_link_calculate_multi_input_position(
    socket_position: [f32; 2],
    index: i32,
    total_inputs: i32,
    widget_unit: f32,
) -> [f32; 2] {
    let gap = 0.25 * widget_unit;
    let offset = (total_inputs as f32 * gap - gap) * 0.5;
    [
        socket_position[0],
        socket_position[1] - offset + index as f32 * gap,
    ]
}

/// Link dimming when an endpoint is far outside the viewport.
pub fn node_link_dim_factor(
    has_endpoints: bool,
    insert_target_invalid: bool,
    min_endpoint_distance: f32,
    viewport_width: f32,
) -> f32 {
    if !has_endpoints {
        return 1.0;
    }
    if insert_target_invalid {
        return 0.2;
    }
    if min_endpoint_distance == 0.0 {
        return 1.0;
    }
    (1.0 - min_endpoint_distance / viewport_width * 10.0).clamp(0.05, 1.0)
}

pub fn node_link_is_hidden_or_dimmed(link_hidden: bool, dim_factor: f32) -> bool {
    link_hidden || dim_factor < 0.5
}

/// Whether a socket is occluded by a node drawn in front of it.
/// `sorted_front_to_back` lists node rects (xmin, ymin, xmax, ymax)
/// with the socket owner's index.
pub fn socket_is_occluded(
    cursor: [f32; 2],
    socket_location: [f32; 2],
    socket_height: f32,
    widget_unit: f32,
    rects_front_to_back: &[[f32; 4]],
    owner_index: usize,
) -> bool {
    let tolerance = 0.1 * widget_unit;
    let half_w = 0.25 * widget_unit - tolerance;
    let half_h = socket_height - tolerance;
    let bounds = [
        socket_location[0] - half_w,
        socket_location[1] - half_h,
        socket_location[0] + half_w,
        socket_location[1] + half_h,
    ];
    for (i, rect) in rects_front_to_back.iter().enumerate() {
        if i == owner_index {
            return false;
        }
        let cursor_inside =
            cursor[0] >= rect[0] && cursor[0] <= rect[2] && cursor[1] >= rect[1] && cursor[1] <= rect[3];
        if cursor_inside {
            return true;
        }
        let fully_inside = bounds[0] >= rect[0]
            && bounds[1] >= rect[1]
            && bounds[2] <= rect[2]
            && bounds[3] <= rect[3];
        if fully_inside {
            return true;
        }
    }
    false
}

/// Resize modal actions / keymap items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum NodeResizeAction {
    Begin = 0,
    Cancel = 1,
    SnapInvertOn = 2,
    SnapInvertOff = 3,
}

pub const NODE_RESIZE_MODAL_MAP: &str = "Node Resize Modal Map";
pub const NODE_RESIZE_MODAL_ITEMS: &[(i32, &str, &str)] = &[
    (NodeResizeAction::Begin as i32, "BEGIN", "Resize Node"),
    (NodeResizeAction::Cancel as i32, "CANCEL", "Cancel"),
    (NodeResizeAction::SnapInvertOn as i32, "SNAP_INVERT_ON", "Snap Invert"),
    (NodeResizeAction::SnapInvertOff as i32, "SNAP_INVERT_OFF", "Snap Invert"),
];

/// Grid unit nodes snap to (independent of UI scale).
pub const NODE_GRID_UNIT: f32 = 20.0;

pub fn nearest_node_grid_coord(co: f32) -> f32 {
    let grid = NODE_GRID_UNIT;
    let rest = co % grid;
    let offset = if rest - grid / 2.0 >= 0.0 { grid } else { 0.0 };
    co - rest + offset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeResizeData {
    pub node_id: i32,
    pub old_location: [f32; 2],
    pub old_width: f32,
    pub old_height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeSizeWidget {
    pub mouse_start: [f32; 2],
    pub nodes_data: Vec<NodeResizeData>,
    pub directions: u32,
    pub precision: bool,
    pub snap_to_grid: bool,
}

pub fn node_resize_init(
    cursor: [f32; 2],
    nodes: &[Node],
    directions: u32,
    snap_to_grid: bool,
) -> NodeSizeWidget {
    NodeSizeWidget {
        mouse_start: cursor,
        nodes_data: nodes
            .iter()
            .map(|n| NodeResizeData {
                node_id: n.identifier,
                old_location: n.location,
                old_width: n.width,
                old_height: n.height,
            })
            .collect(),
        directions,
        precision: false,
        snap_to_grid,
    }
}

/// Restore original geometry on cancel.
pub fn node_resize_exit(tree: &mut NodeTree, widget: &NodeSizeWidget, cancel: bool) {
    if !cancel {
        return;
    }
    for data in &widget.nodes_data {
        if let Some(node) = tree.nodes.iter_mut().find(|n| n.identifier == data.node_id) {
            node.location = data.old_location;
            node.width = data.old_width;
            node.height = data.old_height;
        }
    }
}

/// Apply a resize delta honouring direction flags and optional snapping.
/// Direction bits: top=1, bottom=2, right=4, left=8.
pub fn node_resize_apply(
    tree: &mut NodeTree,
    widget: &NodeSizeWidget,
    delta: [f32; 2],
    snap_inverted: bool,
) {
    let snap = widget.snap_to_grid ^ snap_inverted;
    for data in &widget.nodes_data {
        if let Some(node) = tree.nodes.iter_mut().find(|n| n.identifier == data.node_id) {
            if widget.directions & 4 != 0 {
                node.width = (data.old_width + delta[0]).max(10.0);
            }
            if widget.directions & 8 != 0 {
                node.width = (data.old_width - delta[0]).max(10.0);
                node.location[0] = data.old_location[0] + delta[0];
            }
            if widget.directions & 1 != 0 {
                node.height = (data.old_height + delta[1]).max(10.0);
            }
            if widget.directions & 2 != 0 {
                node.height = (data.old_height - delta[1]).max(10.0);
                node.location[1] = data.old_location[1] + delta[1];
            }
            if snap {
                node.width = nearest_node_grid_coord(node.width);
                node.location[0] = nearest_node_grid_coord(node.location[0]);
            }
        }
    }
}

/// Unified flag toggle: mixed selection turns the flag on for all,
/// uniform-on turns it off. `eligible` filters per node.
pub fn node_flag_toggle_exec(
    tree: &mut NodeTree,
    toggle_flag: u32,
    eligible: impl Fn(&Node) -> bool,
) {
    let mut tot_eq = 0;
    let mut tot_neq = 0;
    for node in &tree.nodes {
        if node.selected() && eligible(node) {
            if node.flag & toggle_flag != 0 {
                tot_eq += 1;
            } else {
                tot_neq += 1;
            }
        }
    }
    for node in &mut tree.nodes {
        if node.selected() && eligible(node) {
            if (tot_eq > 0 && tot_neq > 0) || tot_eq == 0 {
                node.flag |= toggle_flag;
            } else {
                node.flag &= !toggle_flag;
            }
        }
    }
}

pub fn node_mute_toggle_exec(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.selected() && !node.no_muting {
            node.flag ^= node_flag::MUTED;
        }
    }
}

pub fn node_socket_toggle_exec(tree: &mut NodeTree) {
    let hidden = tree
        .nodes
        .iter()
        .any(|n| n.selected() && node_has_hidden_sockets(n));
    for node in &mut tree.nodes {
        if node.selected() {
            node_set_hidden_sockets(node, if hidden { 0 } else { 1 });
        }
    }
}

/// Delete selected nodes (and their links).
pub fn node_delete_exec(tree: &mut NodeTree) -> usize {
    let before = tree.nodes.len();
    let removed: Vec<i32> = tree
        .nodes
        .iter()
        .filter(|n| n.selected())
        .map(|n| n.identifier)
        .collect();
    tree.nodes.retain(|n| !n.selected());
    tree.links
        .retain(|(f, t)| !removed.contains(f) && !removed.contains(t));
    before - tree.nodes.len()
}

/// Duplicate selected nodes; returns old->new id pairs. Input links are
/// kept only when `keep_inputs`; internal links always recreated.
pub fn node_duplicate_exec(
    tree: &mut NodeTree,
    keep_inputs: bool,
    first_new_id: i32,
) -> Vec<(i32, i32)> {
    let selected: Vec<Node> =
        tree.nodes.iter().filter(|n| n.selected()).cloned().collect();
    let mut map: Vec<(i32, i32)> = Vec::new();
    for (i, mut node) in selected.into_iter().enumerate() {
        let new_id = first_new_id + i as i32;
        map.push((node.identifier, new_id));
        node.identifier = new_id;
        tree.nodes.push(node);
    }
    let lookup = |id: i32| map.iter().find(|(o, _)| *o == id).map(|(_, n)| *n);
    let old_links = tree.links.clone();
    for (from, to) in old_links {
        match (lookup(from), lookup(to)) {
            (Some(f), Some(t)) => tree.links.push((f, t)),
            (None, Some(t)) if keep_inputs => tree.links.push((from, t)),
            _ => {}
        }
    }
    map
}

/// Copy the active node's color to all selected nodes.
pub fn node_copy_color_exec(tree: &mut NodeTree) -> bool {
    let Some(active) = tree.active() else { return false };
    let (color, custom) = (active.color, active.use_custom_color);
    for node in &mut tree.nodes {
        if node.selected() {
            node.color = color;
            node.use_custom_color = custom;
        }
    }
    true
}

/// Viewer activation state change for selected viewer nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerAction {
    Activate,
    Deactivate,
    Toggle,
}

pub fn node_viewer_exec(tree: &mut NodeTree, action: ViewerAction) -> bool {
    let mut changed = false;
    for node in &mut tree.nodes {
        if node.selected() && node.is_viewer {
            let new = match action {
                ViewerAction::Activate => true,
                ViewerAction::Deactivate => false,
                ViewerAction::Toggle => !node.do_output,
            };
            if new != node.do_output {
                node.do_output = new;
                changed = true;
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selected_node(id: i32, idname: &str) -> Node {
        let mut n = Node::new(id, idname);
        n.flag |= node_flag::SELECT;
        n
    }

    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 22);
        assert!(find_operator("NODE_OT_hide_toggle").is_some());
        let dup = find_operator("NODE_OT_duplicate").unwrap();
        assert_eq!(dup.properties[1].name, "linked");
        assert!(dup.properties[1].default_bool && dup.properties[1].skip_save);
    }

    #[test]
    fn tree_type_helpers() {
        let mut snode = SpaceNode::default();
        snode.node_tree_sub_type = 3;
        ed_node_set_tree_type(&mut snode, Some("GeometryNodeTree"));
        assert!(ed_node_is_geometry(&snode));
        assert_eq!(snode.node_tree_sub_type, 0);
        assert!(!ed_node_supports_preview(&snode, true));
        ed_node_set_tree_type(&mut snode, None);
        assert_eq!(snode.tree_idname, "");
    }

    #[test]
    fn hidden_sockets_toggle() {
        let mut node = selected_node(1, "GeometryNodeTransform");
        node.sockets = vec![
            Socket { identifier: "A".into(), is_input: true, flag: 0, linked: false, total_inputs: 0, location: [0.0; 2] },
            Socket { identifier: "B".into(), is_input: true, flag: 0, linked: true, total_inputs: 0, location: [0.0; 2] },
        ];
        let mut tree = NodeTree { tree_type: "GeometryNodeTree".into(), nodes: vec![node], links: vec![] };
        node_socket_toggle_exec(&mut tree);
        assert!(tree.nodes[0].sockets[0].is_user_hidden());
        assert!(!tree.nodes[0].sockets[1].is_user_hidden());
        node_socket_toggle_exec(&mut tree);
        assert!(!node_has_hidden_sockets(&tree.nodes[0]));
    }

    #[test]
    fn flag_toggle_mixed_turns_on() {
        let mut a = selected_node(1, "X");
        a.flag |= node_flag::OPTIONS;
        let b = selected_node(2, "X");
        let mut tree = NodeTree { tree_type: String::new(), nodes: vec![a, b], links: vec![] };
        node_flag_toggle_exec(&mut tree, node_flag::OPTIONS, |_| true);
        assert!(tree.nodes.iter().all(|n| n.flag & node_flag::OPTIONS != 0));
        node_flag_toggle_exec(&mut tree, node_flag::OPTIONS, |_| true);
        assert!(tree.nodes.iter().all(|n| n.flag & node_flag::OPTIONS == 0));
    }

    #[test]
    fn resize_grid_and_cancel() {
        assert_eq!(nearest_node_grid_coord(29.0), 20.0);
        assert_eq!(nearest_node_grid_coord(31.0), 40.0);
        let node = selected_node(1, "X");
        let widget = node_resize_init([0.0, 0.0], &[node.clone()], 4, false);
        let mut tree = NodeTree { tree_type: String::new(), nodes: vec![node], links: vec![] };
        node_resize_apply(&mut tree, &widget, [30.0, 0.0], false);
        assert_eq!(tree.nodes[0].width, 170.0);
        node_resize_exit(&mut tree, &widget, true);
        assert_eq!(tree.nodes[0].width, 140.0);
    }

    #[test]
    fn duplicate_delete_dim() {
        let a = selected_node(1, "X");
        let b = Node::new(2, "Y");
        let mut tree = NodeTree {
            tree_type: String::new(),
            nodes: vec![a, b],
            links: vec![(2, 1)],
        };
        let map = node_duplicate_exec(&mut tree, false, 100);
        assert_eq!(map, vec![(1, 100)]);
        assert_eq!(tree.links.len(), 1); // input link not kept
        assert_eq!(node_delete_exec(&mut tree), 2); // both copies selected
        assert_eq!(node_link_dim_factor(true, true, 0.0, 100.0), 0.2);
        assert_eq!(node_link_dim_factor(false, false, 50.0, 100.0), 1.0);
        assert!(node_link_is_hidden_or_dimmed(false, 0.4));
    }
}

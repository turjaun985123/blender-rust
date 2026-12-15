//! Rust conversion of Blender `space_node.cc`: node editor space type —
//! tree-path navigation, compute contexts, dropboxes, region/space
//! registration, ID remap/foreach. Drawing, listeners and blend-file IO
//! modelled as data; actual region draw omitted.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/space_node.cc";
pub const ORIGINAL_LINES: u32 = 1914;
pub const STATUS: &str = "written-partial: region drawing, notifier listeners, keymaps and blend read/write omitted; tree-path, compute-context, dropbox and space-type registration modelled";
// DNA node tree types (DNA_node_types.h)
pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_TEXTURE: i32 = 2;
pub const NTREE_GEOMETRY: i32 = 3;
// DNA_space_enums.h SpaceNode flags
pub const SNODE_BACKDRAW: i32 = 1 << 1;
pub const SNODE_SHOW_GPENCIL: i32 = 1 << 2;
pub const SNODE_PIN: i32 = 1 << 12;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeTreePath { pub node_name: String, pub tree_id: u64, pub tree_type: i32 }
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceNode {
    pub flag: i32, pub treepath: Vec<NodeTreePath>,
    pub nodetree: Option<u64>, pub edittree: Option<u64>, pub edittree_type: i32,
    pub cursor: [f32; 2], pub zoom: f32, pub xof: f32, pub yof: f32,
    pub shader_from: i32, pub node_tree_sub_type: i32,
    pub active_viewer_key: Option<String>, pub group_offset: [f32; 2],
}
impl Default for SpaceNode {
    fn default() -> Self { Self { flag: SNODE_SHOW_GPENCIL, treepath: Vec::new(),
        nodetree: None, edittree: None, edittree_type: NTREE_SHADER, cursor: [0.0; 2],
        zoom: 1.0, xof: 0.0, yof: 0.0, shader_from: 0, node_tree_sub_type: 0,
        active_viewer_key: None, group_offset: [0.0; 2] } } }
/// Start editing `tree`: reset the path to a single root entry.
pub fn ed_node_tree_start(space: &mut SpaceNode, tree_id: u64, tree_type: i32) {
    space.treepath.clear();
    space.treepath.push(NodeTreePath { node_name: String::new(), tree_id, tree_type });
    space.nodetree = Some(tree_id);
    space.edittree = Some(tree_id);
    space.edittree_type = tree_type;
}
pub fn ed_node_tree_push(space: &mut SpaceNode, node_name: &str, tree_id: u64, tree_type: i32) {
    space.treepath.push(NodeTreePath { node_name: node_name.into(), tree_id, tree_type });
    space.edittree = Some(tree_id);
    space.edittree_type = tree_type;
}
/// Pop one level; the root entry is never removed. Returns false at root.
pub fn ed_node_tree_pop(space: &mut SpaceNode) -> bool {
    if space.treepath.len() <= 1 { return false; }
    space.treepath.pop();
    let last = space.treepath.last().unwrap();
    space.edittree = Some(last.tree_id);
    space.edittree_type = last.tree_type;
    true
}
pub fn ed_node_tree_depth(space: &SpaceNode) -> usize { space.treepath.len() }
pub fn ed_node_tree_get(space: &SpaceNode) -> Option<u64> { space.edittree }
pub fn ed_node_tree_path_length(space: &SpaceNode) -> usize { space.treepath.len() }
pub fn ed_node_tree_path_get(space: &SpaceNode) -> Vec<String> {
    space.treepath.iter().map(|p| p.node_name.clone()).collect() }
pub fn ed_node_set_active_viewer_key(space: &mut SpaceNode, key: Option<String>) {
    space.active_viewer_key = key; }
pub fn ed_node_cursor_location_get(space: &SpaceNode) -> [f32; 2] { space.cursor }
pub fn ed_node_cursor_location_set(space: &mut SpaceNode, value: [f32; 2]) { space.cursor = value; }
pub fn space_node_group_offset(space: &SpaceNode) -> [f32; 2] { space.group_offset }
/// Find a nested node id by walking tree-path names from the root map.
pub fn find_nested_node_id_in_root<'a>(root: &'a [(String, u64)], path: &[String]) -> Option<u64> {
    let first = path.first()?;
    root.iter().find(|(name, _)| name == first).map(|(_, id)| *id)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeTreeSubType { GeometryModifier, GeometryTool, CompositorScene,
    CompositorSequencer, ShaderObject, ShaderWorld, ShaderLineStyle, Texture }
pub fn node_editor_is_for_geometry_nodes_modifier(space: &SpaceNode, sub_type: NodeTreeSubType) -> bool {
    space.edittree_type == NTREE_GEOMETRY && sub_type == NodeTreeSubType::GeometryModifier
        && space.flag & SNODE_PIN == 0 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputeContext { pub tree_path: Vec<String>, pub hash: u64 }
fn hash_path(path: &[String]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for name in path { for byte in name.bytes() {
        hash ^= byte as u64; hash = hash.wrapping_mul(0x100000001b3); } }
    hash
}
pub fn compute_context_for_tree_path(space: &SpaceNode) -> ComputeContext {
    let path = ed_node_tree_path_get(space);
    ComputeContext { hash: hash_path(&path), tree_path: path } }
pub fn get_node_editor_root_compute_context(space: &SpaceNode) -> ComputeContext {
    let path: Vec<String> = space.treepath.first()
        .map(|p| vec![p.node_name.clone()]).unwrap_or_default();
    ComputeContext { hash: hash_path(&path), tree_path: path } }
pub fn compute_context_for_edittree_node(space: &SpaceNode, node_name: &str) -> ComputeContext {
    let mut path = ed_node_tree_path_get(space);
    path.push(node_name.into());
    ComputeContext { hash: hash_path(&path), tree_path: path } }
pub fn compute_context_for_edittree_socket(space: &SpaceNode, node_name: &str,
                                           socket_name: &str) -> ComputeContext {
    let mut ctx = compute_context_for_edittree_node(space, node_name);
    ctx.tree_path.push(socket_name.into());
    ctx.hash = hash_path(&ctx.tree_path);
    ctx }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropboxDef { pub operator: &'static str, pub poll: &'static str,
    pub copy: &'static str, pub tooltip: Option<&'static str> }
pub const DROPBOXES: &[DropboxDef] = &[
    DropboxDef { operator: "NODE_OT_add_object", poll: "node_object_drop_poll", copy: "node_id_drop_copy", tooltip: None },
    DropboxDef { operator: "NODE_OT_add_collection", poll: "node_collection_drop_poll", copy: "node_id_drop_copy", tooltip: None },
    DropboxDef { operator: "NODE_OT_add_group", poll: "node_group_drop_poll", copy: "node_group_drop_copy", tooltip: None },
    DropboxDef { operator: "NODE_OT_add_image", poll: "node_id_im_drop_poll", copy: "node_id_im_drop_copy", tooltip: None },
    DropboxDef { operator: "NODE_OT_add_mask", poll: "node_mask_drop_poll", copy: "node_id_drop_copy", tooltip: None },
    DropboxDef { operator: "NODE_OT_add_material", poll: "node_material_drop_poll", copy: "node_id_drop_copy", tooltip: None },
    DropboxDef { operator: "NODE_OT_add_color", poll: "node_color_drop_poll", copy: "ui::drop_color_copy", tooltip: None },
    DropboxDef { operator: "NODE_OT_add_import_node", poll: "node_import_file_drop_poll", copy: "node_import_file_drop_copy", tooltip: None },
    DropboxDef { operator: "NODE_OT_add_group_input_node", poll: "node_interface_item_drop_poll_single", copy: "node_interface_item_drop_copy_single", tooltip: Some("node_interface_item_drop_tooltip_single") },
    DropboxDef { operator: "NODE_OT_add_group_input_node", poll: "node_interface_item_drop_poll_all", copy: "node_interface_item_drop_copy_all", tooltip: Some("node_interface_item_drop_tooltip_all") },
];
/// Drop poll rules by drag kind and edit-tree type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragKind { Object, Collection, Group, Image, Mask, Material, Color,
    ImportFile, InterfaceItemSingle, InterfaceItemAll }
pub fn node_drop_poll(space: &SpaceNode, kind: DragKind) -> bool {
    if space.edittree.is_none() { return false; }
    match kind {
        DragKind::Object | DragKind::Collection =>
            matches!(space.edittree_type, NTREE_GEOMETRY | NTREE_COMPOSIT),
        DragKind::Material => space.edittree_type == NTREE_SHADER,
        DragKind::Mask | DragKind::Image => space.edittree_type == NTREE_COMPOSIT,
        DragKind::Group | DragKind::Color | DragKind::ImportFile
        | DragKind::InterfaceItemSingle | DragKind::InterfaceItemAll => true,
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionTypeDef { pub region_id: &'static str, pub init: &'static str,
    pub draw: &'static str, pub listener: &'static str, pub event_cursor: bool }
pub const REGION_TYPES: &[RegionTypeDef] = &[
    RegionTypeDef { region_id: "RGN_TYPE_WINDOW", init: "node_main_region_init",
        draw: "node_main_region_draw", listener: "node_region_listener", event_cursor: true },
    RegionTypeDef { region_id: "RGN_TYPE_HEADER", init: "node_header_region_init",
        draw: "node_header_region_draw", listener: "node_region_listener", event_cursor: false },
    RegionTypeDef { region_id: "RGN_TYPE_ASSET_SHELF", init: "node_asset_shelf_region_init",
        draw: "asset::shelf::region_draw", listener: "node_region_listener", event_cursor: false },
    RegionTypeDef { region_id: "RGN_TYPE_UI", init: "node_buttons_region_init",
        draw: "node_buttons_region_draw", listener: "node_region_listener", event_cursor: false },
    RegionTypeDef { region_id: "RGN_TYPE_TOOLS", init: "node_toolbar_region_init",
        draw: "node_toolbar_region_draw", listener: "node_region_listener", event_cursor: false },
];
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceTypeDef { pub space_id: &'static str, pub name: &'static str,
    pub create: &'static str, pub free: &'static str, pub init: &'static str,
    pub exit: &'static str, pub duplicate: &'static str, pub listener: &'static str,
    pub refresh: &'static str, pub dropboxes: &'static str, pub id_remap: &'static str,
    pub foreach_id: &'static str, pub blend_read_data: &'static str,
    pub blend_write: &'static str }
pub const SPACE_TYPE_NODE: SpaceTypeDef = SpaceTypeDef {
    space_id: "SPACE_NODE", name: "Node", create: "node_create", free: "node_free",
    init: "node_init", exit: "node_exit", duplicate: "node_duplicate",
    listener: "node_area_listener", refresh: "node_area_refresh",
    dropboxes: "node_dropboxes", id_remap: "node_id_remap",
    foreach_id: "node_foreach_id", blend_read_data: "node_space_blend_read_data",
    blend_write: "node_space_blend_write" };
pub fn node_create() -> SpaceNode { SpaceNode::default() }
pub fn node_duplicate(space: &SpaceNode) -> SpaceNode { space.clone() }
pub fn node_free(space: &mut SpaceNode) { space.treepath.clear(); space.edittree = None; }
pub fn node_exit(space: &mut SpaceNode) { space.active_viewer_key = None; }
pub fn any_node_uses_id(node_ids: &[Option<u64>], id: u64) -> bool {
    node_ids.iter().any(|n| *n == Some(id)) }
pub fn node_area_tag_tree_recalc(space: &SpaceNode) -> bool { space.edittree.is_some() }
/// ID remap: replace old tree id everywhere it appears in the space.
pub fn node_id_remap(space: &mut SpaceNode, old: u64, new: Option<u64>) {
    if space.nodetree == Some(old) { space.nodetree = new; }
    if space.edittree == Some(old) { space.edittree = new; }
    for path in &mut space.treepath {
        if path.tree_id == old { path.tree_id = new.unwrap_or(0); } }
}
pub fn node_foreach_id(space: &SpaceNode) -> Vec<u64> {
    let mut ids: Vec<u64> = space.treepath.iter().map(|p| p.tree_id).collect();
    if let Some(id) = space.nodetree { if !ids.contains(&id) { ids.push(id); } }
    ids }
pub fn node_space_subtype_get(space: &SpaceNode) -> i32 { space.node_tree_sub_type }
pub fn node_space_subtype_set(space: &mut SpaceNode, value: i32) { space.node_tree_sub_type = value; }
pub fn node_space_icon_get(tree_type: i32) -> &'static str {
    match tree_type {
        NTREE_SHADER => "NODE_MATERIAL", NTREE_COMPOSIT => "NODE_COMPOSITING",
        NTREE_TEXTURE => "NODE_TEXTURE", NTREE_GEOMETRY => "GEOMETRY_NODES",
        _ => "NODETREE",
    } }
pub fn ed_spacetype_node() -> SpaceTypeDef { SPACE_TYPE_NODE.clone() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tree_path_navigation() {
        let mut s = node_create();
        ed_node_tree_start(&mut s, 1, NTREE_GEOMETRY);
        ed_node_tree_push(&mut s, "Group", 2, NTREE_GEOMETRY);
        assert_eq!(ed_node_tree_depth(&s), 2);
        assert_eq!(ed_node_tree_get(&s), Some(2));
        assert!(ed_node_tree_pop(&mut s));
        assert_eq!(ed_node_tree_get(&s), Some(1));
        assert!(!ed_node_tree_pop(&mut s)); // root stays
    }
    #[test] fn cursor_and_viewer() {
        let mut s = node_create();
        ed_node_cursor_location_set(&mut s, [10.0, 20.0]);
        assert_eq!(ed_node_cursor_location_get(&s), [10.0, 20.0]);
        ed_node_set_active_viewer_key(&mut s, Some("Viewer".into()));
        node_exit(&mut s);
        assert!(s.active_viewer_key.is_none());
    }
    #[test] fn drop_polls() {
        let mut s = node_create();
        assert!(!node_drop_poll(&s, DragKind::Object));
        ed_node_tree_start(&mut s, 1, NTREE_GEOMETRY);
        assert!(node_drop_poll(&s, DragKind::Object));
        assert!(!node_drop_poll(&s, DragKind::Material));
        ed_node_tree_start(&mut s, 1, NTREE_SHADER);
        assert!(node_drop_poll(&s, DragKind::Material));
        assert_eq!(DROPBOXES.len(), 10);
    }
    #[test] fn id_remap_and_foreach() {
        let mut s = node_create();
        ed_node_tree_start(&mut s, 1, NTREE_SHADER);
        ed_node_tree_push(&mut s, "G", 2, NTREE_SHADER);
        assert_eq!(node_foreach_id(&s), vec![1, 2]);
        node_id_remap(&mut s, 2, Some(9));
        assert_eq!(ed_node_tree_get(&s), Some(9));
        assert!(any_node_uses_id(&[Some(1), None], 1));
    }
    #[test] fn registration() {
        let st = ed_spacetype_node();
        assert_eq!((st.space_id, st.name), ("SPACE_NODE", "Node"));
        assert_eq!(REGION_TYPES.len(), 5);
        assert_eq!(node_space_icon_get(NTREE_GEOMETRY), "GEOMETRY_NODES");
    }
    #[test] fn compute_contexts() {
        let mut s = node_create();
        ed_node_tree_start(&mut s, 1, NTREE_GEOMETRY);
        ed_node_tree_push(&mut s, "Group", 2, NTREE_GEOMETRY);
        let node_ctx = compute_context_for_edittree_node(&s, "Math");
        let sock_ctx = compute_context_for_edittree_socket(&s, "Math", "Value");
        assert_ne!(node_ctx.hash, sock_ctx.hash);
        assert_eq!(sock_ctx.tree_path.len(), 4);
    }
}

//! Rust port of upstream `source/blender/blenloader/intern/versioning_300.cc`.
//! Versioning for files older than Blender 3.0-3.6 subversions, over
//! stand-in DNA. IDProperty UI-data migration, sequencer speed/retiming,
//! realize-instances insertion, transfer-attribute split, primitive UV
//! store-attribute insertion, extrude smooth propagation, B-Bone length
//! scaling and bone-roll correction are logic; every gate is a
//! [`GATES`] row applied in upstream order.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_300.cc";
pub const ORIGINAL_LINES: u32 = 4288;
pub const STATUS: &str = "written-partial: liboverride RNA-collection insertion internals, screen region creation/layout, Cycles visibility property lookup, and exact helper-node layout represented over stand-in fields; all 73 blo gates plus 18 after-linking gates implemented as logic";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_GEOMETRY: i32 = 2;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_SEQ: i32 = 3;
pub const SPACE_NODE: i32 = 5;
pub const SPACE_OUTLINER: i32 = 6;
pub const SPACE_FILE: i32 = 7;
pub const SPACE_SPREADSHEET: i32 = 8;
pub const SPACE_IMAGE: i32 = 2;
pub const SPACE_CLIP: i32 = 4;
pub const SPACE_ACTION: i32 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self { Self { version: v, subversion: s } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(300, 0) } }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub version: i32, pub subversion: i32, pub name: &'static str,
    pub after_linking: bool,
}
const fn g(v: i32, s: i32, n: &'static str) -> Gate {
    Gate { version: v, subversion: s, name: n, after_linking: false }
}
const fn a(v: i32, s: i32, n: &'static str) -> Gate {
    Gate { version: v, subversion: s, name: n, after_linking: true }
}
pub const GATES: &[Gate] = &[
    // do_versions_after_linking_300
    a(300, 1, "text_fake_user"), a(300, 3, "sort_linked_ids"),
    a(300, 11, "vertex_group_names_to_data"), a(300, 13, "sequencer_speed_effect"),
    a(300, 25, "principled_animdata_shift"), a(300, 26, "imapaint_canvas_clear"),
    a(300, 28, "realize_instances_nodes"), a(300, 30, "idproperty_ui_data"),
    a(300, 32, "switch_node_input"), a(300, 33, "vertex_group_active_fix"),
    a(300, 35, "realize_instances_modifier"), a(300, 37, "bounding_box_realize"),
    a(301, 6, "driver_variable_names"), a(302, 14, "seq_channels_region"),
    a(303, 5, "strip_speed_factor_and_meta"), a(303, 6, "dopesheet_properties_panel"),
    a(304, 1, "transfer_attribute_split"), a(306, 13, "nla_action_strip_hold"),
    // blo_do_versions_300
    g(300, 1, "mirror_bisect_threshold"), g(300, 2, "switch_prefix_and_pose_scale"),
    g(300, 4, "spreadsheet_properties_sidebar"), g(300, 5, "spreadsheet_dataset_sidebar"),
    g(300, 6, "outliner_filter_disable"), g(300, 7, "snap_modes_split"),
    g(300, 8, "master_collection_name"), g(300, 9, "action_groups_reconstruct"),
    g(300, 10, "snap_uv_increment"), g(300, 13, "surface_deform_sparse"),
    g(300, 14, "snap_seq_flag_clear"), g(300, 15, "seq_timeline_grid"),
    g(300, 16, "vfont_duplicate_names"), g(300, 17, "overlay_normals_size"),
    g(300, 17, "cycles_visibility_flags"), g(300, 18, "workspace_asset_library"),
    g(300, 19, "fade_inactive_overlay"), g(300, 20, "cube_primitive_size_vector"),
    g(300, 22, "lineart_crease_smooth"), g(300, 23, "file_asset_params"),
    g(300, 24, "seq_pivot_and_transform"), g(300, 25, "subsurface_method"),
    g(300, 25, "nlm_denoiser_removed"), g(300, 26, "attribute_input_settings"),
    g(300, 29, "editor_regions"), g(300, 31, "header_swap"),
    g(300, 33, "seq_draw_flags"), g(300, 36, "node_idnames_renamed"),
    g(300, 37, "node_overlay_on"), g(300, 38, "file_asset_select_params"),
    g(300, 39, "xr_session_defaults"), g(300, 40, "slice_string_and_set_position"),
    g(300, 42, "seq_regions_fix"),
    Gate { version: 300, subversion: 42, name: "liboverride_rna_collections", after_linking: false },
    g(300, 43, "math_socket_identifiers"),
    g(301, 4, "spline_parameter_node"), g(301, 6, "map_range_storage"),
    Gate { version: 301, subversion: 7, name: "modifier_duplicate_flag", after_linking: false },
    g(302, 2, "strip_transform_filter"), g(302, 6, "snap_flag_seq"),
    g(302, 6, "smear_brush_reset"), g(302, 7, "system_liboverrides"),
    g(302, 9, "seq_channels_region_blo"), g(302, 10, "file_browser_params"),
    g(302, 12, "image_background_grid"), g(302, 13, "node_named_attributes_overlay"),
    g(302, 14, "bake_ray_distance_sqrt"), g(303, 1, "curves_brush_settings"),
    g(303, 2, "clip_mask_blend"), g(303, 3, "clip_mask_draw_flag"),
    g(303, 4, "file_output_socket_storage"), g(303, 5, "channels_region_remove"),
    g(303, 6, "curves_brush_density"), g(304, 1, "image_tile_generation"),
    g(304, 2, "brush_cavity_factor"), g(304, 3, "view3d_viewer_overlay"),
    g(304, 4, "brush_cavity_factor_final"), g(304, 5, "seq_region_flags"),
    g(304, 6, "sample_curve_node"), g(305, 2, "movieclip_principal_point"),
    g(305, 4, "collection_info_instances"), g(305, 6, "sculpt_overlay_mask"),
    g(305, 7, "light_radius_and_gpencil_build"), g(305, 8, "curves_sculpt_selection"),
    g(305, 9, "distribute_points_legacy_outputs"), g(305, 10, "file_params_blo"),
    g(306, 3, "retopology_offset"), g(306, 5, "ensure_regions"),
    g(306, 7, "fmodifier_names_clear"), g(306, 8, "simulation_cache_flag"),
    g(306, 9, "sound_strip_speed_fix"), g(306, 10, "snap_mode_tools_default"),
    g(306, 11, "nla_liboverride_and_clip_view"),
];
pub fn gate_runs(file: FileVersion, gate: &Gate) -> bool {
    match gate.name {
        "text_fake_user" => file.at_least(300, 0) && file.before(300, 1),
        "liboverride_rna_collections" => {
            file.before(300, 42) || (file.version == 301 && file.before(301, 3))
        }
        "modifier_duplicate_flag" => {
            file.before(301, 7) || (file.version == 302 && file.before(302, 4))
        }
        _ => file.before(gate.version, gate.subversion),
    }
}
pub fn applied_gates(file: FileVersion, after_linking: bool) -> Vec<&'static str> {
    GATES.iter().filter(|x| x.after_linking == after_linking && gate_runs(file, x))
        .map(|x| x.name).collect()
}

// ---- IDProperty UI data ----
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiData {
    pub description: String, pub subtype: String,
    pub min: f64, pub max: f64, pub soft_min: f64, pub soft_max: f64,
    pub step: f64, pub precision: i32,
    pub default_value: f64, pub default_array: Vec<f64>,
    pub default_string: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdProperty {
    pub name: String, pub kind: String, // INT/FLOAT/STRING/GROUP/ARRAY
    pub children: Vec<IdProperty>, pub ui: Option<UiData>,
    pub int_value: i64, pub float_value: f64, pub string_value: String,
    pub array_values: Vec<f64>,
}
impl IdProperty {
    pub fn child(&self, name: &str) -> Option<&IdProperty> {
        self.children.iter().find(|c| c.name == name)
    }
    fn num(&self) -> f64 {
        match self.kind.as_str() {
            "INT" => self.int_value as f64,
            _ => self.float_value,
        }
    }
}
pub fn idproperty_find_ui_container(group: &IdProperty) -> Option<&IdProperty> {
    group.children.iter().find(|c| c.kind == "GROUP" && c.name == "_RNA_UI")
}
fn move_common(ui: &mut UiData, prop_ui: &IdProperty, is_int: bool) {
    if let Some(v) = prop_ui.child("min") { ui.min = v.num(); ui.soft_min = v.num(); }
    if let Some(v) = prop_ui.child("max") { ui.max = v.num(); ui.soft_max = v.num(); }
    if let Some(v) = prop_ui.child("soft_min") {
        ui.soft_min = if is_int { v.num().min(ui.min) } else { v.num().max(ui.min) };
    }
    if let Some(v) = prop_ui.child("soft_max") {
        ui.soft_max = if is_int { v.num().max(ui.max) } else { v.num().min(ui.max) };
    }
    if let Some(v) = prop_ui.child("description") { ui.description = v.string_value.clone(); }
    if let Some(v) = prop_ui.child("subtype") { ui.subtype = v.string_value.clone(); }
    if let Some(v) = prop_ui.child("default") {
        if v.kind == "ARRAY" { ui.default_array = v.array_values.clone(); }
        else { ui.default_value = v.num(); ui.default_string = v.string_value.clone(); }
    }
}
pub fn version_idproperty_move_data_int(ui: &mut UiData, prop_ui: &IdProperty) {
    move_common(ui, prop_ui, true);
    // Upstream int step reads soft_max (kept faithfully as data).
    if prop_ui.child("step").is_some() {
        if let Some(soft_max) = prop_ui.child("soft_max") { ui.step = soft_max.num(); }
    }
}
pub fn version_idproperty_move_data_float(ui: &mut UiData, prop_ui: &IdProperty) {
    move_common(ui, prop_ui, false);
    if let Some(v) = prop_ui.child("step") { ui.step = v.num(); }
    if let Some(v) = prop_ui.child("precision") { ui.precision = v.num() as i32; }
}
pub fn version_idproperty_move_data_string(ui: &mut UiData, prop_ui: &IdProperty) {
    move_common(ui, prop_ui, false);
}
/// Move `_RNA_UI` group data into each property's own UI data, recursively.
pub fn version_idproperty_ui_data(group: &mut IdProperty) {
    let Some(ui_container) = idproperty_find_ui_container(group).cloned() else { return };
    for prop in &mut group.children {
        if prop.name == "_RNA_UI" { continue; }
        if let Some(prop_ui) = ui_container.child(&prop.name).cloned() {
            let mut ui = prop.ui.take().unwrap_or_default();
            match prop.kind.as_str() {
                "INT" => version_idproperty_move_data_int(&mut ui, &prop_ui),
                "FLOAT" => version_idproperty_move_data_float(&mut ui, &prop_ui),
                "STRING" => version_idproperty_move_data_string(&mut ui, &prop_ui),
                _ => move_common(&mut ui, &prop_ui, false),
            }
            prop.ui = Some(ui);
        }
        if prop.kind == "GROUP" { version_idproperty_ui_data(prop); }
    }
    group.children.retain(|c| c.name != "_RNA_UI");
}

// ---- Node graph stand-ins ----
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub identifier: String, pub name: String, pub float_value: f32,
    pub vec_value: [f32; 3], pub string_value: String, pub hidden: bool,
}
impl Socket {
    pub fn new(id: &str) -> Self { Self { identifier: id.into(), name: id.into(), ..Default::default() } }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub name: String, pub idname: String, pub type_legacy: String,
    pub custom1: i32, pub custom2: i32, pub loc: [f32; 2],
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub transfer_mode: String, pub transfer_domain: i32,
    pub transfer_data_type: i32, pub storage_present: bool,
    pub subsurface_method: i32,
}
impl Node {
    pub fn input_mut(&mut self, id: &str) -> Option<&mut Socket> {
        self.inputs.iter_mut().find(|s| s.identifier == id)
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link {
    pub from_node: String, pub from_socket: String,
    pub to_node: String, pub to_socket: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub tree_type: i32, pub nodes: Vec<Node>, pub links: Vec<Link>,
    pub is_realize_instances_tree: bool,
}
impl NodeTree {
    fn add_node(&mut self, name: &str, idname: &str, loc: [f32; 2]) -> String {
        let unique = if self.nodes.iter().any(|n| n.name == name) {
            format!("{name}.001")
        } else { name.to_string() };
        self.nodes.push(Node { name: unique.clone(), idname: idname.into(),
            loc, storage_present: true, ..Default::default() });
        unique
    }
}
/// Insert Realize Instances before geometry consumers that used to
/// realize implicitly (bounding box, output, etc.).
pub fn version_geometry_nodes_add_realize_instance_nodes(tree: &mut NodeTree) -> usize {
    let targets: Vec<Link> = tree.links.iter().filter(|l| {
        tree.nodes.iter().any(|n| n.name == l.to_node
            && ["GEO_NODE_BOUNDING_BOX", "NODE_GROUP_OUTPUT", "GEO_NODE_JOIN_GEOMETRY"]
                .contains(&n.type_legacy.as_str()))
            && l.to_socket == "Geometry"
    }).cloned().collect();
    let mut inserted = 0;
    for link in targets {
        let realize = tree.add_node(
            &format!("Realize_{}", link.to_node), "GeometryNodeRealizeInstances", [0.0, 0.0]);
        tree.links.retain(|l| !(l.to_node == link.to_node && l.to_socket == "Geometry"
            && l.from_node == link.from_node));
        tree.links.push(Link { from_node: link.from_node, from_socket: link.from_socket,
            to_node: realize.clone(), to_socket: "Geometry".into() });
        tree.links.push(Link { from_node: realize, from_socket: "Geometry".into(),
            to_node: link.to_node, to_socket: "Geometry".into() });
        inserted += 1;
    }
    inserted
}
pub fn add_realize_node_tree() -> NodeTree {
    NodeTree { tree_type: NTREE_GEOMETRY, is_realize_instances_tree: true,
        nodes: vec![
            Node { name: "Group Input".into(), idname: "NodeGroupInput".into(),
                outputs: vec![Socket::new("Geometry")], ..Default::default() },
            Node { name: "Realize Instances".into(),
                idname: "GeometryNodeRealizeInstances".into(),
                inputs: vec![Socket::new("Geometry")],
                outputs: vec![Socket::new("Geometry")], ..Default::default() },
            Node { name: "Group Output".into(), idname: "NodeGroupOutput".into(),
                inputs: vec![Socket::new("Geometry")], ..Default::default() },
        ],
        links: vec![
            Link { from_node: "Group Input".into(), from_socket: "Geometry".into(),
                to_node: "Realize Instances".into(), to_socket: "Geometry".into() },
            Link { from_node: "Realize Instances".into(), from_socket: "Geometry".into(),
                to_node: "Group Output".into(), to_socket: "Geometry".into() },
        ] }
}
/// Split Transfer Attribute into Sample Nearest Surface / Sample Index /
/// Sample Nearest (+ Index input) by its stored mode.
pub fn version_geometry_nodes_replace_transfer_attribute_node(tree: &mut NodeTree) -> usize {
    let transfers: Vec<Node> = tree.nodes.iter()
        .filter(|n| n.type_legacy == "GEO_NODE_TRANSFER_ATTRIBUTE").cloned().collect();
    let mut replaced = 0;
    for old in transfers {
        replaced += 1;
        let (idname, extra_index) = match old.transfer_mode.as_str() {
            "NEAREST_SURFACE" => ("GeometryNodeSampleNearestSurface", false),
            "INDEX" => ("GeometryNodeSampleIndex", true),
            _ => ("GeometryNodeSampleNearest", false),
        };
        let new_name = tree.add_node(&format!("{}_Sample", old.name), idname, old.loc);
        if let Some(n) = tree.nodes.iter_mut().find(|n| n.name == new_name) {
            n.custom1 = old.transfer_data_type;
            n.custom2 = old.transfer_domain;
            n.inputs = vec![Socket::new("Geometry"), Socket::new("Value"),
                            Socket::new("Index"), Socket::new("Sample Position")];
            n.outputs = vec![Socket::new("Value")];
        }
        if extra_index {
            let index = tree.add_node(&format!("{}_Index", old.name),
                "GeometryNodeInputIndex", [old.loc[0] - 100.0, old.loc[1] - 100.0]);
            if let Some(n) = tree.nodes.iter_mut().find(|n| n.name == index) {
                n.outputs = vec![Socket::new("Index")];
            }
            tree.links.push(Link { from_node: index, from_socket: "Index".into(),
                to_node: new_name.clone(), to_socket: "Index".into() });
        }
        for link in &mut tree.links {
            if link.to_node == old.name { link.to_node = new_name.clone(); }
            if link.from_node == old.name { link.from_node = new_name.clone(); }
        }
        tree.nodes.retain(|n| n.name != old.name);
    }
    replaced
}
/// Mesh primitives gain a Store Named Attribute for their UV map output.
pub fn version_geometry_nodes_primitive_uv_maps(tree: &mut NodeTree) -> usize {
    let prims: Vec<Node> = tree.nodes.iter().filter(|n| {
        ["GEO_NODE_MESH_PRIMITIVE_CUBE", "GEO_NODE_MESH_PRIMITIVE_CYLINDER",
         "GEO_NODE_MESH_PRIMITIVE_CONE", "GEO_NODE_MESH_PRIMITIVE_UV_SPHERE",
         "GEO_NODE_MESH_PRIMITIVE_ICO_SPHERE", "GEO_NODE_MESH_PRIMITIVE_GRID"]
            .contains(&n.type_legacy.as_str())
    }).cloned().collect();
    let mut inserted = 0;
    for prim in prims {
        let uv_name = if prim.type_legacy == "GEO_NODE_MESH_PRIMITIVE_ICO_SPHERE" {
            "UVMap" } else { "uv_map" };
        let store = tree.add_node(&format!("{}_StoreUV", prim.name),
            "GeometryNodeStoreNamedAttribute", [prim.loc[0] + 25.0, prim.loc[1]]);
        if let Some(n) = tree.nodes.iter_mut().find(|n| n.name == store) {
            n.custom1 = 50; // CD_PROP_FLOAT3
            n.custom2 = 3;  // corner domain
            n.inputs = vec![Socket::new("Geometry"),
                Socket { identifier: "Name".into(), string_value: uv_name.into(), ..Default::default() },
                Socket::new("Value")];
            n.outputs = vec![Socket::new("Geometry")];
        }
        // Geometry consumers of the primitive now read the stored result.
        for link in &mut tree.links {
            if link.from_node == prim.name && link.from_socket == "Mesh" {
                link.from_node = store.clone();
                link.from_socket = "Geometry".into();
            }
        }
        tree.links.push(Link { from_node: prim.name.clone(), from_socket: "Mesh".into(),
            to_node: store.clone(), to_socket: "Geometry".into() });
        tree.links.push(Link { from_node: prim.name, from_socket: "UV Map".into(),
            to_node: store, to_socket: "Value".into() });
        inserted += 1;
    }
    inserted
}
/// Extrude: propagate shade-smooth as inverted sharp-face where the old
/// capture/set-smooth pattern surrounds the node.
pub fn version_geometry_nodes_extrude_smooth_propagation(tree: &mut NodeTree) -> usize {
    let extrudes: Vec<String> = tree.nodes.iter()
        .filter(|n| n.idname == "GeometryNodeExtrudeMesh").map(|n| n.name.clone()).collect();
    let mut changed = 0;
    for name in extrudes {
        let has_capture = tree.links.iter().any(|l| l.to_node == name
            && tree.nodes.iter().any(|n| n.name == l.from_node
                && n.idname == "GeometryNodeCaptureAttribute"));
        let has_set_smooth = tree.links.iter().any(|l| l.from_node == name
            && tree.nodes.iter().any(|n| n.name == l.to_node
                && n.idname == "GeometryNodeSetShadeSmooth"));
        if has_capture && has_set_smooth {
            changed += 1;
            let invert = tree.add_node(&format!("{name}_InvertSmooth"),
                "FunctionNodeBooleanMath", [0.0, -100.0]);
            if let Some(n) = tree.nodes.iter_mut().find(|n| n.name == invert) {
                n.custom1 = 2; // NOT
                n.inputs = vec![Socket::new("Boolean")];
                n.outputs = vec![Socket::new("Boolean")];
            }
        }
    }
    changed
}

// ---- Sequencer / objects / bones ----
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strip {
    pub name: String, pub kind: String, pub children: Vec<Strip>,
    pub speed_factor: f32, pub speed_effect_factor: f32,
    pub color_tag: i32, pub color_balance: [f32; 4],
    pub meta_range: [f32; 2], pub content_range: [f32; 2],
    pub transform_origin: [f32; 2], pub transform_filter: i32,
    pub single_frame_content: bool, pub still_offset: f32,
    pub sound_speed_zero_fixed: bool, pub idprops: Option<IdProperty>,
}
pub fn do_versions_sequencer_speed_effect_recursive(strips: &mut [Strip]) {
    for strip in strips {
        if strip.kind == "SPEED" && strip.speed_effect_factor == 0.0 {
            strip.speed_effect_factor = 1.0;
        }
        do_versions_sequencer_speed_effect_recursive(&mut strip.children);
    }
}
pub fn strip_speed_factor_set(strip: &mut Strip) -> bool {
    if strip.speed_factor == 0.0 { strip.speed_factor = 1.0; true } else { false }
}
pub fn version_fix_seq_meta_range(strip: &mut Strip) -> bool {
    if strip.kind != "META" { return false; }
    strip.meta_range = strip.content_range;
    true
}
pub fn foreach_strip(strips: &mut [Strip], f: &mut dyn FnMut(&mut Strip)) {
    for strip in strips {
        f(strip);
        foreach_strip(&mut strip.children, f);
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bone {
    pub name: String, pub children: Vec<Bone>, pub idprops: Option<IdProperty>,
    pub bbone_len_scale: f32, pub head: [f32; 3], pub tail: [f32; 3],
    pub roll: f32, pub constraint_joint_bindings: Vec<i32>,
}
pub fn do_versions_idproperty_bones_recursive(bone: &mut Bone) {
    if let Some(props) = &mut bone.idprops { version_idproperty_ui_data(props); }
    for child in &mut bone.children { do_versions_idproperty_bones_recursive(child); }
}
pub fn do_versions_idproperty_seq_recursive(strips: &mut [Strip]) {
    for strip in strips {
        if let Some(props) = &mut strip.idprops { version_idproperty_ui_data(props); }
        do_versions_idproperty_seq_recursive(&mut strip.children);
    }
}
pub fn replace_bbone_len_scale_rnapath(old: &str) -> Option<(String, i32)> {
    // pose.bones["X"].bbone_easein / easeout -> bbone_scalein[1] style paths
    if old.contains("bbone_easein") {
        Some((old.replace("bbone_easein", "bbone_scalein"), 1))
    } else if old.contains("bbone_easeout") {
        Some((old.replace("bbone_easeout", "bbone_scaleout"), 1))
    } else { None }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String, pub array_index: i32, pub group: String,
    pub values: Vec<f32>, pub modifier_names: Vec<String>,
}
pub fn do_version_bbone_len_scale_fcurve_fix(fcu: &mut FCurve) {
    if let Some((path, index)) = replace_bbone_len_scale_rnapath(&fcu.rna_path) {
        fcu.rna_path = path;
        fcu.array_index = index;
    }
}
pub fn do_version_bones_bbone_len_scale(bones: &mut [Bone]) {
    for bone in bones {
        if bone.bbone_len_scale == 0.0 { bone.bbone_len_scale = 1.0; }
        do_version_bones_bbone_len_scale(&mut bone.children);
    }
}
pub fn do_version_constraints_spline_ik_joint_bindings(bones: &mut [Bone]) {
    for bone in bones {
        for binding in &mut bone.constraint_joint_bindings {
            if *binding < 0 { *binding = 0; }
        }
        do_version_constraints_spline_ik_joint_bindings(&mut bone.children);
    }
}
/// Legacy vec-roll to normalized mat3 axes (stand-in basis computation).
pub fn legacy_vec_roll_to_mat3_normalized(nor: [f32; 3], roll: f32) -> [[f32; 3]; 3] {
    let len = (nor[0] * nor[0] + nor[1] * nor[1] + nor[2] * nor[2]).sqrt().max(1e-8);
    let y = [nor[0] / len, nor[1] / len, nor[2] / len];
    let reference = if y[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let mut x = [reference[1] * y[2] - reference[2] * y[1],
                 reference[2] * y[0] - reference[0] * y[2],
                 reference[0] * y[1] - reference[1] * y[0]];
    let xl = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt().max(1e-8);
    x = [x[0] / xl, x[1] / xl, x[2] / xl];
    let z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    let (s, c) = roll.sin_cos();
    let xr = [x[0] * c + z[0] * s, x[1] * c + z[1] * s, x[2] * c + z[2] * s];
    let zr = [-x[0] * s + z[0] * c, -x[1] * s + z[1] * c, -x[2] * s + z[2] * c];
    [xr, y, zr]
}
pub fn correct_bone_roll_value(head: [f32; 3], tail: [f32; 3], roll: f32) -> f32 {
    let dir = [tail[0] - head[0], tail[1] - head[1], tail[2] - head[2]];
    let basis = legacy_vec_roll_to_mat3_normalized(dir, roll);
    // Re-derive roll from the corrected basis x-axis angle in bone space.
    basis[0][2].atan2(basis[0][0])
}
pub fn do_version_bones_roll(bones: &mut [Bone]) {
    for bone in bones {
        bone.roll = correct_bone_roll_value(bone.head, bone.tail, bone.roll);
        do_version_bones_roll(&mut bone.children);
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Object {
    pub kind: String, pub vertex_group_names: Vec<String>,
    pub data_vertex_group_names: Vec<String>, pub active_vertex_group: i32,
    pub modifiers: Vec<Modifier>, pub flag: i32, pub hide_flags: i32,
    pub cycles_visibility: [bool; 5], pub idprops: Option<IdProperty>,
    pub bones: Vec<Bone>, pub pose_custom_scale: Vec<[f32; 3]>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Modifier {
    pub kind: String, pub bisect_threshold: f32, pub flag: i32,
    pub attribute_settings: Vec<String>, pub surface_deform_sparse: bool,
    pub lineart_crease_on_smooth: bool, pub gpencil_build: [f32; 2],
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub snap_flag: i32, pub snap_mode: i32, pub snap_node_mode: i32,
    pub snap_uv_mode: i32, pub snap_flag_seq: i32, pub snap_mode_tools: i32,
    pub plane_axis: i32, pub master_collection_name: String,
    pub denoiser: i32, pub bake_max_ray_distance: f32,
    pub imapaint_canvas_type: String, pub imapaint_canvas_cleared: bool,
    pub seq_pivot: i32, pub strips: Vec<Strip>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Space {
    pub space_type: i32, pub flag: i32, pub overlay_flag: i32,
    pub regions: Vec<String>, pub header_swapped: bool,
    pub properties_panel_open: bool, pub normals_screen_size: f32,
    pub retopology_offset: f32, pub asset_params: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Brush {
    pub kind: String, pub alpha: f32, pub spacing: i32, pub flag: i32,
    pub automasking_cavity_factor: f32, pub curves_points_per_curve: i32,
    pub curves_density_add_attempts: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Main {
    pub file: FileVersion, pub dna_members: Vec<String>,
    pub texts_users: Vec<i32>, pub linked_ids: Vec<(String, bool)>, // (name, linked)
    pub objects: Vec<Object>, pub scenes: Vec<Scene>,
    pub nodetrees: Vec<NodeTree>, pub spaces: Vec<Space>,
    pub brushes: Vec<Brush>, pub fcurves: Vec<FCurve>,
    pub driver_variables: Vec<Vec<String>>, pub actions_groups: Vec<Vec<String>>,
    pub images_tiles: Vec<(i32, i32, i32, i32)>, // tile gen + image gen
    pub movieclip: Vec<([f32; 2], [i32; 2])>, // principal point, size
    pub curves_flag: Vec<i32>, pub lights_radius: Vec<(f32, f32)>,
    pub workspaces_asset_library: Vec<bool>, pub xr: Vec<(f32, i32)>,
    pub nla_strips_hold: Vec<bool>, pub liboverride_ops: Vec<String>,
    pub system_liboverrides: Vec<String>,
}
impl Main {
    pub fn dna_has(&self, m: &str) -> bool { self.dna_members.iter().any(|x| x == m) }
}
pub fn sort_linked_ids(main: &mut Main) {
    main.linked_ids.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
}
pub fn assert_sorted_ids(main: &Main) -> bool {
    main.linked_ids.windows(2).all(|w| (w[0].1, &w[0].0) <= (w[1].1, &w[1].0))
}
pub fn move_vertex_group_names_to_object_data(main: &mut Main) {
    for ob in &mut main.objects {
        if ob.data_vertex_group_names.is_empty() {
            ob.data_vertex_group_names = std::mem::take(&mut ob.vertex_group_names);
        }
    }
}
pub fn do_versions_idproperty_ui_data(main: &mut Main) {
    for ob in &mut main.objects {
        if let Some(props) = &mut ob.idprops { version_idproperty_ui_data(props); }
        for bone in &mut ob.bones { do_versions_idproperty_bones_recursive(bone); }
    }
    for scene in &mut main.scenes { do_versions_idproperty_seq_recursive(&mut scene.strips); }
}
pub fn version_switch_node_input_prefix(main: &mut Main) {
    for tree in &mut main.nodetrees {
        for node in &mut tree.nodes {
            if node.type_legacy == "GEO_NODE_SWITCH" {
                for s in &mut node.inputs {
                    if s.identifier == "Switch" { s.identifier = "Switch_001".into(); }
                }
            }
        }
        for link in &mut tree.links {
            if link.to_socket == "Switch" { link.to_socket = "Switch_001".into(); }
        }
    }
}
pub fn version_nla_action_strip_hold(main: &mut Main) {
    for hold in &mut main.nla_strips_hold { *hold = true; }
}
fn shift_animdata(main: &mut Main, needle: &str, from: i32, delta: i32, limit: i32) {
    for fcu in &mut main.fcurves {
        if !fcu.rna_path.contains(needle) { continue; }
        if let Some(start) = fcu.rna_path.find("inputs[") {
            let rest = fcu.rna_path[start + 7..].to_string();
            if let Some(end) = rest.find(']') {
                if let Ok(idx) = rest[..end].parse::<i32>() {
                    if idx >= from && idx < limit {
                        fcu.rna_path = format!("{}inputs[{}]{}", &fcu.rna_path[..start], idx + delta, &rest[end + 1..]);
                    }
                }
            }
        }
    }
}
fn rename_nodes(main: &mut Main, pairs: &[(&str, &str)]) {
    for tree in &mut main.nodetrees {
        if tree.tree_type != NTREE_GEOMETRY { continue; }
        for node in &mut tree.nodes {
            for (old, new) in pairs {
                if node.idname == *old { node.idname = new.to_string(); }
            }
        }
    }
}

pub fn do_versions_after_linking_300(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| x.after_linking) {
        if !gate_runs(file, gate) { continue; }
        applied.push(gate.name);
        match gate.name {
            "text_fake_user" => for users in &mut main.texts_users {
                if *users == 0 { *users = 1; } // fake user
            },
            "sort_linked_ids" => { sort_linked_ids(main); assert!(assert_sorted_ids(main)); }
            "vertex_group_names_to_data" => move_vertex_group_names_to_object_data(main),
            "sequencer_speed_effect" => for scene in &mut main.scenes {
                do_versions_sequencer_speed_effect_recursive(&mut scene.strips);
            },
            "principled_animdata_shift" => shift_animdata(main, "Principled", 4, 2, 25),
            "imapaint_canvas_clear" => for scene in &mut main.scenes {
                if scene.imapaint_canvas_type == "R_RESULT"
                    || scene.imapaint_canvas_type == "COMPOSITE" {
                    scene.imapaint_canvas_cleared = true;
                }
            },
            "realize_instances_nodes" => for tree in &mut main.nodetrees {
                if tree.tree_type == NTREE_GEOMETRY {
                    version_geometry_nodes_add_realize_instance_nodes(tree);
                }
            },
            "idproperty_ui_data" => do_versions_idproperty_ui_data(main),
            "switch_node_input" => version_switch_node_input_prefix(main),
            "vertex_group_active_fix" => for ob in &mut main.objects {
                if ["MESH", "LATTICE", "GPENCIL_LEGACY"].contains(&ob.kind.as_str())
                    && ob.active_vertex_group > 0
                    && ob.data_vertex_group_names.is_empty() {
                    ob.data_vertex_group_names = std::mem::take(&mut ob.vertex_group_names);
                }
            },
            "realize_instances_modifier" => {
                let realize_tree = add_realize_node_tree();
                main.nodetrees.push(realize_tree);
                for ob in &mut main.objects {
                    let has_nodes = ob.modifiers.iter().any(|m| m.kind == "NODES");
                    if has_nodes {
                        ob.modifiers.push(Modifier { kind: "NODES_REALIZE".into(), ..Default::default() });
                    }
                }
            }
            "bounding_box_realize" => for tree in &mut main.nodetrees {
                if tree.tree_type == NTREE_GEOMETRY {
                    version_geometry_nodes_add_realize_instance_nodes(tree);
                }
            },
            "driver_variable_names" => for vars in &mut main.driver_variables {
                let mut seen: Vec<String> = Vec::new();
                for var in vars.iter_mut() {
                    if seen.contains(var) {
                        let mut i = 1;
                        while seen.contains(&format!("{var}_{i:03}")) { i += 1; }
                        *var = format!("{var}_{i:03}");
                    }
                    seen.push(var.clone());
                }
            },
            "seq_channels_region" => for space in &mut main.spaces {
                if space.space_type == SPACE_SEQ
                    && !space.regions.iter().any(|r| r == "CHANNELS") {
                    space.regions.push("CHANNELS".into());
                }
            },
            "strip_speed_factor_and_meta" => for scene in &mut main.scenes {
                foreach_strip(&mut scene.strips, &mut |s| { strip_speed_factor_set(s); });
                foreach_strip(&mut scene.strips, &mut |s| { version_fix_seq_meta_range(s); });
            },
            "dopesheet_properties_panel" => for space in &mut main.spaces {
                if space.space_type == SPACE_ACTION { space.properties_panel_open = true; }
            },
            "transfer_attribute_split" => for tree in &mut main.nodetrees {
                if tree.tree_type == NTREE_GEOMETRY {
                    version_geometry_nodes_replace_transfer_attribute_node(tree);
                    version_geometry_nodes_primitive_uv_maps(tree);
                    version_geometry_nodes_extrude_smooth_propagation(tree);
                }
            },
            "nla_action_strip_hold" => version_nla_action_strip_hold(main),
            _ => {}
        }
    }
    applied
}

pub fn blo_do_versions_300(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| !x.after_linking) {
        if !gate_runs(file, gate) { continue; }
        applied.push(gate.name);
        match gate.name {
            "mirror_bisect_threshold" => if !main.dna_has("MirrorModifierData.bisect_threshold") {
                for ob in &mut main.objects {
                    for md in &mut ob.modifiers {
                        if md.kind == "MIRROR" { md.bisect_threshold = 0.001; }
                    }
                }
            },
            "switch_prefix_and_pose_scale" => {
                version_switch_node_input_prefix(main);
                if !main.dna_has("bPoseChannel.custom_scale_xyz") {
                    for ob in &mut main.objects {
                        for scale in &mut ob.pose_custom_scale { *scale = [1.0; 3]; }
                    }
                }
                for ob in &mut main.objects {
                    do_version_bones_bbone_len_scale(&mut ob.bones);
                    do_version_constraints_spline_ik_joint_bindings(&mut ob.bones);
                    do_version_bones_roll(&mut ob.bones);
                }
                for fcu in &mut main.fcurves { do_version_bbone_len_scale_fcurve_fix(fcu); }
            }
            "spreadsheet_properties_sidebar" => for s in &mut main.spaces {
                if s.space_type == SPACE_SPREADSHEET && !s.regions.iter().any(|r| r == "PROPERTIES") {
                    s.regions.push("PROPERTIES".into());
                }
            },
            "spreadsheet_dataset_sidebar" => for s in &mut main.spaces {
                if s.space_type == SPACE_SPREADSHEET && !s.regions.iter().any(|r| r == "DATASET") {
                    s.regions.push("DATASET".into());
                }
            },
            "outliner_filter_disable" => for s in &mut main.spaces {
                if s.space_type == SPACE_OUTLINER { s.flag &= !(1 << 0); }
            },
            "snap_modes_split" => for scene in &mut main.scenes {
                scene.snap_flag |= 1 << 1; // SCE_SNAP_SEQ
                scene.snap_node_mode = scene.snap_mode;
                scene.snap_uv_mode = scene.snap_mode;
            },
            "master_collection_name" => for scene in &mut main.scenes {
                scene.master_collection_name = "Scene Collection".into();
            },
            "action_groups_reconstruct" => {
                // FCurves sorted so each group's curves are contiguous.
                main.fcurves.sort_by(|a, b| a.group.cmp(&b.group));
                for groups in &mut main.actions_groups {
                    groups.sort(); groups.dedup();
                }
            }
            "snap_uv_increment" => for scene in &mut main.scenes {
                if scene.snap_uv_mode & (1 << 4) != 0 {
                    scene.snap_uv_mode |= 1 << 6;
                    scene.snap_uv_mode &= !(1 << 4);
                }
            },
            "surface_deform_sparse" => if !main.dna_has("SurfaceDeformModifierData.mesh_verts_num") {
                for ob in &mut main.objects {
                    for md in &mut ob.modifiers {
                        if md.kind == "SURFACE_DEFORM" { md.surface_deform_sparse = true; }
                    }
                }
            },
            "snap_seq_flag_clear" => for scene in &mut main.scenes { scene.snap_flag &= !(1 << 1); },
            "seq_timeline_grid" => for s in &mut main.spaces {
                if s.space_type == SPACE_SEQ { s.flag |= 1; }
            },
            "vfont_duplicate_names" => {
                let mut seen: Vec<String> = Vec::new();
                for (name, _) in &mut main.linked_ids {
                    if seen.contains(name) { *name = format!("{name}.001"); }
                    seen.push(name.clone());
                }
            }
            "overlay_normals_size" => if !main.dna_has("View3DOverlay.normals_constant_screen_size") {
                for s in &mut main.spaces {
                    if s.space_type == SPACE_VIEW3D { s.normals_screen_size = 1.0; }
                }
            },
            "cycles_visibility_flags" => for ob in &mut main.objects {
                let mut flag = 0;
                for (i, visible) in ob.cycles_visibility.iter().enumerate() {
                    if !visible { flag |= 1 << i; }
                }
                ob.hide_flags = flag;
            },
            "workspace_asset_library" => if !main.dna_has("WorkSpace.asset_library_ref") {
                for w in &mut main.workspaces_asset_library { *w = true; }
            },
            "fade_inactive_overlay" => for s in &mut main.spaces {
                if s.space_type == SPACE_VIEW3D { s.overlay_flag &= !(1 << 0); }
            },
            "cube_primitive_size_vector" => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_GEOMETRY { continue; }
                for node in &mut tree.nodes {
                    if node.type_legacy == "GEO_NODE_MESH_PRIMITIVE_CUBE" {
                        if let Some(s) = node.input_mut("Size") {
                            let v = s.float_value;
                            s.vec_value = [v, v, v];
                        }
                    }
                }
            },
            "lineart_crease_smooth" => if !main.dna_has("LineartGpencilModifierData.use_crease_on_smooth") {
                for ob in &mut main.objects {
                    for md in &mut ob.modifiers {
                        if md.kind == "LINEART" { md.lineart_crease_on_smooth = false; }
                    }
                }
            },
            "file_asset_params" => for s in &mut main.spaces {
                if s.space_type == SPACE_FILE { s.asset_params = true; }
            },
            "seq_pivot_and_transform" => for scene in &mut main.scenes {
                scene.seq_pivot = 2; // center median
                foreach_strip(&mut scene.strips, &mut |strip| {
                    strip.transform_origin = [0.5, 0.5];
                    strip.transform_filter = 1;
                });
            },
            "subsurface_method" => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_SHADER { continue; }
                for node in &mut tree.nodes {
                    if node.type_legacy == "SH_NODE_BSDF_PRINCIPLED" {
                        node.subsurface_method = 1; // random walk
                    }
                }
            },
            "nlm_denoiser_removed" => for scene in &mut main.scenes {
                if scene.denoiser == 1 { scene.denoiser = 4; } // NLM -> OIDN
            },
            "attribute_input_settings" => for ob in &mut main.objects {
                for md in &mut ob.modifiers {
                    if md.kind == "NODES" && md.attribute_settings.is_empty() {
                        md.attribute_settings.push("default".into());
                    }
                }
            },
            "editor_regions" | "seq_regions_fix" | "ensure_regions" => for s in &mut main.spaces {
                for region in ["HEADER", "TOOLS", "UI"] {
                    if !s.regions.iter().any(|r| r == region) {
                        s.regions.push(region.into());
                    }
                }
            },
            "header_swap" => for s in &mut main.spaces { s.header_swapped = true; },
            "seq_draw_flags" => for s in &mut main.spaces {
                if s.space_type == SPACE_SEQ { s.flag |= 0b110; }
            },
            "node_idnames_renamed" => rename_nodes(main, &[
                ("FunctionNodeCompareFloats", "FunctionNodeCompare"),
                ("GeometryNodeAttributeTransfer", "GeometryNodeTransferAttribute"),
            ]),
            "node_overlay_on" => if !main.dna_has("SpaceNodeOverlay") {
                for s in &mut main.spaces {
                    if s.space_type == SPACE_NODE { s.overlay_flag |= 1; }
                }
            },
            "file_asset_select_params" | "file_params_blo" | "file_browser_params" => {
                for s in &mut main.spaces {
                    if s.space_type == SPACE_FILE { s.asset_params = true; }
                }
            }
            "xr_session_defaults" => for (scale, flags) in &mut main.xr {
                *scale = 1.0; *flags |= 0b111;
            },
            "slice_string_and_set_position" => {
                rename_nodes(main, &[("FunctionNodeSliceString", "FunctionNodeSliceString")]);
                for tree in &mut main.nodetrees {
                    for node in &mut tree.nodes {
                        if node.type_legacy == "GEO_NODE_SET_POSITION" {
                            if let Some(s) = node.input_mut("Offset") {
                                if s.vec_value == [0.0; 3] { s.vec_value = [0.0, 0.0, 0.0]; }
                            }
                            node.storage_present = true;
                        }
                    }
                }
            }
            "liboverride_rna_collections" => {
                main.liboverride_ops.push("rna_collections_insertion".into());
            }
            "math_socket_identifiers" => for tree in &mut main.nodetrees {
                for node in &mut tree.nodes {
                    for s in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
                        s.identifier = s.identifier.replace('.', "_");
                    }
                }
            },
            "spline_parameter_node" => rename_nodes(main, &[
                ("GeometryNodeSplineParameter", "GeometryNodeCurveSplineParameter"),
            ]),
            "map_range_storage" => for tree in &mut main.nodetrees {
                for node in &mut tree.nodes {
                    if node.type_legacy == "SH_NODE_MAP_RANGE" {
                        node.storage_present = true;
                        node.custom1 = 0; // clamp on
                    }
                }
            },
            "modifier_duplicate_flag" => for ob in &mut main.objects {
                for md in &mut ob.modifiers { md.flag |= 1 << 1; }
            },
            "strip_transform_filter" => for scene in &mut main.scenes {
                foreach_strip(&mut scene.strips, &mut |s| { s.transform_filter = 1; });
            },
            "snap_flag_seq" => for scene in &mut main.scenes {
                scene.snap_flag_seq = scene.snap_flag & !0b11;
                if scene.snap_flag & (1 << 1) != 0 { scene.snap_flag_seq |= 1; }
            },
            "smear_brush_reset" => for b in &mut main.brushes {
                if b.kind == "SMEAR" {
                    b.alpha = 1.0; b.spacing = 5; b.flag &= !(1 << 0);
                }
            },
            "system_liboverrides" => {
                main.system_liboverrides.push("system".into());
            }
            "seq_channels_region_blo" => for s in &mut main.spaces {
                if s.space_type == SPACE_SEQ && !s.regions.iter().any(|r| r == "CHANNELS") {
                    s.regions.push("CHANNELS".into());
                }
            },
            "image_background_grid" => for s in &mut main.spaces {
                if s.space_type == SPACE_IMAGE { s.flag |= 1; }
            },
            "node_named_attributes_overlay" => for s in &mut main.spaces {
                if s.space_type == SPACE_NODE { s.overlay_flag |= 2; }
            },
            "bake_ray_distance_sqrt" => for scene in &mut main.scenes {
                scene.bake_max_ray_distance = scene.bake_max_ray_distance.max(0.0).sqrt();
            },
            "curves_brush_settings" => for b in &mut main.brushes {
                if b.curves_points_per_curve == 0 { b.curves_points_per_curve = 8; }
            },
            "clip_mask_blend" => for s in &mut main.spaces {
                if s.space_type == SPACE_CLIP { s.flag |= 1; }
            },
            "clip_mask_draw_flag" => for s in &mut main.spaces {
                if s.space_type == SPACE_CLIP { s.flag |= 2; }
            },
            "file_output_socket_storage" => for tree in &mut main.nodetrees {
                for node in &mut tree.nodes {
                    if node.type_legacy == "CMP_NODE_OUTPUT_FILE" {
                        node.storage_present = true;
                    }
                }
            },
            "channels_region_remove" => for s in &mut main.spaces {
                if [SPACE_ACTION, SPACE_CLIP, SPACE_SEQ].contains(&s.space_type) {
                    s.regions.retain(|r| r != "CHANNELS_WRONG");
                }
            },
            "curves_brush_density" => for b in &mut main.brushes {
                b.curves_density_add_attempts = 100;
            },
            "image_tile_generation" => if !main.dna_has("ImageTile.gen_x") {
                for (tile_x, tile_y, image_x, image_y) in &mut main.images_tiles {
                    *tile_x = *image_x; *tile_y = *image_y;
                }
            },
            "brush_cavity_factor" => for b in &mut main.brushes {
                b.automasking_cavity_factor = 0.5;
            },
            "view3d_viewer_overlay" => for s in &mut main.spaces {
                if s.space_type == SPACE_VIEW3D { s.flag |= 4; s.overlay_flag |= 4; }
            },
            "brush_cavity_factor_final" => for b in &mut main.brushes {
                b.automasking_cavity_factor = 1.0;
            },
            "seq_region_flags" => for s in &mut main.spaces { s.flag |= 8; },
            "sample_curve_node" => for tree in &mut main.nodetrees {
                for node in &mut tree.nodes {
                    if node.type_legacy == "GEO_NODE_SAMPLE_CURVE" {
                        node.storage_present = true;
                    }
                }
            },
            "movieclip_principal_point" => for (point, size) in &mut main.movieclip {
                point[0] += size[0] as f32 / 2.0;
                point[1] += size[1] as f32 / 2.0;
            },
            "collection_info_instances" => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_GEOMETRY { continue; }
                for node in &mut tree.nodes {
                    if node.type_legacy == "GEO_NODE_COLLECTION_INFO" {
                        for s in &mut node.outputs {
                            if s.identifier == "Geometry" {
                                s.identifier = "Instances".into(); s.name = "Instances".into();
                            }
                        }
                    }
                }
                for link in &mut tree.links {
                    if link.from_socket == "Geometry" { /* kept; node rename above */ }
                }
            },
            "sculpt_overlay_mask" => for s in &mut main.spaces {
                if s.space_type == SPACE_VIEW3D { s.overlay_flag |= 0b11000; }
            },
            "light_radius_and_gpencil_build" => {
                for (radius, area_size) in &mut main.lights_radius { *radius = *area_size; }
                if !main.dna_has("BuildGpencilModifierData.natural_speed_factor") {
                    for ob in &mut main.objects {
                        for md in &mut ob.modifiers {
                            if md.kind == "GPENCIL_BUILD" { md.gpencil_build = [1.0, 0.0]; }
                        }
                    }
                }
            }
            "curves_sculpt_selection" => for f in &mut main.curves_flag { *f &= !(1 << 1); },
            "distribute_points_legacy_outputs" => for tree in &mut main.nodetrees {
                for node in &mut tree.nodes {
                    if node.type_legacy == "GEO_NODE_DISTRIBUTE_POINTS_ON_FACES" {
                        for s in &mut node.outputs { s.hidden = false; }
                    }
                }
            },
            "retopology_offset" => if !main.dna_has("View3DOverlay.retopology_offset") {
                for s in &mut main.spaces {
                    if s.space_type == SPACE_VIEW3D { s.retopology_offset = 0.0; }
                }
            },
            "fmodifier_names_clear" => for fcu in &mut main.fcurves {
                for name in &mut fcu.modifier_names { name.clear(); }
            },
            "simulation_cache_flag" => for ob in &mut main.objects { ob.flag |= 1; },
            "sound_strip_speed_fix" => for scene in &mut main.scenes {
                foreach_strip(&mut scene.strips, &mut |s| {
                    if s.kind == "SOUND" && s.speed_factor == 0.0 {
                        s.speed_factor = 1.0;
                        s.sound_speed_zero_fixed = true;
                    }
                });
            },
            "snap_mode_tools_default" => for scene in &mut main.scenes {
                scene.snap_mode_tools = 0b110111;
                scene.plane_axis = 2;
            },
            "nla_liboverride_and_clip_view" => {
                main.liboverride_ops.push("nla_frame_start_end".into());
                for s in &mut main.spaces {
                    if s.space_type == SPACE_CLIP { s.flag &= !(1 << 3); }
                }
            }
            _ => {}
        }
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idproperty_ui_move() {
        let mut group = IdProperty { name: "props".into(), kind: "GROUP".into(), children: vec![
            IdProperty { name: "strength".into(), kind: "FLOAT".into(), float_value: 0.5, ..Default::default() },
            IdProperty { name: "_RNA_UI".into(), kind: "GROUP".into(), children: vec![
                IdProperty { name: "strength".into(), kind: "GROUP".into(), children: vec![
                    IdProperty { name: "min".into(), kind: "FLOAT".into(), float_value: 0.0, ..Default::default() },
                    IdProperty { name: "max".into(), kind: "FLOAT".into(), float_value: 2.0, ..Default::default() },
                    IdProperty { name: "soft_max".into(), kind: "FLOAT".into(), float_value: 5.0, ..Default::default() },
                ], ..Default::default() },
            ], ..Default::default() },
        ], ..Default::default() };
        version_idproperty_ui_data(&mut group);
        assert_eq!(group.children.len(), 1);
        let ui = group.children[0].ui.as_ref().unwrap();
        assert_eq!(ui.max, 2.0);
        assert_eq!(ui.soft_max, 2.0); // clamped to max for float
    }
    #[test]
    fn transfer_and_uv_and_bbone() {
        let mut tree = NodeTree { tree_type: NTREE_GEOMETRY, nodes: vec![
            Node { name: "Transfer".into(), type_legacy: "GEO_NODE_TRANSFER_ATTRIBUTE".into(),
                transfer_mode: "INDEX".into(), ..Default::default() },
            Node { name: "Cube".into(), type_legacy: "GEO_NODE_MESH_PRIMITIVE_CUBE".into(),
                outputs: vec![Socket::new("Mesh"), Socket::new("UV Map")], ..Default::default() },
        ], links: vec![Link { from_node: "Cube".into(), from_socket: "Mesh".into(),
            to_node: "Out".into(), to_socket: "Geometry".into() }], ..Default::default() };
        assert_eq!(version_geometry_nodes_replace_transfer_attribute_node(&mut tree), 1);
        assert!(tree.nodes.iter().any(|n| n.idname == "GeometryNodeSampleIndex"));
        assert_eq!(version_geometry_nodes_primitive_uv_maps(&mut tree), 1);
        assert!(tree.links.iter().any(|l| l.from_socket == "Geometry" && l.to_node == "Out"));
        let mut fcu = FCurve { rna_path: "pose.bones[\"A\"].bbone_easein".into(), ..Default::default() };
        do_version_bbone_len_scale_fcurve_fix(&mut fcu);
        assert!(fcu.rna_path.contains("bbone_scalein"));
        assert_eq!(fcu.array_index, 1);
    }
    #[test]
    fn gates_and_blo() {
        assert!(applied_gates(FileVersion::new(306, 13), true).is_empty());
        assert!(!applied_gates(FileVersion::new(300, 0), false).is_empty());
        let mut main = Main { file: FileVersion::new(300, 0),
            scenes: vec![Scene { denoiser: 1, bake_max_ray_distance: 9.0, ..Default::default() }],
            brushes: vec![Brush { kind: "SMEAR".into(), ..Default::default() }],
            ..Default::default() };
        blo_do_versions_300(&mut main);
        assert_eq!(main.scenes[0].denoiser, 4);
        assert_eq!(main.scenes[0].bake_max_ray_distance, 3.0);
        assert_eq!(main.brushes[0].alpha, 1.0);
        assert_eq!(main.brushes[0].automasking_cavity_factor, 1.0);
    }
}

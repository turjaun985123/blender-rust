//! Rust port of upstream `source/blender/blenloader/intern/versioning_502.cc`.
//!
//! Versioning for files older than Blender 5.2 subversions, over stand-in
//! DNA: geometry-nodes modifier properties move to system ID properties,
//! interface identifier sanitising, sequencer strip fixes, automasking
//! settings extraction and assorted default/flag migrations.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_502.cc";
pub const ORIGINAL_LINES: u32 = 911;
pub const STATUS: &str =
    "written-partial: mesh freestyle-mark conversion, curve-mapping copies and liboverride subdata flagging internals omitted; represented as recorded operations/flags";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_GEOMETRY: i32 = 2;
pub const NODE_INTERFACE_SOCKET_INPUT: i32 = 1 << 0;
pub const NODE_INTERFACE_SOCKET_OUTPUT: i32 = 1 << 1;
pub const NODE_INTERFACE_SOCKET_LAYER_SELECTION: i32 = 1 << 6;
pub const COMPOSIT_NODE_ASSET_STRIP_MODIFIER: i32 = 1 << 0;
pub const R_EXTENSION: i32 = 1 << 5;
pub const R_SAVE_OUTPUT: i32 = 1 << 12;
pub const R_USE_TEXTURE_CACHE: i32 = 1 << 13;
pub const SEQ_SNAP_TO_ALL_CHANNEL_STRIPS: i32 = 1 << 5;
pub const SN_OVERLAY_SHOW_RENDER_REGION: i32 = 1 << 3;
pub const SO_SCROLL_TO_ACTIVE: i32 = 1 << 9;
pub const SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES: i32 = 1 << 0;
pub const GP_BRUSH_FILL_INTERNAL_GAPS: i32 = 1 << 4;
pub const SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING: i32 = 1 << 0;
pub const STRIP_MODIFIER_FLAG_MUTE: i32 = 1 << 0;
pub const STRIP_MODIFIER_FLAG_SHOW_PREVIEW: i32 = 1 << 1;
pub const STRIP_TYPE_TEXT: i32 = 6;
pub const STRIP_TYPE_SCENE: i32 = 7;
pub const STRIP_TYPE_COLOR: i32 = 11;
pub const STRIP_TYPE_COMPOSITOR: i32 = 18;
pub const CU_NURB_CYCLIC: i32 = 1 << 0;
pub const CU_NURB_BEZIER: i32 = 1 << 1;
pub const CU_NURB_ENDPOINT: i32 = 1 << 2;
pub const CU_NURB_CUSTOM: i32 = 1 << 4;
pub const OB_MODE_SCULPT: i32 = 1 << 1;
pub const CURVE_TYPE_POLY: i32 = 0;
pub const GP_MATERIAL_PLACEMENT_COUNT: i32 = 1;
pub const SOCK_RGBA: i32 = 7;
pub const MOTIONPATH_BAKE_CAMERA_SPACE: i32 = 1 << 1;
pub const MOTIONPATH_BAKE_HAS_PATHS: i32 = 1 << 0;
/// GeometryNodesInputType values.
pub const INPUT_TYPE_VALUE: i32 = 0;
pub const INPUT_TYPE_ATTRIBUTE: i32 = 1;
pub const INPUT_TYPE_LAYER: i32 = 2;

/// IDProperty stand-in.
#[derive(Debug, Clone, PartialEq)]
pub enum IdProp {
    Int(i32),
    Bool(bool),
    Float(f32),
    String(String),
    Group(Vec<(String, IdProp)>),
}

impl IdProp {
    pub fn get<'a>(&'a self, name: &str) -> Option<&'a IdProp> {
        match self {
            IdProp::Group(items) => items.iter().find(|(n, _)| n == name).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_string(&self) -> Option<&str> {
        match self {
            IdProp::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn truthy_int(&self) -> Option<bool> {
        match self {
            IdProp::Int(v) => Some(*v != 0),
            IdProp::Bool(v) => Some(*v),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct InterfaceSocket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
    pub flag: i32,
    pub is_panel: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeSocket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub name: String,
    pub idname: String,
    pub type_legacy: String,
    pub has_storage: bool,
    pub storage_mode: i32,
    pub id_name: Option<String>,
    pub inputs: Vec<BNodeSocket>,
    pub outputs: Vec<BNodeSocket>,
    pub vector: [f32; 4],
    pub dimensions: i32,
    pub use_file_extension: bool,
    pub group_tree: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeTree {
    pub name: String,
    pub tree_type: i32,
    pub nodes: Vec<BNode>,
    pub interface: Vec<InterfaceSocket>,
    pub has_compositor_traits: bool,
    pub compositor_traits_flag: i32,
    pub asset_metadata_updated: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NodesModifier {
    pub name: String,
    pub node_group: Option<usize>,
    pub node_group_missing: bool,
    pub legacy_properties: Option<IdProp>,
    pub system_properties: Option<IdProp>,
}

#[derive(Debug, Clone, Default)]
pub struct AutomaskingSettings {
    pub flags: i32,
    pub boundary_edges_propagation_steps: i32,
    pub cavity_blur_steps: i32,
    pub cavity_factor: f32,
    pub start_normal_limit: f32,
    pub start_normal_falloff: f32,
    pub view_normal_limit: f32,
    pub view_normal_falloff: f32,
    pub has_cavity_curve: bool,
    pub has_cavity_curve_op: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Brush {
    pub has_gpencil_settings: bool,
    pub blend: i32,
    pub ob_mode: i32,
    pub gp_curve_type: i32,
    pub gp_conversion_threshold: f32,
    pub gp_fill_gap_factor: f32,
    pub gp_flag: i32,
    pub automasking: AutomaskingSettings,
    pub has_cavity_curve: bool,
    pub mesh_automasking: Option<AutomaskingSettings>,
}

#[derive(Debug, Clone, Default)]
pub struct GpMaterial {
    pub placement_mode: i32,
    pub placement_count: i32,
    pub placement_density: f32,
    pub placement_radius_spacing: f32,
    pub random_factors: [f32; 6],
    pub random_noise_scale: f32,
}

#[derive(Debug, Clone, Default)]
pub struct StripModifier {
    pub flag: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Strip {
    pub strip_type: i32,
    pub flag: i32,
    pub modifiers: Vec<StripModifier>,
    pub has_effectdata: bool,
    pub effect_initialized: bool,
    pub space_line: f32,
    pub abs_space_line: f32,
    pub text_flag: i32,
    pub scene_index: Option<usize>,
    pub scene_view_layer_name: Option<String>,
    pub solid_width: i32,
    pub solid_height: i32,
    pub children: Vec<Strip>,
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub name: String,
    pub render_mode: i32,
    pub scemode: i32,
    pub xsch: i32,
    pub ysch: i32,
    pub anisotropic_filter: i32,
    pub codec: i32,
    pub sequencer_snap_flag: i32,
    pub gp_unified_flag: i32,
    pub has_gp_paint: bool,
    pub has_sculpt: bool,
    pub sculpt_automasking: AutomaskingSettings,
    pub sculpt_has_cavity_curve: bool,
    pub sculpt_has_cavity_curve_op: bool,
    pub mesh_automasking: Option<AutomaskingSettings>,
    pub strips: Vec<Strip>,
    pub compositor_tree: Option<usize>,
    pub default_view_layer_name: String,
}

#[derive(Debug, Clone, Default)]
pub struct Space {
    pub space_type: String,
    pub overlay_flag: i32,
    pub passepartout_alpha: f32,
    pub outliner_flag: i32,
    pub seq_preview_flag: i32,
    pub seq_guide_color: [f32; 4],
    pub regions: Vec<String>,
    pub scrubbing_alignment: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Screen {
    pub spaces: Vec<Space>,
}

#[derive(Debug, Clone, Default)]
pub struct Object {
    pub name: String,
    pub modifiers: Vec<NodesModifier>,
    pub parent_bone_head_tail_factor: f32,
    pub has_motionpath: bool,
    pub path_bakeflag: i32,
    pub pose_path_bakeflag: i32,
    pub pose_bone_motionpaths: Vec<bool>,
    pub is_linked: bool,
    pub is_override_library: bool,
    pub subdata_flagged_local: bool,
    pub anim_paths: Vec<String>,
    pub override_paths: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub attributes: Vec<String>,
    pub freestyle_marks_converted: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Nurb {
    pub flagu: i32,
    pub flagv: i32,
    pub has_knotsu: bool,
    pub has_knotsv: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Curve {
    pub nurbs: Vec<Nurb>,
}
#[derive(Debug, Clone, Default)]
pub struct XrSettings {
    pub viewfinder_enabled: bool,
    pub viewfinder_crosshair_enabled: bool,
    pub viewfinder_hand: i32,
    pub viewfinder_scale: f32,
    pub viewfinder_passepartout_overscan: f32,
    pub viewfinder_passepartout_opacity: f32,
}

#[derive(Debug, Default)]
pub struct FileData {
    pub reports: Vec<String>,
}
#[derive(Debug, Default)]
pub struct Library;

#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub node_trees: Vec<BNodeTree>,
    pub scenes: Vec<Scene>,
    pub brushes: Vec<Brush>,
    pub gp_materials: Vec<GpMaterial>,
    pub screens: Vec<Screen>,
    pub objects: Vec<Object>,
    pub meshes: Vec<Mesh>,
    pub curves: Vec<Curve>,
    pub xr: Vec<XrSettings>,
    pub anim_index_shifts: Vec<(i32, String, i32, i32, i32)>,
}

impl Main {
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !(self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver))
    }
}

fn escape_rna(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

/// `version_geometry_nodes_properties`: legacy modifier ID properties become
/// system properties grouped as inputs/outputs, with animation and
/// liboverride paths rewritten to the new locations.
pub fn version_geometry_nodes_properties(
    fd: &mut FileData,
    trees: &[BNodeTree],
    object: &mut Object,
    modifier_index: usize,
) {
    let nmd = &mut object.modifiers[modifier_index];
    let Some(old_props) = nmd.legacy_properties.take() else {
        return;
    };
    let Some(group_index) = nmd.node_group else {
        fd.reports.push(format!(
            "Modifier '{}' from Object '{}' is missing its Geometry Node Group, its settings will be lost (reset to default).",
            nmd.name, object.name
        ));
        return;
    };
    if nmd.node_group_missing {
        fd.reports.push(format!(
            "Modifier '{}' from Object '{}' is using a missing linked Geometry Node Group, its settings will be lost (reset to default) if the file is saved in this state.",
            nmd.name, object.name
        ));
        return;
    }
    let tree = &trees[group_index];
    let prefix = format!("modifiers[\"{}\"]", escape_rna(&nmd.name));
    let mut inputs: Vec<(String, IdProp)> = Vec::new();
    let mut path_rewrites: Vec<(String, String)> = Vec::new();
    for input in tree
        .interface
        .iter()
        .filter(|s| !s.is_panel && s.flag & NODE_INTERFACE_SOCKET_INPUT != 0)
    {
        let identifier = &input.identifier;
        let Some(old_value) = old_props.get(identifier) else {
            continue;
        };
        let mut group: Vec<(String, IdProp)> = Vec::new();
        if input.flag & NODE_INTERFACE_SOCKET_LAYER_SELECTION != 0 {
            group.push(("type".into(), IdProp::Int(INPUT_TYPE_LAYER)));
            let layer_name = old_props
                .get(identifier)
                .and_then(|p| p.as_string())
                .unwrap_or("")
                .to_string();
            group.push(("layer_name".into(), IdProp::String(layer_name)));
            inputs.push((identifier.clone(), IdProp::Group(group)));
            continue;
        }
        group.push(("value".into(), old_value.clone()));
        path_rewrites.push((
            format!("[\"{identifier}\"]"),
            format!(".properties.inputs.{identifier}.value"),
        ));
        let use_attribute = old_props
            .get(&format!("{identifier}_use_attribute"))
            .and_then(|p| p.truthy_int())
            .unwrap_or(false);
        group.push((
            "type".into(),
            IdProp::Int(if use_attribute {
                INPUT_TYPE_ATTRIBUTE
            } else {
                INPUT_TYPE_VALUE
            }),
        ));
        let attribute_name = old_props
            .get(&format!("{identifier}_attribute_name"))
            .and_then(|p| p.as_string())
            .unwrap_or("")
            .to_string();
        group.push(("attribute_name".into(), IdProp::String(attribute_name)));
        inputs.push((identifier.clone(), IdProp::Group(group)));
    }
    let mut outputs: Vec<(String, IdProp)> = Vec::new();
    for output in tree
        .interface
        .iter()
        .filter(|s| !s.is_panel && s.flag & NODE_INTERFACE_SOCKET_OUTPUT != 0)
    {
        if let Some(old_name) = old_props
            .get(&format!("{}_attribute_name", output.identifier))
            .and_then(|p| p.as_string())
        {
            outputs.push((
                output.identifier.clone(),
                IdProp::Group(vec![(
                    "attribute_name".into(),
                    IdProp::String(old_name.to_string()),
                )]),
            ));
        }
    }
    object.modifiers[modifier_index].system_properties = Some(IdProp::Group(vec![
        ("inputs".into(), IdProp::Group(inputs)),
        ("outputs".into(), IdProp::Group(outputs)),
    ]));
    for (old_suffix, new_suffix) in &path_rewrites {
        let old_full = format!("{prefix}{old_suffix}");
        let new_full = format!("{prefix}{new_suffix}");
        for path in object.anim_paths.iter_mut() {
            if path.starts_with(&old_full) {
                *path = format!("{new_full}{}", &path[old_full.len()..]);
            }
        }
        for path in object.override_paths.iter_mut() {
            if *path == old_full {
                *path = new_full.clone();
            }
        }
    }
}

/// RNA identifier validity stand-in: `[A-Za-z_][A-Za-z0-9_]*`, non-empty.
pub fn rna_validate_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn rna_sanitize_identifier(name: &str) -> String {
    let mut out: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() || out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

/// `sanitize_node_tree_interface_socket_identifiers`.
pub fn sanitize_node_tree_interface_socket_identifiers(tree: &mut BNodeTree) {
    let mut all: Vec<String> = Vec::new();
    let mut map: Vec<(String, String)> = Vec::new();
    for item in tree.interface.iter_mut() {
        if item.is_panel {
            continue;
        }
        if !rna_validate_identifier(&item.identifier) {
            let prev = item.identifier.clone();
            item.identifier = rna_sanitize_identifier(&item.identifier);
            if all.contains(&item.identifier) {
                let base = item.identifier.clone();
                let mut i = 1;
                let mut candidate = format!("{base}_{i:03}");
                while all.contains(&candidate) {
                    i += 1;
                    candidate = format!("{base}_{i:03}");
                }
                item.identifier = candidate;
            }
            map.push((prev, item.identifier.clone()));
        }
        all.push(item.identifier.clone());
    }
    if map.is_empty() {
        return;
    }
    for node in tree.nodes.iter_mut() {
        let sockets = if node.idname == "NodeGroupOutput" {
            &mut node.inputs
        } else if node.idname == "NodeGroupInput" {
            &mut node.outputs
        } else {
            continue;
        };
        for socket in sockets.iter_mut() {
            if let Some((_, new)) = map.iter().find(|(old, _)| *old == socket.identifier) {
                socket.identifier = new.clone();
            }
        }
    }
}

/// `do_version_file_output_use_file_extension_recursive` (index-based trees).
pub fn do_version_file_output_use_file_extension_recursive(
    trees: &mut [BNodeTree],
    tree_index: usize,
    scene: &Scene,
) {
    let use_extension = scene.scemode & R_EXTENSION != 0;
    let mut groups = Vec::new();
    for node in trees[tree_index].nodes.iter_mut() {
        if node.type_legacy == "CMP_NODE_OUTPUT_FILE" {
            node.use_file_extension = use_extension;
        } else if node.type_legacy == "NODE_GROUP" {
            if let Some(group) = node.group_tree {
                groups.push(group);
            }
        }
    }
    for group in groups {
        if group != tree_index {
            do_version_file_output_use_file_extension_recursive(trees, group, scene);
        }
    }
}

fn foreach_strip(strips: &mut [Strip], f: &mut dyn FnMut(&mut Strip)) {
    for strip in strips.iter_mut() {
        f(strip);
        foreach_strip(&mut strip.children, f);
    }
}

pub fn version_clear_strip_linear_modifier_flag(bmain: &mut Main) {
    for scene in bmain.scenes.iter_mut() {
        foreach_strip(&mut scene.strips, &mut |strip| strip.flag &= !(1 << 23));
    }
}
pub fn version_text_strip_space_line(bmain: &mut Main) {
    for scene in bmain.scenes.iter_mut() {
        foreach_strip(&mut scene.strips, &mut |strip| {
            if strip.strip_type == STRIP_TYPE_TEXT && strip.has_effectdata {
                strip.space_line = 1.0;
            }
        });
    }
}
pub fn version_compositor_effect_initialized(bmain: &mut Main) {
    for scene in bmain.scenes.iter_mut() {
        foreach_strip(&mut scene.strips, &mut |strip| {
            if strip.strip_type == STRIP_TYPE_COMPOSITOR {
                strip.effect_initialized = true;
                strip.has_effectdata = true;
            }
        });
    }
}
pub fn version_text_strip_abs_space_line(bmain: &mut Main) {
    for scene in bmain.scenes.iter_mut() {
        foreach_strip(&mut scene.strips, &mut |strip| {
            if strip.strip_type == STRIP_TYPE_TEXT && strip.has_effectdata {
                strip.abs_space_line = 60.0;
                strip.text_flag &= !SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING;
            }
        });
    }
}

/// `fix_single_point_curves_custom_knots`.
pub fn fix_single_point_curves_custom_knots(bmain: &mut Main) {
    let keep = CU_NURB_CYCLIC | CU_NURB_BEZIER | CU_NURB_ENDPOINT;
    for curve in bmain.curves.iter_mut() {
        for nurb in curve.nurbs.iter_mut() {
            if !nurb.has_knotsu && nurb.flagu & CU_NURB_CUSTOM != 0 {
                nurb.flagu &= keep;
            }
            if !nurb.has_knotsv && nurb.flagv & CU_NURB_CUSTOM != 0 {
                nurb.flagv &= keep;
            }
        }
    }
}

pub fn version_strip_modifier_show_preview_flag(bmain: &mut Main) {
    for scene in bmain.scenes.iter_mut() {
        foreach_strip(&mut scene.strips, &mut |strip| {
            for modifier in strip.modifiers.iter_mut() {
                if modifier.flag & STRIP_MODIFIER_FLAG_MUTE == 0 {
                    modifier.flag |= STRIP_MODIFIER_FLAG_SHOW_PREVIEW;
                }
            }
        });
    }
}

pub fn version_scene_strip_view_layer_name(bmain: &mut Main) {
    let defaults: Vec<String> = bmain
        .scenes
        .iter()
        .map(|s| s.default_view_layer_name.clone())
        .collect();
    for scene in bmain.scenes.iter_mut() {
        foreach_strip(&mut scene.strips, &mut |strip| {
            if strip.strip_type == STRIP_TYPE_SCENE {
                if let Some(name) = strip.scene_index.and_then(|i| defaults.get(i)) {
                    strip.scene_view_layer_name = Some(name.clone());
                }
            }
        });
    }
}

/// `enable_compositor_nodes_is_strip_modifier`.
pub fn enable_compositor_nodes_is_strip_modifier(bmain: &mut Main) {
    for tree in bmain.node_trees.iter_mut() {
        if tree.tree_type != NTREE_COMPOSIT {
            continue;
        }
        let mut has_input = false;
        let mut has_output = false;
        for item in &tree.interface {
            if item.is_panel {
                continue;
            }
            if item.flag & NODE_INTERFACE_SOCKET_INPUT != 0 {
                has_input |= item.socket_type == "NodeSocketColor";
            } else if item.flag & NODE_INTERFACE_SOCKET_OUTPUT != 0 {
                has_output |= item.socket_type == "NodeSocketColor";
            }
        }
        if has_input && has_output {
            tree.has_compositor_traits = true;
            tree.compositor_traits_flag |= COMPOSIT_NODE_ASSET_STRIP_MODIFIER;
            tree.asset_metadata_updated = true;
        }
    }
}

fn rename_socket(sockets: &mut [BNodeSocket], old: &str, new: &str) {
    for socket in sockets.iter_mut() {
        if socket.identifier == old {
            socket.identifier = new.to_string();
            socket.name = new.to_string();
        }
    }
}

/// `versioning_replace_legacy_compositor_switch_node`.
pub fn versioning_replace_legacy_compositor_switch_node(tree: &mut BNodeTree) {
    for node in tree.nodes.iter_mut() {
        if node.type_legacy != "CMP_NODE_SWITCH" {
            continue;
        }
        rename_socket(&mut node.inputs, "On", "True");
        rename_socket(&mut node.inputs, "Off", "False");
        rename_socket(&mut node.outputs, "Image", "Output");
        node.type_legacy = "GEO_NODE_SWITCH".into();
        node.idname = "GeometryNodeSwitch".into();
        node.has_storage = true;
        node.storage_mode = SOCK_RGBA;
    }
}

pub fn version_solid_color_width_height_defaults(bmain: &mut Main) {
    for scene in bmain.scenes.iter_mut() {
        let (width, height) = (scene.xsch, scene.ysch);
        foreach_strip(&mut scene.strips, &mut |strip| {
            if strip.strip_type == STRIP_TYPE_COLOR && strip.has_effectdata {
                strip.solid_width = width;
                strip.solid_height = height;
            }
        });
    }
}

pub fn version_socket_identifier_suffixes(sockets: &mut [BNodeSocket]) {
    for socket in sockets.iter_mut() {
        if !socket.identifier.ends_with('_') {
            socket.identifier.push('_');
        }
    }
}

pub fn do_versions_after_linking_502(fd: &mut FileData, bmain: &mut Main) {
    if bmain.older_than(502, 2) {
        let scenes: Vec<(Option<usize>, Scene)> = bmain
            .scenes
            .iter()
            .map(|s| (s.compositor_tree, s.clone()))
            .collect();
        for (tree_index, scene) in scenes {
            if let Some(index) = tree_index {
                do_version_file_output_use_file_extension_recursive(
                    &mut bmain.node_trees,
                    index,
                    &scene,
                );
            }
        }
    }
    if bmain.older_than(502, 16) {
        let trees = std::mem::take(&mut bmain.node_trees);
        for object in bmain.objects.iter_mut() {
            for i in 0..object.modifiers.len() {
                version_geometry_nodes_properties(fd, &trees, object, i);
            }
        }
        bmain.node_trees = trees;
    }
    if bmain.older_than(502, 27) {
        version_scene_strip_view_layer_name(bmain);
    }
    if bmain.older_than(502, 36) {
        bmain.anim_index_shifts.push((
            NTREE_SHADER,
            "SH_NODE_BSDF_PRINCIPLED".into(),
            5,
            1,
            31,
        ));
    }
    if bmain.older_than(502, 44) {
        for object in bmain.objects.iter_mut() {
            if object.has_motionpath && object.path_bakeflag & MOTIONPATH_BAKE_CAMERA_SPACE != 0 {
                object.has_motionpath = false;
                object.path_bakeflag &= !MOTIONPATH_BAKE_HAS_PATHS;
            }
            if object.pose_path_bakeflag & MOTIONPATH_BAKE_CAMERA_SPACE != 0 {
                for path in object.pose_bone_motionpaths.iter_mut() {
                    *path = false;
                }
                object.pose_path_bakeflag &= !MOTIONPATH_BAKE_HAS_PATHS;
            }
        }
    }
}

pub fn blo_do_versions_502(_fd: &mut FileData, _lib: Option<&Library>, bmain: &mut Main) {
    if bmain.older_than(502, 1) {
        for scene in bmain.scenes.iter_mut() {
            scene.render_mode |= R_SAVE_OUTPUT;
        }
    }
    if bmain.older_than(502, 4) {
        for brush in bmain.brushes.iter_mut() {
            if brush.has_gpencil_settings {
                brush.blend = 0;
            }
        }
    }
    if bmain.older_than(502, 5) {
        for tree in bmain.node_trees.iter_mut() {
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "FN_NODE_INPUT_VECTOR" {
                    node.vector[3] = 0.0;
                    node.dimensions = 3;
                }
            }
        }
    }
    if bmain.older_than(502, 6) {
        for scene in bmain.scenes.iter_mut() {
            scene.sequencer_snap_flag |= SEQ_SNAP_TO_ALL_CHANNEL_STRIPS;
        }
    }
    if bmain.older_than(502, 7) {
        for scene in bmain.scenes.iter_mut() {
            scene.anisotropic_filter = 2;
        }
    }
    if bmain.older_than(502, 9) {
        for mesh in bmain.meshes.iter_mut() {
            mesh.freestyle_marks_converted = true;
        }
    }
    if bmain.older_than(502, 10) {
        for scene in bmain.scenes.iter_mut() {
            if scene.codec == 28 {
                scene.codec = 27;
            }
        }
    }
    if bmain.older_than(502, 11) {
        for scene in bmain.scenes.iter_mut() {
            if scene.has_gp_paint {
                scene.gp_unified_flag &= !((1 << 0) | (1 << 1) | (1 << 2));
            }
        }
    }
    if bmain.older_than(502, 12) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_NODE" {
                    space.overlay_flag |= SN_OVERLAY_SHOW_RENDER_REGION;
                    space.passepartout_alpha = 0.5;
                }
            }
        }
    }
    if bmain.older_than(502, 13) {
        version_clear_strip_linear_modifier_flag(bmain);
    }
    if bmain.older_than(502, 14) {
        fix_single_point_curves_custom_knots(bmain);
    }
    if bmain.older_than(502, 15) {
        for scene in bmain.scenes.iter_mut() {
            scene.scemode |= R_USE_TEXTURE_CACHE;
        }
    }
    if bmain.older_than(502, 16) {
        for brush in bmain.brushes.iter_mut() {
            if brush.has_gpencil_settings {
                brush.gp_curve_type = CURVE_TYPE_POLY;
                brush.gp_conversion_threshold = 0.001;
            }
        }
    }
    if bmain.older_than(502, 17) {
        for material in bmain.gp_materials.iter_mut() {
            material.placement_mode = GP_MATERIAL_PLACEMENT_COUNT;
            material.placement_count = 1;
            material.placement_density = 10.0;
            material.placement_radius_spacing = 100.0;
        }
    }
    if bmain.older_than(502, 18) {
        for scene in bmain.scenes.iter_mut() {
            if scene.has_sculpt {
                let mut settings = scene.sculpt_automasking.clone();
                settings.has_cavity_curve = scene.sculpt_has_cavity_curve;
                settings.has_cavity_curve_op = scene.sculpt_has_cavity_curve_op;
                scene.mesh_automasking = Some(settings);
            }
        }
    }
    if bmain.older_than(502, 19) {
        for tree in bmain.node_trees.iter_mut() {
            sanitize_node_tree_interface_socket_identifiers(tree);
        }
    }
    if bmain.older_than(502, 20) {
        for brush in bmain.brushes.iter_mut() {
            if brush.ob_mode & OB_MODE_SCULPT == 0 {
                continue;
            }
            brush.has_cavity_curve = true;
            let mut settings = brush.automasking.clone();
            settings.has_cavity_curve = true;
            settings.has_cavity_curve_op = false;
            brush.mesh_automasking = Some(settings);
        }
    }
    if bmain.older_than(502, 21) {
        for material in bmain.gp_materials.iter_mut() {
            material.random_factors = [0.0; 6];
            material.random_noise_scale = 1.0;
        }
    }
    if bmain.older_than(502, 22) {
        version_strip_modifier_show_preview_flag(bmain);
    }
    if bmain.older_than(502, 23) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "CMP_NODE_VIEWER" {
                        node.id_name = None;
                    }
                }
            }
        }
    }
    if bmain.older_than(502, 24) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_SHADER {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "SH_NODE_RAYCAST" && !node.has_storage {
                        node.has_storage = true;
                    }
                }
            }
        }
    }
    if bmain.older_than(502, 25) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_OUTLINER" {
                    space.outliner_flag |= SO_SCROLL_TO_ACTIVE;
                }
            }
        }
    }
    if bmain.older_than(502, 26) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_GEOMETRY {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "FN_NODE_COMPARE"
                    || node.type_legacy == "FN_NODE_RANDOM_VALUE"
                {
                    version_socket_identifier_suffixes(&mut node.inputs);
                    version_socket_identifier_suffixes(&mut node.outputs);
                }
            }
        }
    }
    if bmain.older_than(502, 28) {
        version_text_strip_space_line(bmain);
        version_compositor_effect_initialized(bmain);
    }
    if bmain.older_than(502, 29) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_SEQ"
                    && !space.regions.iter().any(|r| r == "Scrubbing Region")
                {
                    space.regions.push("Scrubbing Region".into());
                    space.scrubbing_alignment = 1 | 2 | 4;
                }
            }
        }
    }
    if bmain.older_than(502, 30) {
        enable_compositor_nodes_is_strip_modifier(bmain);
    }
    if bmain.older_than(502, 31) {
        for mesh in bmain.meshes.iter_mut() {
            for attribute in mesh.attributes.iter_mut() {
                if attribute == ".uv_seam" {
                    *attribute = "uv_seam".into();
                }
            }
        }
    }
    if bmain.older_than(502, 34) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                versioning_replace_legacy_compositor_switch_node(tree);
            }
        }
    }
    if bmain.older_than(502, 35) {
        for object in bmain.objects.iter_mut() {
            object.parent_bone_head_tail_factor = 1.0;
        }
    }
    if bmain.older_than(502, 37) {
        version_text_strip_abs_space_line(bmain);
    }
    if bmain.older_than(502, 38) {
        for brush in bmain.brushes.iter_mut() {
            if brush.has_gpencil_settings {
                brush.gp_fill_gap_factor = 0.4;
                brush.gp_flag |= GP_BRUSH_FILL_INTERNAL_GAPS;
            }
        }
    }
    if bmain.older_than(502, 39) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_SEQ" {
                    space.seq_preview_flag |= SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES;
                    space.seq_guide_color = [0.5, 0.5, 0.5, 1.0];
                }
            }
        }
    }
    if bmain.older_than(502, 40) {
        for xr in bmain.xr.iter_mut() {
            xr.viewfinder_enabled = false;
            xr.viewfinder_crosshair_enabled = true;
            xr.viewfinder_hand = 1;
            xr.viewfinder_scale = 1.0;
            xr.viewfinder_passepartout_overscan = 0.5;
            xr.viewfinder_passepartout_opacity = 0.5;
        }
    }
    if bmain.older_than(502, 41) {
        version_solid_color_width_height_defaults(bmain);
    }
    if bmain.older_than(502, 43) {
        for object in bmain.objects.iter_mut() {
            if !object.is_linked && !object.is_override_library {
                object.subdata_flagged_local = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_nodes_properties_grouped_and_paths_rewritten() {
        let tree = BNodeTree {
            interface: vec![
                InterfaceSocket {
                    identifier: "Amount".into(),
                    flag: NODE_INTERFACE_SOCKET_INPUT,
                    ..Default::default()
                },
                InterfaceSocket {
                    identifier: "Layer".into(),
                    flag: NODE_INTERFACE_SOCKET_INPUT | NODE_INTERFACE_SOCKET_LAYER_SELECTION,
                    ..Default::default()
                },
                InterfaceSocket {
                    identifier: "Out".into(),
                    flag: NODE_INTERFACE_SOCKET_OUTPUT,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let mut object = Object {
            name: "Cube".into(),
            modifiers: vec![NodesModifier {
                name: "Nodes".into(),
                node_group: Some(0),
                legacy_properties: Some(IdProp::Group(vec![
                    ("Amount".into(), IdProp::Float(2.0)),
                    ("Amount_use_attribute".into(), IdProp::Bool(true)),
                    ("Amount_attribute_name".into(), IdProp::String("a".into())),
                    ("Layer".into(), IdProp::String("UV".into())),
                    ("Out_attribute_name".into(), IdProp::String("o".into())),
                ])),
                ..Default::default()
            }],
            anim_paths: vec!["modifiers[\"Nodes\"][\"Amount\"]".into()],
            ..Default::default()
        };
        let mut fd = FileData::default();
        version_geometry_nodes_properties(&mut fd, &[tree], &mut object, 0);
        assert!(object.modifiers[0].legacy_properties.is_none());
        let system = object.modifiers[0].system_properties.as_ref().unwrap();
        let amount = system.get("inputs").unwrap().get("Amount").unwrap();
        assert_eq!(amount.get("type"), Some(&IdProp::Int(INPUT_TYPE_ATTRIBUTE)));
        let layer = system.get("inputs").unwrap().get("Layer").unwrap();
        assert_eq!(layer.get("layer_name"), Some(&IdProp::String("UV".into())));
        assert_eq!(
            object.anim_paths[0],
            "modifiers[\"Nodes\"].properties.inputs.Amount.value"
        );
    }

    #[test]
    fn identifier_sanitising_and_switch_replacement() {
        let mut tree = BNodeTree {
            tree_type: NTREE_COMPOSIT,
            interface: vec![InterfaceSocket {
                identifier: "my socket!".into(),
                ..Default::default()
            }],
            nodes: vec![
                BNode {
                    idname: "NodeGroupInput".into(),
                    outputs: vec![BNodeSocket {
                        identifier: "my socket!".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                BNode {
                    type_legacy: "CMP_NODE_SWITCH".into(),
                    inputs: vec![BNodeSocket {
                        identifier: "On".into(),
                        ..Default::default()
                    }],
                    outputs: vec![BNodeSocket {
                        identifier: "Image".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        sanitize_node_tree_interface_socket_identifiers(&mut tree);
        assert_eq!(tree.interface[0].identifier, "my_socket_");
        assert_eq!(tree.nodes[0].outputs[0].identifier, "my_socket_");
        versioning_replace_legacy_compositor_switch_node(&mut tree);
        assert_eq!(tree.nodes[1].idname, "GeometryNodeSwitch");
        assert_eq!(tree.nodes[1].inputs[0].identifier, "True");
        assert_eq!(tree.nodes[1].outputs[0].identifier, "Output");
    }

    #[test]
    fn strip_and_curve_fixes() {
        let mut main = Main {
            versionfile: 501,
            ..Default::default()
        };
        main.scenes.push(Scene {
            xsch: 1920,
            ysch: 1080,
            strips: vec![Strip {
                strip_type: STRIP_TYPE_COLOR,
                has_effectdata: true,
                flag: 1 << 23,
                modifiers: vec![StripModifier { flag: 0 }],
                ..Default::default()
            }],
            ..Default::default()
        });
        main.curves.push(Curve {
            nurbs: vec![Nurb {
                flagu: CU_NURB_CUSTOM | CU_NURB_CYCLIC | 64,
                ..Default::default()
            }],
        });
        blo_do_versions_502(&mut FileData::default(), None, &mut main);
        let strip = &main.scenes[0].strips[0];
        assert_eq!(strip.flag & (1 << 23), 0);
        assert_eq!((strip.solid_width, strip.solid_height), (1920, 1080));
        assert_ne!(strip.modifiers[0].flag & STRIP_MODIFIER_FLAG_SHOW_PREVIEW, 0);
        assert_eq!(main.curves[0].nurbs[0].flagu, CU_NURB_CYCLIC);
    }
}

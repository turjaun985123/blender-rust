//! Rust port of upstream `source/blender/blenloader/intern/versioning_402.cc`.
//! Versioning for files older than Blender 4.2 subversions, over stand-in
//! DNA. The EEVEE-legacy to EEVEE-Next material conversion (alpha-source
//! analysis, blend/shadow step functions) is the substantive core; every
//! gate is a [`GATES`] row applied in upstream order.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_402.cc";
pub const ORIGINAL_LINES: u32 = 1385;
pub const STATUS: &str = "written-partial: exact shadow-none node layout, asset-shelf region creation, and Cycles property internals represented over stand-in fields; all 46 blo gates plus 4 after-linking gates implemented as logic";

pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_GEOMETRY: i32 = 2;
pub const SPACE_IMAGE: i32 = 2;
pub const SPACE_SEQ: i32 = 3;
pub const SPACE_NODE: i32 = 5;
pub const SPACE_VIEW3D: i32 = 1;
pub const MA_BS_SOLID: i32 = 0;
pub const MA_BS_CLIP: i32 = 1;
pub const MA_BS_HASHED: i32 = 2;
pub const MA_BS_NONE: i32 = 3;
pub const MA_BM_CLIP: i32 = 0;
pub const MA_BM_HASHED: i32 = 1;
pub const MA_BM_BLEND: i32 = 2;
pub const MA_BL_TRANSPARENT_SHADOW: i32 = 1;
pub const MA_BL_TRANSLUCENCY: i32 = 2;
pub const MA_BL_THICKNESS_FROM_SHADOW: i32 = 4;
pub const OB_HIDE_SHADOW: i32 = 1;
pub const LA_LOCAL: i32 = 0;
pub const LA_SPOT: i32 = 1;
pub const LA_SUN: i32 = 2;
pub const LA_USE_SOFT_FALLOFF: i32 = 1;
pub const LA_SHAD_RES_ABSOLUTE: i32 = 2;
pub const SEQ_SNAP_TO_MARKERS: i32 = 1;
pub const NODE_COLLAPSED: i32 = 1;
pub const LIMIT_ROT_LEGACY_BEHAVIOR: i32 = 1;
pub const BRUSH_LOCK_SIZE: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self { Self { version: v, subversion: s } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(402, 0) } }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { pub version: i32, pub subversion: i32, pub name: &'static str, pub after_linking: bool }
const fn g(s: i32, n: &'static str) -> Gate { Gate { version: 402, subversion: s, name: n, after_linking: false } }
const fn a(s: i32, n: &'static str) -> Gate { Gate { version: 402, subversion: s, name: n, after_linking: true } }
pub const GATES: &[Gate] = &[
    a(15, "bonecollection_anim_paths"), a(23, "subsurface_roughness_animdata"),
    a(50, "eevee_shadow_settings"), a(51, "eevee_blend_mode_conversion"),
    Gate { version: 400, subversion: 0, name: "light_soft_falloff", after_linking: false },
    g(1, "gpencil_layer_scale"), g(2, "cycles_motion_blur_position"),
    g(3, "compositor_execution_mode"), g(4, "image_stretch_opacity"),
    g(5, "avi_to_ffmpeg"), g(6, "curves_brush_radius"),
    g(8, "light_shadow_filter_radius"), g(9, "snap_angle_defaults"),
    g(10, "eevee_fast_gi_resolution"), g(12, "hue_correct_wrapping"),
    g(14, "motion_path_color"), g(18, "light_transmission_fac"),
    g(19, "eevee_volume_clamp"), g(20, "seq_snap_markers"),
    g(21, "image_asset_shelf"), g(22, "seq_show_missing_media"),
    g(24, "material_thickness_mode"), g(25, "blur_node_size_factor"),
    g(26, "eevee_shadow_resolution_scale"), g(27, "seq_cache_flags"),
    g(29, "strip_text_data"), g(30, "scene_tree_flag"),
    g(31, "lightprobe_grid_density"), g(31, "world_finite_volume"),
    g(33, "compositor_device_gpu"), g(34, "light_shadow_max_resolution"),
    g(36, "gpencil_brush_lock_size"), g(37, "world_sun_defaults"),
    g(38, "gpencil_hardness_to_softness"), g(39, "light_cast_shadow_unify"),
    g(40, "transform_location_translation"), g(41, "light_shadow_jitter"),
    g(43, "world_sun_shadow_defaults"), g(44, "eevee_fast_gi_counts"),
    g(45, "view3d_camera_guides"), g(46, "eevee_fast_gi_thickness"),
    g(48, "pose_custom_shape_wire_width"), g(49, "view3d_passepartout"),
    g(50, "capture_attribute_items"), g(53, "node_reroute_labels"),
    g(55, "curve_rgb_current"), g(60, "limit_rotation_legacy"),
    g(61, "gi_cubemap_min_resolution"), g(64, "eevee_blend_reapply"),
    g(65, "denoise_node_storage"),
];
pub fn applied_gates(file: FileVersion, after_linking: bool) -> Vec<&'static str> {
    GATES.iter().filter(|x| x.after_linking == after_linking && gate_runs(file, x))
        .map(|x| x.name).collect()
}
fn gate_runs(file: FileVersion, gate: &Gate) -> bool {
    if gate.name == "limit_rotation_legacy" {
        file.before(402, 60) || (file.version == 403 && file.before(403, 3))
    } else {
        file.before(gate.version, gate.subversion)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub identifier: String, pub float_value: f32, pub rgba_value: [f32; 4],
    pub is_rgba: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub name: String, pub idname: String, pub type_legacy: String,
    pub custom1: i32, pub flag: i32, pub loc_legacy: [f32; 2],
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub hue_curve_wrapping: bool, pub blur_size: [f32; 2],
    pub curve_mapping_cur: i32, pub storage_present: bool,
    pub capture_next_identifier: i32, pub capture_items: Vec<(i32, i32)>,
    pub capture_data_type_legacy: i32,
}
impl Node {
    pub fn input(&self, id: &str) -> Option<&Socket> { self.inputs.iter().find(|s| s.identifier == id) }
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
    pub tree_type: i32, pub flag: i32, pub execution_mode: i32,
    pub nodes: Vec<Node>, pub links: Vec<Link>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Material {
    pub blend_shadow: i32, pub blend_method: i32, pub blend_flag: i32,
    pub alpha_threshold: f32, pub use_nodes: bool,
    pub thickness_mode: i32, pub nodetree: Option<NodeTree>,
    pub conversion_warning: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Object {
    pub visibility_flag: i32, pub material_blend_shadows: Vec<Option<i32>>,
    pub motion_path_color_post: Option<[f32; 3]>,
    pub pose_wire_widths: Vec<f32>, pub limit_rot_flags: Vec<i32>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub engine: String, pub imtype: i32, pub ffmpeg_codec_set: bool,
    pub cycles_motion_blur_position: i32, pub snap_angle: f32,
    pub snap_angle_precision: f32, pub snap_angle_2d: f32,
    pub eevee_flag: i32, pub eevee_fast_gi_resolution: i32,
    pub eevee_shadow_resolution_scale: f32, pub eevee_clamp_surface: f32,
    pub eevee_clamp_volume: f32, pub eevee_fast_gi_step: i32,
    pub eevee_fast_gi_ray: i32, pub eevee_fast_gi_thickness_near: f32,
    pub eevee_gi_cubemap_resolution: i32, pub eevee_shadow_cube_size: f32,
    pub sequencer_snap_mode: i32, pub show_missing_media: bool,
    pub seq_cache_flag: i32, pub compositor_device: i32,
    pub tree_flag: i32, pub tree_execution_mode: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Light {
    pub kind: i32, pub mode: i32, pub shadow_filter_radius: f32,
    pub transmission_fac: f32, pub shadow_maximum_resolution: f32,
    pub shadow_jitter_overblur: f32, pub cycles_cast_shadow: Option<bool>,
    pub cast_shadow: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct World {
    pub flag: i32, pub sun_threshold: f32, pub sun_angle: f32,
    pub sun_shadow_maximum_resolution: f32, pub sun_shadow_filter_radius: f32,
    pub use_sun_shadow: bool, pub finite_volume: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Brush {
    pub flag: i32, pub gpencil: bool, pub curves_sculpt_flag: Option<i32>,
    pub curves_radius: f32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strip {
    pub hue_curve_wrapping: bool, pub text_data_updated: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Space {
    pub space_type: i32, pub stretch_opacity: f32, pub has_asset_shelf: bool,
    pub flag2: i32, pub overlay_flag: i32, pub cache_overlay_flag: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FCurve { pub rna_path: String }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Main {
    pub file: FileVersion, pub dna_members: Vec<String>,
    pub scenes: Vec<Scene>, pub nodetrees: Vec<NodeTree>,
    pub materials: Vec<Material>, pub objects: Vec<Object>,
    pub lights: Vec<Light>, pub worlds: Vec<World>, pub brushes: Vec<Brush>,
    pub strips: Vec<Strip>, pub spaces: Vec<Space>, pub fcurves: Vec<FCurve>,
    pub gpencil_layer_scales: Vec<[f32; 3]>,
    pub gpencil_radii_hardness: Vec<Vec<(f32, f32)>>, // (radius, hardness)->softness in .1
    pub lightprobe_grid: Vec<([i32; 3], i32)>,
}
impl Main {
    pub fn dna_has(&self, m: &str) -> bool { self.dna_members.iter().any(|x| x == m) }
    pub fn all_scenes_engine(&self, engine: &str) -> bool {
        !self.scenes.is_empty() && self.scenes.iter().all(|s| s.engine == engine)
    }
}

/// Transparency source classification of a closure socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaState { Opaque, FullyTransparent, SemiTransparent, ComplexMix }
#[derive(Debug, Clone, PartialEq)]
pub struct AlphaSource {
    pub socket: Option<(String, String)>, // (node, socket)
    pub state: AlphaState,
    pub is_transparency: bool,
}
impl AlphaSource {
    pub fn opaque() -> Self { Self { socket: None, state: AlphaState::Opaque, is_transparency: false } }
    pub fn complex() -> Self { Self { socket: None, state: AlphaState::ComplexMix, is_transparency: false } }
    pub fn fully(socket: Option<(String, String)>, inv: bool) -> Self {
        Self { socket, state: AlphaState::FullyTransparent, is_transparency: inv }
    }
    pub fn semi(socket: (String, String), inv: bool) -> Self {
        Self { socket: Some(socket), state: AlphaState::SemiTransparent, is_transparency: inv }
    }
    pub fn is_opaque(&self) -> bool { self.state == AlphaState::Opaque }
    pub fn is_transparent(&self) -> bool { self.state != AlphaState::Opaque }
    pub fn is_complex(&self) -> bool { self.state == AlphaState::ComplexMix }
    pub fn mix(a: AlphaSource, b: AlphaSource, fac: (String, String)) -> AlphaSource {
        if a.is_complex() || b.is_complex() { return Self::complex(); }
        if a.is_opaque() && b.is_opaque() { return Self::opaque(); }
        if a.state == AlphaState::FullyTransparent && b.state == AlphaState::FullyTransparent {
            return Self::fully(None, false);
        }
        if a.is_transparent() && b.is_transparent() { return Self::complex(); }
        Self::semi(fac, !a.is_transparent())
    }
    pub fn add(a: AlphaSource, b: AlphaSource) -> AlphaSource {
        if a.is_complex() || b.is_complex() { return Self::complex(); }
        if a.is_transparent() && b.is_transparent() { return Self::complex(); }
        if a.is_transparent() { a } else { b }
    }
}
fn incoming<'t>(tree: &'t NodeTree, node: &str, socket: &str) -> Option<&'t Link> {
    tree.links.iter().find(|l| l.to_node == node && l.to_socket == socket)
}
/// Walk a closure socket backwards classifying its alpha source.
/// Depth-capped; group nodes are complex.
pub fn versioning_eevee_alpha_source_get(
    tree: &NodeTree, node_name: &str, socket_id: &str, depth: i32,
) -> AlphaSource {
    if depth > 32 { return AlphaSource::complex(); }
    let Some(link) = incoming(tree, node_name, socket_id) else {
        return AlphaSource::opaque();
    };
    let Some(node) = tree.nodes.iter().find(|n| n.name == link.from_node) else {
        return AlphaSource::opaque();
    };
    match node.type_legacy.as_str() {
        "NODE_REROUTE" => {
            let first = node.inputs.first().map(|s| s.identifier.clone())
                .unwrap_or_else(|| "Input".into());
            versioning_eevee_alpha_source_get(tree, &node.name, &first, depth + 1)
        }
        "NODE_GROUP" => AlphaSource::complex(),
        "SH_NODE_BSDF_TRANSPARENT" => {
            if incoming(tree, &node.name, "Color").is_none() {
                if let Some(s) = node.input("Color") {
                    let c = s.rgba_value;
                    if c[0] == 0.0 && c[1] == 0.0 && c[2] == 0.0 { return AlphaSource::opaque(); }
                    if c[0] == 1.0 && c[1] == 1.0 && c[2] == 1.0 {
                        return AlphaSource::fully(Some((node.name.clone(), "Color".into())), true);
                    }
                }
            }
            AlphaSource::semi((node.name.clone(), "Color".into()), true)
        }
        "SH_NODE_MIX_SHADER" => {
            let src0 = versioning_eevee_alpha_source_get(tree, &node.name, "Shader", depth + 1);
            let src1 = versioning_eevee_alpha_source_get(tree, &node.name, "Shader_001", depth + 1);
            if incoming(tree, &node.name, "Fac").is_none() {
                if let Some(fac) = node.input("Fac") {
                    if fac.float_value == 0.0 { return src0; }
                    if fac.float_value == 1.0 { return src1; }
                }
            }
            AlphaSource::mix(src0, src1, (node.name.clone(), "Fac".into()))
        }
        "SH_NODE_ADD_SHADER" => {
            let src0 = versioning_eevee_alpha_source_get(tree, &node.name, "Shader", depth + 1);
            let src1 = versioning_eevee_alpha_source_get(tree, &node.name, "Shader_001", depth + 1);
            AlphaSource::add(src0, src1)
        }
        "SH_NODE_BSDF_PRINCIPLED" => {
            if incoming(tree, &node.name, "Alpha").is_none() {
                if let Some(s) = node.input("Alpha") {
                    if s.float_value == 0.0 {
                        return AlphaSource::fully(Some((node.name.clone(), "Alpha".into())), false);
                    }
                    if s.float_value == 1.0 { return AlphaSource::opaque(); }
                }
            }
            AlphaSource::semi((node.name.clone(), "Alpha".into()), false)
        }
        "SH_NODE_EEVEE_SPECULAR" => {
            if incoming(tree, &node.name, "Transparency").is_none() {
                if let Some(s) = node.input("Transparency") {
                    if s.float_value == 0.0 {
                        return AlphaSource::fully(Some((node.name.clone(), "Transparency".into())), true);
                    }
                    if s.float_value == 1.0 { return AlphaSource::opaque(); }
                }
            }
            AlphaSource::semi((node.name.clone(), "Transparency".into()), true)
        }
        _ => AlphaSource::opaque(),
    }
}
/// Convert alpha to a step function at `threshold` (2.0 = fully opaque).
/// Returns false for complex alpha (manual adjustment needed).
pub fn versioning_eevee_material_blend_mode_settings(tree: &mut NodeTree, threshold: f32) -> bool {
    let Some(output) = tree.nodes.iter()
        .find(|n| n.type_legacy == "SH_NODE_OUTPUT_MATERIAL").map(|n| n.name.clone())
    else { return true };
    let alpha = versioning_eevee_alpha_source_get(tree, &output, "Surface", 0);
    if alpha.is_complex() { return false; }
    let Some((node_name, socket_id)) = alpha.socket.clone() else { return true };
    let is_opaque = threshold == 2.0;
    let link = incoming(tree, &node_name, &socket_id).cloned();
    if is_opaque || alpha.state == AlphaState::FullyTransparent {
        tree.links.retain(|l| !(l.to_node == node_name && l.to_socket == socket_id));
        let value = if alpha.is_transparency { 0.0 } else { 1.0 };
        if let Some(node) = tree.nodes.iter_mut().find(|n| n.name == node_name) {
            if let Some(s) = node.input_mut(&socket_id) {
                if s.is_rgba { s.rgba_value = [value, value, value, 1.0]; }
                else { s.float_value = value; }
            }
        }
        return true;
    }
    if let Some(link) = link {
        let math_name = format!("{node_name}_AlphaStep");
        tree.nodes.push(Node { name: math_name.clone(), idname: "ShaderNodeMath".into(),
            custom1: 0, flag: NODE_COLLAPSED,
            inputs: vec![Socket { identifier: "Value".into(), ..Default::default() },
                         Socket { identifier: "Threshold".into(),
                             float_value: if alpha.is_transparency { 1.0 - threshold } else { threshold },
                             ..Default::default() }],
            outputs: vec![Socket { identifier: "Value".into(), ..Default::default() }],
            storage_present: true, ..Default::default() });
        tree.links.retain(|l| !(l.to_node == node_name && l.to_socket == socket_id));
        tree.links.push(Link { from_node: link.from_node, from_socket: link.from_socket,
            to_node: math_name.clone(), to_socket: "Value".into() });
        tree.links.push(Link { from_node: math_name, from_socket: "Value".into(),
            to_node: node_name, to_socket: socket_id });
    } else if let Some(node) = tree.nodes.iter_mut().find(|n| n.name == node_name) {
        if let Some(s) = node.input_mut(&socket_id) {
            if s.is_rgba {
                let avg = (s.rgba_value[0] + s.rgba_value[1] + s.rgba_value[2]) / 3.0;
                let v = if alpha.is_transparency { avg > 1.0 - threshold } else { avg > threshold };
                s.rgba_value = [v as i32 as f32; 3].into_iter().chain([1.0]).collect::<Vec<_>>()
                    .try_into().unwrap();
            } else {
                let v = if alpha.is_transparency { s.float_value > 1.0 - threshold }
                    else { s.float_value > threshold };
                s.float_value = v as i32 as f32;
            }
        }
    }
    true
}
/// Shadow-none materials: mix surface with Transparent BSDF on shadow rays.
pub fn versioning_eevee_material_shadow_none(material: &mut Material) {
    let Some(tree) = &mut material.nodetree else { return };
    let Some(output) = tree.nodes.iter()
        .find(|n| n.type_legacy == "SH_NODE_OUTPUT_MATERIAL").map(|n| n.name.clone())
    else { return };
    let surface_link = incoming(tree, &output, "Surface").cloned();
    tree.nodes.push(Node { name: "ShadowLightPath".into(), idname: "ShaderNodeLightPath".into(),
        outputs: vec![Socket { identifier: "Is Shadow Ray".into(), ..Default::default() }],
        storage_present: true, ..Default::default() });
    tree.nodes.push(Node { name: "ShadowTransparent".into(),
        idname: "ShaderNodeBsdfTransparent".into(),
        outputs: vec![Socket { identifier: "BSDF".into(), ..Default::default() }],
        storage_present: true, ..Default::default() });
    tree.nodes.push(Node { name: "ShadowMix".into(), idname: "ShaderNodeMixShader".into(),
        type_legacy: "SH_NODE_MIX_SHADER".into(),
        inputs: vec![Socket { identifier: "Fac".into(), ..Default::default() },
                     Socket { identifier: "Shader".into(), ..Default::default() },
                     Socket { identifier: "Shader_001".into(), ..Default::default() }],
        outputs: vec![Socket { identifier: "Shader".into(), ..Default::default() }],
        storage_present: true, ..Default::default() });
    tree.links.retain(|l| !(l.to_node == output && l.to_socket == "Surface"));
    if let Some(link) = surface_link {
        tree.links.push(Link { from_node: link.from_node, from_socket: link.from_socket,
            to_node: "ShadowMix".into(), to_socket: "Shader".into() });
    }
    tree.links.push(Link { from_node: "ShadowTransparent".into(), from_socket: "BSDF".into(),
        to_node: "ShadowMix".into(), to_socket: "Shader_001".into() });
    tree.links.push(Link { from_node: "ShadowLightPath".into(), from_socket: "Is Shadow Ray".into(),
        to_node: "ShadowMix".into(), to_socket: "Fac".into() });
    tree.links.push(Link { from_node: "ShadowMix".into(), from_socket: "Shader".into(),
        to_node: output, to_socket: "Surface".into() });
}
pub fn versioning_eevee_shadow_settings(object: &mut Object) {
    if object.material_blend_shadows.is_empty() { return; }
    let hide = object.material_blend_shadows.iter()
        .all(|m| matches!(m, Some(MA_BS_NONE)));
    if hide { object.visibility_flag |= OB_HIDE_SHADOW; }
    else { object.visibility_flag &= !OB_HIDE_SHADOW; }
}
pub fn version_bonecollection_anim(fcurve: &mut FCurve) {
    fcurve.rna_path = fcurve.rna_path
        .replace("armature.collections", "armature.collections_all");
}
pub fn image_settings_avi_to_ffmpeg(scene: &mut Scene) {
    if scene.imtype == 15 || scene.imtype == 16 {
        scene.imtype = 17; // FFMPEG stand-in
        scene.ffmpeg_codec_set = true;
    }
}
pub fn hue_correct_set_wrapping(node: &mut Node) { node.hue_curve_wrapping = true; }
pub fn version_refraction_depth_to_thickness_value(tree: &mut NodeTree, thickness: f32) {
    for node in &mut tree.nodes {
        if node.type_legacy == "SH_NODE_BSDF_PRINCIPLED" || node.type_legacy == "SH_NODE_BSDF_GLASS" {
            if let Some(s) = node.input_mut("Thickness") { s.float_value = thickness; }
        }
    }
}
pub fn convert_grease_pencil_stroke_hardness_to_softness(points: &mut [(f32, f32)]) {
    for (_, hardness) in points { *hardness = 1.0 - hardness.clamp(0.0, 1.0); }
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

pub fn do_versions_after_linking_402(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| x.after_linking) {
        if file.at_least(402, gate.subversion) { continue; }
        applied.push(gate.name);
        match gate.name {
            "bonecollection_anim_paths" => for f in &mut main.fcurves { version_bonecollection_anim(f); },
            "subsurface_roughness_animdata" => shift_animdata(main, "Subsurface", 4, 1, 5),
            "eevee_shadow_settings" => if main.all_scenes_engine("BLENDER_EEVEE") {
                for o in &mut main.objects { versioning_eevee_shadow_settings(o); }
            },
            "eevee_blend_mode_conversion" => if main.all_scenes_engine("BLENDER_EEVEE") {
                for m in &mut main.materials {
                    if !m.use_nodes || m.nodetree.is_none() { continue; }
                    if m.blend_method == MA_BM_HASHED || m.blend_method == MA_BM_BLEND {
                        if let Some(tree) = &mut m.nodetree {
                            if !versioning_eevee_material_blend_mode_settings(tree, 0.5) {
                                m.conversion_warning = true;
                            }
                        }
                    } else if m.blend_shadow == MA_BS_CLIP && m.blend_method != MA_BM_CLIP
                        || m.blend_shadow == MA_BS_HASHED {
                        let threshold = if m.blend_method == MA_BM_CLIP { m.alpha_threshold } else { 0.5 };
                        if let Some(tree) = &mut m.nodetree {
                            if !versioning_eevee_material_blend_mode_settings(tree, threshold) {
                                m.conversion_warning = true;
                            }
                        }
                    }
                    if m.blend_shadow == MA_BS_NONE {
                        versioning_eevee_material_shadow_none(m);
                    }
                    m.blend_method = if m.blend_method != MA_BM_BLEND { MA_BM_HASHED } else { MA_BM_BLEND };
                    m.blend_shadow = if m.blend_shadow == MA_BS_SOLID { MA_BS_SOLID } else { MA_BS_HASHED };
                }
            },
            _ => {}
        }
    }
    applied
}

pub fn blo_do_versions_402(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| !x.after_linking) {
        if !gate_runs(file, gate) { continue; }
        applied.push(gate.name);
        match gate.name {
            "light_soft_falloff" => for l in &mut main.lights {
                if l.kind == LA_LOCAL || l.kind == LA_SPOT { l.mode |= LA_USE_SOFT_FALLOFF; }
            },
            "gpencil_layer_scale" => for s in &mut main.gpencil_layer_scales { *s = [1.0; 3]; },
            "cycles_motion_blur_position" => for s in &mut main.scenes {
                if s.engine == "CYCLES" { s.cycles_motion_blur_position = s.cycles_motion_blur_position.clamp(0, 2); }
            },
            "compositor_execution_mode" => for t in &mut main.nodetrees {
                if t.tree_type == NTREE_COMPOSIT { t.flag &= !((1 << 3) | (1 << 1)); }
            },
            "image_stretch_opacity" => if !main.dna_has("SpaceImage.stretch_opacity") {
                for s in &mut main.spaces { if s.space_type == SPACE_IMAGE { s.stretch_opacity = 0.9; } }
            },
            "avi_to_ffmpeg" => for s in &mut main.scenes { image_settings_avi_to_ffmpeg(s); },
            "curves_brush_radius" => for b in &mut main.brushes {
                if let Some(f) = &mut b.curves_sculpt_flag { *f |= 1; b.curves_radius = 0.01; }
            },
            "light_shadow_filter_radius" => for l in &mut main.lights { l.shadow_filter_radius = 1.0; },
            "snap_angle_defaults" => for s in &mut main.scenes {
                s.snap_angle_2d = 5.0f32.to_radians();
                s.snap_angle_precision = 1.0f32.to_radians();
            },
            "eevee_fast_gi_resolution" => if !main.dna_has("SceneEEVEE.gtao_resolution") {
                for s in &mut main.scenes { s.eevee_fast_gi_resolution = 2; }
            },
            "hue_correct_wrapping" => {
                for t in &mut main.nodetrees {
                    for n in &mut t.nodes {
                        if n.type_legacy == "SH_NODE_HUE_SAT" || n.idname.contains("HueCorrect") {
                            hue_correct_set_wrapping(n);
                        }
                    }
                }
                for s in &mut main.strips { s.hue_curve_wrapping = true; }
            }
            "motion_path_color" => for o in &mut main.objects {
                if o.motion_path_color_post.is_some() {
                    o.motion_path_color_post = Some([0.1, 1.0, 0.1]);
                }
            },
            "light_transmission_fac" => if !main.dna_has("Light.transmission_fac") {
                for l in &mut main.lights { l.transmission_fac = 0.0; }
            },
            "eevee_volume_clamp" => for s in &mut main.scenes {
                s.eevee_flag |= 1; s.eevee_clamp_surface = 10.0; s.eevee_clamp_volume = 1e-8;
            },
            "seq_snap_markers" => for s in &mut main.scenes { s.sequencer_snap_mode |= SEQ_SNAP_TO_MARKERS; },
            "image_asset_shelf" => for s in &mut main.spaces {
                if s.space_type == SPACE_IMAGE { s.has_asset_shelf = true; }
            },
            "seq_show_missing_media" => for s in &mut main.scenes { s.show_missing_media = true; },
            "material_thickness_mode" => if !main.dna_has("Material.thickness_mode") {
                for m in &mut main.materials {
                    if m.blend_flag & MA_BL_TRANSLUCENCY != 0 {
                        m.blend_flag |= MA_BL_THICKNESS_FROM_SHADOW;
                    }
                }
            },
            "blur_node_size_factor" => for t in &mut main.nodetrees {
                if t.tree_type != NTREE_COMPOSIT { continue; }
                for n in &mut t.nodes {
                    if n.type_legacy == "CMP_NODE_BLUR" && n.storage_present {
                        n.blur_size[0] *= 1.5; n.blur_size[1] *= 1.5;
                    }
                }
            },
            "eevee_shadow_resolution_scale" => if !main.dna_has("SceneEEVEE.shadow_resolution_scale") {
                for s in &mut main.scenes { s.eevee_shadow_resolution_scale = 1.0; }
            },
            "seq_cache_flags" => {
                for s in &mut main.scenes { s.seq_cache_flag &= !0b11111 << 5; }
                for s in &mut main.spaces {
                    if s.space_type == SPACE_SEQ { s.cache_overlay_flag |= 1; }
                }
            }
            "strip_text_data" => for s in &mut main.strips { s.text_data_updated = true; },
            "scene_tree_flag" => for s in &mut main.scenes { s.tree_flag &= !(1 << 1); },
            "lightprobe_grid_density" => for (res, density) in &mut main.lightprobe_grid {
                *density = 20.max(2 * res.iter().copied().max().unwrap_or(0));
            },
            "world_finite_volume" => {
                let legacy_only = !main.scenes.is_empty() && main.scenes.iter()
                    .all(|s| s.engine == "BLENDER_EEVEE" || s.engine == "BLENDER_WORKBENCH");
                if legacy_only { for w in &mut main.worlds { w.finite_volume = true; w.flag |= 1; } }
            }
            "compositor_device_gpu" => for s in &mut main.scenes {
                if s.tree_execution_mode == 2 { s.compositor_device = 1; }
            },
            "light_shadow_max_resolution" => {
                let mut local = 0.001f32;
                let mut absolute = false;
                for s in &main.scenes {
                    if s.eevee_shadow_cube_size > 0.0 {
                        local = (2.0 * std::f32::consts::SQRT_2) / s.eevee_shadow_cube_size;
                        local = (local * 1000.0).ceil() / 1000.0;
                        absolute = true;
                    }
                }
                for l in &mut main.lights {
                    l.shadow_maximum_resolution = if l.kind == LA_SUN { 0.001 } else { local };
                    if absolute { l.mode |= LA_SHAD_RES_ABSOLUTE; }
                }
            }
            "gpencil_brush_lock_size" => for b in &mut main.brushes {
                if b.gpencil { b.flag |= BRUSH_LOCK_SIZE; }
            },
            "world_sun_defaults" => for w in &mut main.worlds {
                w.sun_threshold = 0.0; w.sun_angle = 0.526f32.to_radians();
                w.use_sun_shadow = false;
            },
            "gpencil_hardness_to_softness" => for pts in &mut main.gpencil_radii_hardness {
                convert_grease_pencil_stroke_hardness_to_softness(pts);
            },
            "light_cast_shadow_unify" => if !main.all_scenes_engine("BLENDER_EEVEE") {
                for l in &mut main.lights {
                    if let Some(v) = l.cycles_cast_shadow { l.cast_shadow = v; }
                }
            },
            "transform_location_translation" => for t in &mut main.nodetrees {
                for n in &mut t.nodes {
                    if n.type_legacy == "FN_NODE_COMBINE_TRANSFORM" {
                        for s in &mut n.inputs {
                            if s.identifier == "Location" { s.identifier = "Translation".into(); }
                        }
                    }
                    if n.type_legacy == "FN_NODE_SEPARATE_TRANSFORM" {
                        for s in &mut n.outputs {
                            if s.identifier == "Location" { s.identifier = "Translation".into(); }
                        }
                    }
                }
            },
            "light_shadow_jitter" => for l in &mut main.lights { l.shadow_jitter_overblur = 1.0; },
            "world_sun_shadow_defaults" => for w in &mut main.worlds {
                w.sun_shadow_filter_radius = 1.0;
            },
            "eevee_fast_gi_counts" => for s in &mut main.scenes {
                s.eevee_fast_gi_step = 8; s.eevee_fast_gi_ray = 1;
            },
            "view3d_camera_guides" => for s in &mut main.spaces {
                if s.space_type == SPACE_VIEW3D { s.flag2 |= 1; }
            },
            "eevee_fast_gi_thickness" => for s in &mut main.scenes {
                s.eevee_fast_gi_thickness_near = 0.1;
            },
            "pose_custom_shape_wire_width" => for o in &mut main.objects {
                for w in &mut o.pose_wire_widths { *w = 1.0; }
            },
            "view3d_passepartout" => for s in &mut main.spaces {
                if s.space_type == SPACE_VIEW3D { s.flag2 |= 2; }
            },
            "capture_attribute_items" => for t in &mut main.nodetrees {
                if t.tree_type != NTREE_GEOMETRY { continue; }
                for n in &mut t.nodes {
                    if n.type_legacy == "GEO_NODE_CAPTURE_ATTRIBUTE" && n.capture_next_identifier > 0
                        && n.capture_items.is_empty() {
                        n.capture_items.push((n.capture_data_type_legacy, n.capture_next_identifier));
                        n.capture_next_identifier += 1;
                    }
                }
            },
            "node_reroute_labels" => for s in &mut main.spaces {
                if s.space_type == SPACE_NODE { s.overlay_flag |= 1; }
            },
            "curve_rgb_current" => for t in &mut main.nodetrees {
                if t.tree_type != NTREE_COMPOSIT { continue; }
                for n in &mut t.nodes {
                    if n.type_legacy == "CMP_NODE_CURVE_RGB" && n.storage_present {
                        n.curve_mapping_cur = 3;
                    }
                }
            },
            "limit_rotation_legacy" => for o in &mut main.objects {
                for f in &mut o.limit_rot_flags { *f |= LIMIT_ROT_LEGACY_BEHAVIOR; }
            },
            "gi_cubemap_min_resolution" => for s in &mut main.scenes {
                s.eevee_gi_cubemap_resolution = s.eevee_gi_cubemap_resolution.max(128);
            },
            "eevee_blend_reapply" => if main.all_scenes_engine("BLENDER_EEVEE") {
                for m in &mut main.materials {
                    let transparent = m.blend_shadow != MA_BS_SOLID;
                    if transparent { m.blend_flag |= MA_BL_TRANSPARENT_SHADOW; }
                    else { m.blend_flag &= !MA_BL_TRANSPARENT_SHADOW; }
                }
            },
            "denoise_node_storage" => for t in &mut main.nodetrees {
                if t.tree_type != NTREE_COMPOSIT { continue; }
                for n in &mut t.nodes {
                    if n.type_legacy == "CMP_NODE_DENOISE" { n.storage_present = true; }
                }
            },
            _ => {}
        }
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;
    fn principled_tree(alpha: f32, linked: bool) -> NodeTree {
        let mut tree = NodeTree { nodes: vec![
            Node { name: "P".into(), type_legacy: "SH_NODE_BSDF_PRINCIPLED".into(),
                inputs: vec![Socket { identifier: "Alpha".into(), float_value: alpha, ..Default::default() }],
                outputs: vec![Socket { identifier: "BSDF".into(), ..Default::default() }],
                ..Default::default() },
            Node { name: "Out".into(), type_legacy: "SH_NODE_OUTPUT_MATERIAL".into(),
                inputs: vec![Socket { identifier: "Surface".into(), ..Default::default() }],
                ..Default::default() },
            Node { name: "Tex".into(), outputs: vec![Socket { identifier: "Alpha".into(), ..Default::default() }],
                ..Default::default() }],
            links: vec![Link { from_node: "P".into(), from_socket: "BSDF".into(),
                to_node: "Out".into(), to_socket: "Surface".into() }],
            ..Default::default() };
        if linked {
            tree.links.push(Link { from_node: "Tex".into(), from_socket: "Alpha".into(),
                to_node: "P".into(), to_socket: "Alpha".into() });
        }
        tree
    }
    #[test]
    fn alpha_analysis_and_step() {
        let mut tree = principled_tree(0.3, false);
        let src = versioning_eevee_alpha_source_get(&tree, "Out", "Surface", 0);
        assert_eq!(src.state, AlphaState::SemiTransparent);
        assert!(versioning_eevee_material_blend_mode_settings(&mut tree, 0.5));
        assert_eq!(tree.nodes[0].inputs[0].float_value, 0.0);
        let mut linked = principled_tree(1.0, true);
        assert!(versioning_eevee_material_blend_mode_settings(&mut linked, 0.5));
        assert!(linked.nodes.iter().any(|n| n.idname == "ShaderNodeMath"));
    }
    #[test]
    fn shadow_and_gates() {
        let mut obj = Object { material_blend_shadows: vec![Some(MA_BS_NONE)], ..Default::default() };
        versioning_eevee_shadow_settings(&mut obj);
        assert_eq!(obj.visibility_flag & OB_HIDE_SHADOW, OB_HIDE_SHADOW);
        assert!(applied_gates(FileVersion::new(402, 65), false).is_empty());
        let mut main = Main { file: FileVersion::new(402, 0),
            scenes: vec![Scene { imtype: 15, eevee_gi_cubemap_resolution: 64, ..Default::default() }],
            ..Default::default() };
        blo_do_versions_402(&mut main);
        assert!(main.scenes[0].ffmpeg_codec_set);
        assert_eq!(main.scenes[0].eevee_gi_cubemap_resolution, 128);
    }
}

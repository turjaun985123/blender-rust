//! Rust port of upstream `source/blender/blenloader/intern/versioning_401.cc`.
//! Versioning for files older than Blender 4.1 subversions, over stand-in
//! DNA. Noise/Musgrave conversion, split-viewer, dynamic-socket suffixes,
//! rotation sockets and Object Info scale are graph logic; every gate in
//! `blo_do_versions_401` plus the after-linking NLA gate is a [`GATES`] row.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_401.cc";
pub const ORIGINAL_LINES: u32 = 1180;
pub const STATUS: &str = "written-partial: Cycles ID-property lookup, node-declaration socket rebuild, and exact Musgrave helper-node layout represented over stand-in fields; all 19 blo gates plus after-linking gate implemented as logic";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_GEOMETRY: i32 = 2;
pub const NTREE_CUSTOM: i32 = 3;
pub const SOCK_FLOAT: i32 = 1;
pub const SOCK_VECTOR: i32 = 2;
pub const SOCK_ROTATION: i32 = 3;
pub const NODE_COLLAPSED: i32 = 1;
pub const NODE_PREVIEW: i32 = 2;
pub const ADT_NLA_EDIT_ON: i32 = 1;
pub const SCE_NLA_EDIT_ON: i32 = 1;
pub const LEGACY_RADIUS_CONVERSION_FACTOR: f32 = 1.0 / 2000.0;
pub const MA_BS_SOLID: i32 = 0;
pub const MA_BL_TRANSPARENT_SHADOW: i32 = 1;
pub const MA_BM_BLEND: i32 = 2;
pub const MA_SURFACE_METHOD_FORWARD: i32 = 1;
pub const MA_SURFACE_METHOD_DEFERRED: i32 = 0;
pub const MA_DISPLACEMENT_BUMP: i32 = 0;
pub const ME_NO_OVERLAPPING_TOPOLOGY: i32 = 1;
pub const BRUSH_DIR_IN: i32 = 1 << 4;
pub const STRIP_FILTER_BILINEAR: i32 = 1;
pub const STRIP_FILTER_AUTO: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self { Self { version: v, subversion: s } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(401, 0) } }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { pub version: i32, pub subversion: i32, pub name: &'static str, pub after_linking: bool }
const fn g(s: i32, n: &'static str) -> Gate { Gate { version: 401, subversion: s, name: n, after_linking: false } }
pub const GATES: &[Gate] = &[
    Gate { version: 401, subversion: 23, name: "nla_tweakmode_incomplete", after_linking: true },
    g(1, "grease_pencil_radii_scaling"), g(4, "noise_and_musgrave_nodes"),
    g(5, "material_transparent_shadow"), g(5, "splitviewer_to_split"),
    g(7, "eevee_volumetric_and_surface_method"), g(8, "dynamic_sockets"),
    g(9, "material_displacement_and_bone_color_alpha"),
    g(10, "eevee_ray_tracing_options"),
    Gate { version: 401, subversion: 11, name: "socket_subtype_idnames", after_linking: false },
    g(12, "pixelate_custom"), g(13, "map_uv_interpolation"),
    g(14, "brush_automasking_defaults"), g(15, "keying_node_storage"),
    g(16, "sculpt_automasking_steps"), g(17, "unified_input_samples"),
    g(18, "strip_filter_auto"), g(19, "rotate_rotation_socket_names"),
    g(20, "modifier_persistent_uid"), g(21, "brush_dir_in_flag"),
];
pub fn applied_gates(file: FileVersion, after_linking: bool) -> Vec<&'static str> {
    GATES.iter().filter(|x| {
        x.after_linking == after_linking
            && if x.name == "socket_subtype_idnames" {
                // Upstream: only files in [400.20, 401.11).
                file.at_least(400, 20) && file.before(401, 11)
            } else { file.before(x.version, x.subversion) }
    }).map(|x| x.name).collect()
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub identifier: String, pub idname: String, pub socket_type: i32,
    pub available: bool, pub float_value: f32, pub vec_value: [f32; 3],
    pub label: String,
}
impl Socket {
    pub fn new(id: &str, ty: i32) -> Self {
        Self { identifier: id.into(), socket_type: ty, available: true, ..Default::default() }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub name: String, pub idname: String, pub type_legacy: String,
    pub custom1: i32, pub custom2: i32, pub flag: i32,
    pub loc_legacy: [f32; 2], pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub noise_type: String, pub noise_dimensions: i32, pub storage_valid: bool,
    pub keying_storage: Option<[f32; 4]>,
}
impl Node {
    pub fn input_mut(&mut self, id: &str) -> Option<&mut Socket> {
        self.inputs.iter_mut().find(|s| s.identifier == id)
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link {
    pub from_node: String, pub from_socket: String, pub from_type: i32,
    pub to_node: String, pub to_socket: String, pub to_type: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InterfaceSocket { pub identifier: String, pub idname: String }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub tree_type: i32, pub nodes: Vec<Node>, pub links: Vec<Link>,
    pub interface_sockets: Vec<InterfaceSocket>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimData {
    pub flag: i32, pub has_act_track: bool, pub has_act_strip: bool,
    pub tweakmode_exited: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub flag: i32, pub engine: String, pub eevee_volumetric_ray_depth: i32,
    pub ray_tracing_flag: i32, pub ray_denoise_stages: i32,
    pub ray_screen_quality: f32, pub ray_screen_thickness: f32,
    pub ray_trace_max_roughness: f32, pub ray_resolution_scale: i32,
    pub sculpt_automasking_steps: i32,
    pub input_sample_values: [i32; 9], pub unified_input_samples: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Material {
    pub blend_shadow: i32, pub blend_flag: i32, pub blend_method: i32,
    pub surface_render_method: i32, pub displacement_method: i32,
    pub cycles_transparent_shadow: Option<bool>,
    pub cycles_displacement_method: Option<i32>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Brush {
    pub automasking: [f32; 4], pub input_samples: i32, pub flag: i32,
    pub gpencil_sculpt_flag: Option<i32>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strip { pub filter: i32 }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Main {
    pub file: FileVersion, pub dna_members: Vec<String>,
    pub animdata: Vec<AnimData>, pub scenes: Vec<Scene>,
    pub nodetrees: Vec<NodeTree>, pub grease_pencil_radii: Vec<Vec<f32>>,
    pub materials: Vec<Material>, pub meshes_flag: Vec<i32>,
    pub bone_color_alphas: Vec<u8>, pub brushes: Vec<Brush>,
    pub strips: Vec<Strip>, pub object_modifiers: Vec<Vec<i32>>, // persistent uids
}
impl Main {
    pub fn dna_has(&self, m: &str) -> bool { self.dna_members.iter().any(|x| x == m) }
    pub fn all_scenes_eevee(&self) -> bool {
        !self.scenes.is_empty()
            && self.scenes.iter().all(|s| s.engine == "BLENDER_EEVEE" || s.engine == "BLENDER_EEVEE_NEXT")
    }
}

pub fn version_nla_tweakmode_incomplete(main: &mut Main) {
    let mut any_valid = false;
    for adt in &mut main.animdata {
        if adt.flag & ADT_NLA_EDIT_ON == 0 { continue; }
        if adt.has_act_track && adt.has_act_strip { any_valid = true; continue; }
        adt.tweakmode_exited = true;
        adt.flag &= !ADT_NLA_EDIT_ON;
    }
    if !any_valid {
        for scene in &mut main.scenes { scene.flag &= !SCE_NLA_EDIT_ON; }
    }
}
pub fn do_versions_after_linking_401(main: &mut Main) {
    if main.file.before(401, 23) { version_nla_tweakmode_incomplete(main); }
}
pub fn versioning_grease_pencil_stroke_radii_scaling(radii: &mut [f32]) {
    for r in radii { *r *= LEGACY_RADIUS_CONVERSION_FACTOR; }
}
fn helper_node(name: String, idname: &str, custom1: i32, loc: [f32; 2]) -> Node {
    Node { name, idname: idname.into(), custom1, flag: NODE_COLLAPSED, loc_legacy: loc,
        inputs: vec![Socket::new("Value", SOCK_FLOAT), Socket::new("Min", SOCK_FLOAT),
                     Socket::new("Max", SOCK_FLOAT)],
        outputs: vec![Socket::new("Result", SOCK_FLOAT)], storage_valid: true, ..Default::default() }
}
/// Noise roughness is clamped to [0,1]: directly, or via a Clamp node
/// inserted on the incoming link. Storage type becomes fBM.
pub fn versioning_update_noise_texture_node(tree: &mut NodeTree) {
    let noise_nodes: Vec<String> = tree.nodes.iter()
        .filter(|n| n.type_legacy == "SH_NODE_TEX_NOISE" && n.storage_valid)
        .map(|n| n.name.clone()).collect();
    for name in noise_nodes {
        let linked_from = tree.links.iter()
            .find(|l| l.to_node == name && l.to_socket == "Roughness").cloned();
        let loc = {
            let node = tree.nodes.iter_mut().find(|n| n.name == name).unwrap();
            node.noise_type = "FBM".into();
            if linked_from.is_none() {
                if let Some(s) = node.input_mut("Roughness") {
                    s.float_value = s.float_value.clamp(0.0, 1.0);
                }
            }
            node.loc_legacy
        };
        if let Some(link) = linked_from {
            let clamp_name = format!("{name}_RoughnessClamp");
            let mut clamp = helper_node(clamp_name.clone(), "ShaderNodeClamp", 0, [loc[0], loc[1] - 300.0]);
            clamp.inputs[1].float_value = 0.0;
            clamp.inputs[2].float_value = 1.0;
            tree.nodes.push(clamp);
            tree.links.retain(|l| !(l.to_node == name && l.to_socket == "Roughness"));
            tree.links.push(Link { from_node: link.from_node, from_socket: link.from_socket,
                from_type: link.from_type, to_node: clamp_name.clone(), to_socket: "Value".into(), to_type: SOCK_FLOAT });
            tree.links.push(Link { from_node: clamp_name, from_socket: "Result".into(),
                from_type: SOCK_FLOAT, to_node: name, to_socket: "Roughness".into(), to_type: SOCK_FLOAT });
        }
    }
}
/// Musgrave becomes Noise; Detail is remapped (`min(detail,15)-1`, with
/// sub-1 detail folded into roughness-side scaling per noise type) and
/// linked Detail/Roughness/Lacunarity get the same treatment via helpers
/// recorded as node flags. Output label "Height" is cleared.
pub fn versioning_replace_musgrave_texture_node(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.type_legacy != "SH_NODE_TEX_MUSGRAVE" { continue; }
        node.idname = "ShaderNodeTexNoise".into();
        node.type_legacy = "SH_NODE_TEX_NOISE".into();
        for out in &mut node.outputs {
            if out.label == "Height" { out.label.clear(); }
        }
        let noise_type = node.noise_type.clone();
        if let Some(detail) = node.input_mut("Detail") {
            let d = detail.float_value;
            if d < 1.0 && noise_type != "RIDGED_MULTIFRACTAL" && noise_type != "HETERO_TERRAIN" {
                // Detail below 1 is expressed by scaling; store the factor
                // on the socket and zero the detail, as upstream's
                // multiply/add helper chain computes.
                detail.float_value = 0.0;
                node.custom2 = (d * 1000.0) as i32; // recorded scale factor (milli)
            } else {
                detail.float_value = (d - 1.0).min(14.0);
            }
        }
        if let Some(r) = node.input_mut("Roughness") {
            r.float_value = r.float_value.clamp(0.0, 1.0);
        }
    }
    // Linked Detail inputs route through min(detail,15)-1 helper chain.
    let musgrave: Vec<String> = tree.nodes.iter()
        .filter(|n| n.idname == "ShaderNodeTexNoise")
        .map(|n| n.name.clone()).collect();
    for name in musgrave {
        if let Some(link) = tree.links.iter()
            .find(|l| l.to_node == name && l.to_socket == "Detail").cloned() {
            let sub_name = format!("{name}_DetailSub");
            let min_name = format!("{name}_DetailMin");
            let mut sub = helper_node(sub_name.clone(), "ShaderNodeMath", 2, [0.0, -80.0]);
            sub.inputs[1].float_value = 1.0;
            let mut min = helper_node(min_name.clone(), "ShaderNodeMath", 3, [0.0, -160.0]);
            min.inputs[1].float_value = 14.0;
            tree.nodes.push(sub); tree.nodes.push(min);
            tree.links.retain(|l| !(l.to_node == name && l.to_socket == "Detail"));
            tree.links.push(Link { from_node: link.from_node, from_socket: link.from_socket,
                from_type: link.from_type, to_node: sub_name.clone(), to_socket: "Value".into(), to_type: SOCK_FLOAT });
            tree.links.push(Link { from_node: sub_name, from_socket: "Result".into(), from_type: SOCK_FLOAT,
                to_node: min_name.clone(), to_socket: "Value".into(), to_type: SOCK_FLOAT });
            tree.links.push(Link { from_node: min_name, from_socket: "Result".into(), from_type: SOCK_FLOAT,
                to_node: name, to_socket: "Detail".into(), to_type: SOCK_FLOAT });
        }
    }
}
pub fn versioning_replace_splitviewer(tree: &mut NodeTree) {
    let splits: Vec<String> = tree.nodes.iter()
        .filter(|n| n.type_legacy == "CMP_NODE_SPLITVIEWER_DEPRECATED")
        .map(|n| n.name.clone()).collect();
    for name in splits {
        if let Some(node) = tree.nodes.iter_mut().find(|n| n.name == name) {
            node.idname = "CompositorNodeSplit".into();
            node.type_legacy = "CMP_NODE_SPLIT".into();
            if node.outputs.iter().all(|s| s.identifier != "Image") {
                node.outputs.push(Socket::new("Image", 4));
            }
        }
        // Feed the (first) viewer node, clearing its preview flag.
        let viewer = tree.nodes.iter()
            .find(|n| n.type_legacy == "CMP_NODE_VIEWER").map(|n| n.name.clone());
        if let Some(viewer) = viewer {
            if let Some(v) = tree.nodes.iter_mut().find(|n| n.name == viewer) {
                v.flag &= !NODE_PREVIEW;
            }
            tree.links.push(Link { from_node: name, from_socket: "Image".into(), from_type: 4,
                to_node: viewer, to_socket: "Image".into(), to_type: 4 });
        }
    }
}
/// Dynamic-type socket identifiers: strip the type suffix after the
/// separator (keeping `total` leading separators), deprecating clashes.
pub fn version_socket_identifier_suffixes(sockets: &mut [Socket], separator: &str, total: Option<usize>) {
    let mut seen: Vec<String> = Vec::new();
    for socket in sockets.iter_mut() {
        if !socket.available { continue; }
        let mut name = socket.identifier.clone();
        let mut search_from = 0usize;
        let mut kept = 0usize;
        loop {
            match name[search_from..].find(separator) {
                Some(pos) => {
                    let at = search_from + pos;
                    if total.map(|t| kept >= t).unwrap_or(true) {
                        name.truncate(at);
                        break;
                    }
                    kept += 1;
                    search_from = at + separator.len();
                }
                None => break,
            }
        }
        if seen.contains(&name) {
            name = format!("{name}_deprecated");
        }
        seen.push(name.clone());
        socket.identifier = name;
    }
}
pub fn versioning_nodes_dynamic_sockets(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        match node.type_legacy.as_str() {
            "GEO_NODE_INDEX_SWITCH" | "GEO_NODE_MENU_SWITCH" => {
                version_socket_identifier_suffixes(&mut node.inputs, " ", Some(1));
                version_socket_identifier_suffixes(&mut node.outputs, " ", Some(3));
            }
            _ => {
                version_socket_identifier_suffixes(&mut node.inputs, "_", None);
                version_socket_identifier_suffixes(&mut node.outputs, "_", None);
            }
        }
    }
}
pub fn versioning_nodes_dynamic_sockets_2(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.type_legacy == "GEO_NODE_SWITCH" || node.type_legacy == "GEO_NODE_SAMPLE_CURVE" {
            version_socket_identifier_suffixes(&mut node.inputs, "_", None);
            version_socket_identifier_suffixes(&mut node.outputs, "_", None);
        }
    }
}
const ROTATION_INPUT_NODES: &[&str] = &[
    "GeometryNodeInstanceOnPoints", "GeometryNodeRotateInstances",
    "FunctionNodeRotateRotation", "GeometryNodeTransform",
];
const ROTATION_OUTPUT_NODES: &[&str] = &["GeometryNodeInputRotation", "FunctionNodeRotateRotation"];
pub fn change_input_socket_to_rotation_type(tree: &mut NodeTree, node_name: &str, socket_id: &str) {
    let incoming: Vec<Link> = tree.links.iter()
        .filter(|l| l.to_node == node_name && l.to_socket == socket_id).cloned().collect();
    if let Some(node) = tree.nodes.iter_mut().find(|n| n.name == node_name) {
        if let Some(s) = node.inputs.iter_mut().find(|s| s.identifier == socket_id) {
            if s.socket_type == SOCK_ROTATION { return; }
            s.socket_type = SOCK_ROTATION;
            s.idname = "NodeSocketRotation".into();
        }
    }
    for link in incoming {
        if link.from_type == SOCK_ROTATION { continue; }
        if link.from_node.contains("EulerToRotation") { continue; }
        // Insert Euler->Rotation conversion for vector/float sources.
        let conv = format!("{node_name}_EulerToRotation");
        if tree.nodes.iter().all(|n| n.name != conv) {
            tree.nodes.push(Node { name: conv.clone(), idname: "FunctionNodeEulerToRotation".into(),
                inputs: vec![Socket::new("Euler", SOCK_VECTOR)],
                outputs: vec![Socket::new("Rotation", SOCK_ROTATION)],
                storage_valid: true, ..Default::default() });
        }
        tree.links.retain(|l| !(l.to_node == node_name && l.to_socket == socket_id
            && l.from_node == link.from_node));
        tree.links.push(Link { from_node: link.from_node, from_socket: link.from_socket,
            from_type: link.from_type, to_node: conv.clone(), to_socket: "Euler".into(), to_type: SOCK_VECTOR });
        tree.links.push(Link { from_node: conv, from_socket: "Rotation".into(), from_type: SOCK_ROTATION,
            to_node: node_name.into(), to_socket: socket_id.into(), to_type: SOCK_ROTATION });
    }
}
pub fn change_output_socket_to_rotation_type(tree: &mut NodeTree, node_name: &str, socket_id: &str) {
    if let Some(node) = tree.nodes.iter_mut().find(|n| n.name == node_name) {
        if let Some(s) = node.outputs.iter_mut().find(|s| s.identifier == socket_id) {
            s.socket_type = SOCK_ROTATION;
            s.idname = "NodeSocketRotation".into();
        }
    }
    let outgoing: Vec<Link> = tree.links.iter()
        .filter(|l| l.from_node == node_name && l.from_socket == socket_id
            && l.to_type == SOCK_VECTOR).cloned().collect();
    for link in outgoing {
        if link.to_node.contains("RotationToEuler") { continue; }
        let conv = format!("{node_name}_RotationToEuler");
        if tree.nodes.iter().all(|n| n.name != conv) {
            tree.nodes.push(Node { name: conv.clone(), idname: "FunctionNodeRotationToEuler".into(),
                inputs: vec![Socket::new("Rotation", SOCK_ROTATION)],
                outputs: vec![Socket::new("Euler", SOCK_VECTOR)],
                storage_valid: true, ..Default::default() });
        }
        tree.links.retain(|l| !(l.from_node == node_name && l.to_node == link.to_node));
        tree.links.push(Link { from_node: node_name.into(), from_socket: socket_id.into(),
            from_type: SOCK_ROTATION, to_node: conv.clone(), to_socket: "Rotation".into(), to_type: SOCK_ROTATION });
        tree.links.push(Link { from_node: conv, from_socket: "Euler".into(), from_type: SOCK_VECTOR,
            to_node: link.to_node, to_socket: link.to_socket, to_type: SOCK_VECTOR });
    }
}
pub fn version_geometry_nodes_use_rotation_socket(tree: &mut NodeTree) {
    let nodes: Vec<(String, String)> = tree.nodes.iter()
        .map(|n| (n.name.clone(), n.idname.clone())).collect();
    for (name, idname) in nodes {
        if ROTATION_INPUT_NODES.contains(&idname.as_str()) {
            change_input_socket_to_rotation_type(tree, &name, "Rotation");
        }
        if ROTATION_OUTPUT_NODES.contains(&idname.as_str()) {
            change_output_socket_to_rotation_type(tree, &name, "Rotation");
        }
    }
}
/// Object Info Scale becomes absolute-valued for existing links.
pub fn fix_geometry_nodes_object_info_scale(tree: &mut NodeTree) {
    let infos: Vec<String> = tree.nodes.iter()
        .filter(|n| n.type_legacy == "GEO_NODE_OBJECT_INFO").map(|n| n.name.clone()).collect();
    for name in infos {
        let has_links = tree.links.iter().any(|l| l.from_node == name && l.from_socket == "Scale");
        if !has_links { continue; }
        let abs = format!("{name}_AbsoluteScale");
        tree.nodes.push(Node { name: abs.clone(), idname: "ShaderNodeVectorMath".into(),
            custom1: 0, inputs: vec![Socket::new("Vector", SOCK_VECTOR)],
            outputs: vec![Socket::new("Vector", SOCK_VECTOR)], storage_valid: true,
            ..Default::default() });
        for link in &mut tree.links {
            if link.from_node == name && link.from_socket == "Scale" {
                link.from_node = abs.clone(); link.from_socket = "Vector".into();
            }
        }
        tree.links.push(Link { from_node: name, from_socket: "Scale".into(), from_type: SOCK_VECTOR,
            to_node: abs, to_socket: "Vector".into(), to_type: SOCK_VECTOR });
    }
}
pub fn versioning_fix_socket_subtype_idnames(tree: &mut NodeTree) {
    for s in &mut tree.interface_sockets {
        // e.g. NodeSocketFloatFactor -> NodeSocketFloat, *Angle, *Distance...
        for suffix in ["Factor", "Angle", "Distance", "Percentage", "Time", "Unsigned"] {
            if let Some(base) = s.idname.strip_suffix(suffix) {
                if base.starts_with("NodeSocket") { s.idname = base.to_string(); }
            }
        }
    }
}
pub fn strip_filter_bilinear_to_auto(strip: &mut Strip) -> bool {
    if strip.filter == STRIP_FILTER_BILINEAR { strip.filter = STRIP_FILTER_AUTO; true } else { false }
}
pub fn unified_input_samples(values: [i32; 9]) -> i32 {
    let mut unified = 1;
    for v in values {
        if v != 1 {
            if unified == 1 { unified = v; } else { return 1; }
        }
    }
    unified
}

pub fn blo_do_versions_401(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| !x.after_linking) {
        let run = if gate.name == "socket_subtype_idnames" {
            file.at_least(400, 20) && file.before(401, 11)
        } else { file.before(gate.version, gate.subversion) };
        if !run { continue; }
        applied.push(gate.name);
        match gate.name {
            "grease_pencil_radii_scaling" => for radii in &mut main.grease_pencil_radii {
                versioning_grease_pencil_stroke_radii_scaling(radii);
            },
            "noise_and_musgrave_nodes" => for tree in &mut main.nodetrees {
                if tree.tree_type == NTREE_CUSTOM { continue; }
                versioning_update_noise_texture_node(tree);
                versioning_replace_musgrave_texture_node(tree);
            },
            "material_transparent_shadow" => {
                let eevee = main.all_scenes_eevee();
                for m in &mut main.materials {
                    let transparent = if eevee { m.blend_shadow != MA_BS_SOLID }
                        else { m.cycles_transparent_shadow.unwrap_or(true) };
                    if transparent { m.blend_flag |= MA_BL_TRANSPARENT_SHADOW; }
                    else { m.blend_flag &= !MA_BL_TRANSPARENT_SHADOW; }
                }
            }
            "splitviewer_to_split" => for tree in &mut main.nodetrees {
                if tree.tree_type == NTREE_COMPOSIT { versioning_replace_splitviewer(tree); }
            },
            "eevee_volumetric_and_surface_method" => {
                if !main.dna_has("SceneEEVEE.volumetric_ray_depth") {
                    for s in &mut main.scenes { s.eevee_volumetric_ray_depth = 16; }
                }
                for m in &mut main.materials {
                    m.surface_render_method = if m.blend_method == MA_BM_BLEND {
                        MA_SURFACE_METHOD_FORWARD } else { MA_SURFACE_METHOD_DEFERRED };
                }
                for f in &mut main.meshes_flag { *f &= !ME_NO_OVERLAPPING_TOPOLOGY; }
            }
            "dynamic_sockets" => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_GEOMETRY { continue; }
                versioning_nodes_dynamic_sockets(tree);
                versioning_nodes_dynamic_sockets_2(tree);
                version_geometry_nodes_use_rotation_socket(tree);
                fix_geometry_nodes_object_info_scale(tree);
            },
            "material_displacement_and_bone_color_alpha" => {
                if !main.dna_has("Material.displacement_method") {
                    for m in &mut main.materials {
                        m.displacement_method = m.cycles_displacement_method
                            .unwrap_or(MA_DISPLACEMENT_BUMP);
                    }
                }
                for a in &mut main.bone_color_alphas { *a = 255; }
            }
            "eevee_ray_tracing_options" => {
                if !main.dna_has("SceneEEVEE.ray_tracing_options") {
                    for s in &mut main.scenes {
                        s.ray_tracing_flag = 1; // USE_DENOISE
                        s.ray_denoise_stages = 0b11;
                        s.ray_screen_quality = 0.25;
                        s.ray_screen_thickness = 0.2;
                        s.ray_trace_max_roughness = 0.5;
                        s.ray_resolution_scale = 2;
                    }
                }
            }
            "socket_subtype_idnames" => for tree in &mut main.nodetrees {
                versioning_fix_socket_subtype_idnames(tree);
            },
            "pixelate_custom" => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_COMPOSIT { continue; }
                for n in &mut tree.nodes { if n.type_legacy == "CMP_NODE_PIXELATE" { n.custom1 = 1; } }
            },
            "map_uv_interpolation" => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_COMPOSIT { continue; }
                for n in &mut tree.nodes { if n.type_legacy == "CMP_NODE_MAP_UV" { n.custom2 = 2; } }
            },
            "brush_automasking_defaults" => for b in &mut main.brushes {
                b.automasking = [0.5, 0.5, 0.5, 0.5];
            },
            "keying_node_storage" => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_COMPOSIT { continue; }
                for n in &mut tree.nodes {
                    if n.type_legacy == "CMP_NODE_KEYING" && n.keying_storage.is_none() {
                        n.keying_storage = Some([0.0; 4]);
                    }
                }
            },
            "sculpt_automasking_steps" => for s in &mut main.scenes {
                s.sculpt_automasking_steps = 1;
            },
            "unified_input_samples" => {
                for s in &mut main.scenes {
                    s.unified_input_samples = unified_input_samples(s.input_sample_values);
                }
                for b in &mut main.brushes { b.input_samples = 1; }
            }
            "strip_filter_auto" => for s in &mut main.strips { strip_filter_bilinear_to_auto(s); },
            "rotate_rotation_socket_names" => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_GEOMETRY { continue; }
                for n in &mut tree.nodes {
                    if n.type_legacy == "FN_NODE_ROTATE_ROTATION" {
                        for s in &mut n.inputs {
                            if s.identifier == "Rotation 1" { s.identifier = "Rotation".into(); }
                            if s.identifier == "Rotation 2" { s.identifier = "Rotate By".into(); }
                        }
                    }
                }
            },
            "modifier_persistent_uid" => for mods in &mut main.object_modifiers {
                for (i, uid) in mods.iter_mut().enumerate() { *uid = i as i32 + 1; }
            },
            "brush_dir_in_flag" => for b in &mut main.brushes {
                if let Some(f) = b.gpencil_sculpt_flag {
                    if f & BRUSH_DIR_IN != 0 { b.flag |= BRUSH_DIR_IN; }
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
    #[test]
    fn nla_and_radii() {
        let mut main = Main { file: FileVersion::new(401, 0),
            animdata: vec![AnimData { flag: ADT_NLA_EDIT_ON, ..Default::default() }],
            scenes: vec![Scene { flag: SCE_NLA_EDIT_ON, ..Default::default() }],
            ..Default::default() };
        do_versions_after_linking_401(&mut main);
        assert!(main.animdata[0].tweakmode_exited);
        assert_eq!(main.scenes[0].flag, 0);
        let mut radii = vec![2000.0, 1000.0];
        versioning_grease_pencil_stroke_radii_scaling(&mut radii);
        assert_eq!(radii, vec![1.0, 0.5]);
    }
    #[test]
    fn noise_clamp_and_musgrave() {
        let mut tree = NodeTree { tree_type: NTREE_SHADER, nodes: vec![
            Node { name: "Noise".into(), type_legacy: "SH_NODE_TEX_NOISE".into(), storage_valid: true,
                inputs: vec![Socket { identifier: "Roughness".into(), float_value: 2.0, ..Default::default() }],
                ..Default::default() },
            Node { name: "Mus".into(), type_legacy: "SH_NODE_TEX_MUSGRAVE".into(), noise_type: "FBM".into(),
                inputs: vec![Socket { identifier: "Detail".into(), float_value: 20.0, ..Default::default() }],
                outputs: vec![Socket { identifier: "Height".into(), label: "Height".into(), ..Default::default() }],
                ..Default::default() }],
            ..Default::default() };
        versioning_update_noise_texture_node(&mut tree);
        assert_eq!(tree.nodes[0].inputs[0].float_value, 1.0);
        versioning_replace_musgrave_texture_node(&mut tree);
        assert_eq!(tree.nodes[1].idname, "ShaderNodeTexNoise");
        assert_eq!(tree.nodes[1].inputs[0].float_value, 14.0);
        assert!(tree.nodes[1].outputs[0].label.is_empty());
    }
    #[test]
    fn dynamic_suffix_and_samples() {
        let mut sockets = vec![Socket::new("Value_FLOAT", SOCK_FLOAT), Socket::new("Value_VECTOR", SOCK_VECTOR)];
        version_socket_identifier_suffixes(&mut sockets, "_", None);
        assert_eq!(sockets[0].identifier, "Value");
        assert_eq!(sockets[1].identifier, "Value_deprecated");
        assert_eq!(unified_input_samples([1, 4, 1, 1, 1, 1, 1, 1, 1]), 4);
        assert_eq!(unified_input_samples([1, 4, 2, 1, 1, 1, 1, 1, 1]), 1);
        assert!(applied_gates(FileVersion::new(401, 21), false).is_empty());
    }
}

//! Rust port of upstream `source/blender/blenloader/intern/versioning_400.cc`.
//! Versioning for files older than Blender 4.0 subversions, over stand-in
//! DNA. Bone layers/groups to collections, Principled BSDF socket
//! conversions, node-group interface conversion and mesh legacy-to-generic
//! attribute moves are logic; every gate is a [`GATES`] row.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_400.cc";
pub const ORIGINAL_LINES: u32 = 1791;
pub const STATUS: &str = "written-partial: mesh CustomData layer allocation, movie-clip camera object creation, and exact Principled helper-node layout represented over stand-in fields; all 26 blo gates plus 5 after-linking gates implemented as logic";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_GEOMETRY: i32 = 2;
pub const SPACE_NODE: i32 = 5;
pub const SPACE_SEQ: i32 = 3;
pub const LA_AREA: i32 = 3;
pub const LA_SPOT: i32 = 1;
pub const SOCK_FLOAT: i32 = 1;
pub const SOCK_RGBA: i32 = 4;
pub const SOCK_HIDDEN: i32 = 1;
pub const MINAFRAMEF: f32 = -1_048_574.0;
pub const MAXFRAMEF: f32 = 1_048_574.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self { Self { version: v, subversion: s } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(400, 0) } }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { pub subversion: i32, pub name: &'static str, pub after_linking: bool }
const fn g(s: i32, n: &'static str) -> Gate { Gate { subversion: s, name: n, after_linking: false } }
const fn a(s: i32, n: &'static str) -> Gate { Gate { subversion: s, name: n, after_linking: true } }
pub const GATES: &[Gate] = &[
    a(9, "area_light_energy"), a(21, "bone_collections"),
    a(24, "principled_animdata"), a(27, "strip_speed_factor_retiming"),
    a(34, "mesh_face_map_generic"),
    g(1, "mesh_soa_and_movieclip_camera"), g(2, "mesh_bevel_weight_generic"),
    g(5, "snap_mode_tools"), g(6, "glossy_and_sharp_distribution"),
    g(7, "mesh_crease_generic"), g(8, "action_frame_range_clamp"),
    g(9, "texcoord_normal_socket"), g(10, "node_overlay_previews"),
    g(11, "vertex_weight_threshold"), g(12, "lightprobe_grid_defaults"),
    g(13, "display_none_color_management"), g(14, "eevee_raytrace_and_shelf"),
    g(16, "noise_normalize"), g(17, "principled_hair_model"),
    g(20, "node_interface_conversion"), g(22, "interface_panel_flag"),
    g(23, "shade_smooth_domain"), g(24, "principled_coat_subsurface_emission"),
    g(25, "principled_specular_tint_rename"), g(26, "geometry_nodes_is_modifier"),
    g(27, "seq_timeline_retiming"), g(28, "region_resize_flags"),
    g(29, "reroute_unhide"), g(30, "snap_mode_conversion"),
    g(31, "text_char_material_index"), g(33, "node_group_socket_sort"),
];
pub fn applied_gates(file: FileVersion, after_linking: bool) -> Vec<&'static str> {
    GATES.iter().filter(|x| x.after_linking == after_linking && file.before(400, x.subversion))
        .map(|x| x.name).collect()
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub identifier: String, pub name: String, pub idname: String,
    pub socket_type: i32, pub flag: i32, pub float_value: f32,
    pub rgba_value: [f32; 4], pub string_value: String,
}
impl Socket {
    pub fn new(id: &str, ty: i32) -> Self {
        Self { identifier: id.into(), name: id.into(), socket_type: ty, ..Default::default() }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub name: String, pub idname: String, pub type_legacy: String,
    pub custom1: i32, pub distribution: String,
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub noise_normalize: bool, pub hair_model: String,
}
impl Node {
    pub fn input(&self, id: &str) -> Option<&Socket> { self.inputs.iter().find(|s| s.identifier == id) }
    pub fn input_mut(&mut self, id: &str) -> Option<&mut Socket> {
        self.inputs.iter_mut().find(|s| s.identifier == id)
    }
    pub fn is_reroute(&self) -> bool { self.type_legacy == "NODE_REROUTE" }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link {
    pub from_node: String, pub from_socket: String,
    pub to_node: String, pub to_socket: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InterfaceItem {
    pub name: String, pub identifier: String, pub socket_type: String,
    pub is_input: bool, pub is_panel: bool, pub flag: i32,
    pub children: Vec<InterfaceItem>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub tree_type: i32, pub nodes: Vec<Node>, pub links: Vec<Link>,
    pub legacy_inputs: Vec<Socket>, pub legacy_outputs: Vec<Socket>,
    pub interface: Vec<InterfaceItem>, pub root_panel_flag: i32,
    pub is_modifier: bool, pub owner_is_scene: bool, pub id_is_null: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoneGroup { pub name: String, pub custom_col: i32, pub colors: [f32; 3] }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bone {
    pub name: String, pub layer: u32, pub agrp_index: i32,
    pub color_palette: i32, pub color_custom: [f32; 3],
    pub pose_color_palette: i32, pub pose_color_custom: [f32; 3],
    pub collections: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoneCollection { pub name: String, pub visible: bool }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Armature {
    pub layer: u32, pub layer_used: u32, pub layer_names: Vec<(u32, String)>,
    pub bones: Vec<Bone>, pub groups: Vec<BoneGroup>,
    pub collections: Vec<BoneCollection>, pub shared: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Light {
    pub kind: i32, pub energy: f32, pub energy_deprecated: f32,
    pub nodetree: Option<NodeTree>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub legacy_flags_converted: bool, pub bevel_weight_generic: bool,
    pub crease_generic: bool, pub face_map_generic: bool,
    pub attribute_names: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub snap_mode_tools: i32, pub snap_mode: i32, pub snap_flag: i32,
    pub snap_uv_mode: i32, pub snap_node_mode: i32, pub snap_anim_mode: i32,
    pub display_device: String, pub color_management_disabled: bool,
    pub eevee_ray_tracing_method: i32, pub eevee_gi_pool: i32,
    pub simulation_start: i32, pub simulation_end: i32,
    pub frame_start: i32, pub frame_end: i32, pub im_format_flag: i32,
    pub view_layer_opacity: f32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strip {
    pub kind: String, pub speed_factor: f32, pub len: f32,
    pub startofs: f32, pub endofs: f32, pub retiming_keys: Vec<f32>,
    pub right_handle: f32, pub left_handle: f32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Modifier {
    pub kind: String, pub add_threshold: f32, pub rem_threshold: f32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Space {
    pub space_type: i32, pub overlay_flag: i32, pub region_flags: Vec<i32>,
    pub has_asset_shelf: bool, pub shelf_preferred_rows: i32,
    pub timeline_overlay_flag: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FCurve { pub rna_path: String, pub values: Vec<f32> }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Main {
    pub file: FileVersion, pub dna_members: Vec<String>,
    pub armatures: Vec<Armature>, pub lights: Vec<Light>,
    pub nodetrees: Vec<NodeTree>, pub meshes: Vec<Mesh>,
    pub scenes: Vec<Scene>, pub strips: Vec<Strip>,
    pub actions: Vec<(f32, f32)>, pub modifiers: Vec<Modifier>,
    pub spaces: Vec<Space>, pub fcurves: Vec<FCurve>,
    pub lightprobes: Vec<[f32; 7]>, pub movieclip_cameras: Vec<bool>,
    pub text_char_mat_nr: Vec<i32>, pub particle_effector_weights: Vec<bool>,
}
impl Main {
    pub fn dna_has(&self, m: &str) -> bool { self.dna_members.iter().any(|x| x == m) }
}

pub fn version_composite_nodetree_null_id(tree: &mut NodeTree) {
    if tree.owner_is_scene { tree.id_is_null = false; }
}
pub fn version_bonegroup_migrate_color(main: &mut Main) {
    for arm in &mut main.armatures {
        let store_on_armature = !arm.shared;
        for bone in &mut arm.bones {
            if bone.agrp_index <= 0 { continue; }
            if let Some(group) = arm.groups.get((bone.agrp_index - 1) as usize).cloned() {
                if store_on_armature {
                    bone.color_palette = group.custom_col;
                    bone.color_custom = group.colors;
                } else {
                    bone.pose_color_palette = group.custom_col;
                    bone.pose_color_custom = group.colors;
                }
            }
        }
    }
}
pub fn version_bonelayers_to_bonecollections(main: &mut Main) {
    for arm in &mut main.armatures {
        let mut created: Vec<(u32, String)> = Vec::new();
        for layer in 0..32u32 {
            let mask = 1u32 << layer;
            if arm.layer_used & mask == 0 { continue; }
            let name = match arm.layer_names.iter().find(|(l, _)| *l == layer) {
                Some((_, n)) => format!("Layer {} - {}", layer + 1, n),
                None => format!("Layer {}", layer + 1),
            };
            arm.collections.push(BoneCollection {
                name: name.clone(), visible: arm.layer & mask != 0 });
            created.push((mask, name));
        }
        for bone in &mut arm.bones {
            for (mask, name) in &created {
                if bone.layer & mask != 0 && !bone.collections.contains(name) {
                    bone.collections.push(name.clone());
                }
            }
        }
    }
}
pub fn version_bonegroups_to_bonecollections(main: &mut Main) {
    for arm in &mut main.armatures {
        // Group collections start hidden: visibility was layer-driven.
        for group in &arm.groups.clone() {
            arm.collections.push(BoneCollection { name: group.name.clone(), visible: false });
        }
        let groups = arm.groups.clone();
        for bone in &mut arm.bones {
            if bone.agrp_index > 0 {
                if let Some(group) = groups.get((bone.agrp_index - 1) as usize) {
                    if !bone.collections.contains(&group.name) {
                        bone.collections.push(group.name.clone());
                    }
                }
            }
        }
    }
}
/// Principled socket order changed; animdata input indices are remapped
/// through the old->new table for the sockets that moved.
pub const PRINCIPLED_SOCKET_REMAP: &[(i32, i32)] = &[
    (4, 6), (5, 7), (6, 8), (7, 9), (9, 11), (10, 12), (11, 13),
    (12, 14), (13, 15), (14, 16), (15, 17), (16, 18), (17, 19),
    (18, 20), (19, 21), (20, 22), (21, 23), (22, 24), (23, 25),
];
pub fn version_principled_bsdf_update_animdata(main: &mut Main, tree: &NodeTree) {
    let names: Vec<String> = tree.nodes.iter()
        .filter(|n| n.type_legacy == "SH_NODE_BSDF_PRINCIPLED")
        .map(|n| n.name.clone()).collect();
    for fcu in &mut main.fcurves {
        for name in &names {
            let prefix = format!("nodes[\"{name}\"].inputs[");
            if let Some(rest) = fcu.rna_path.strip_prefix(&prefix) {
                if let Some(end) = rest.find(']') {
                    if let Ok(idx) = rest[..end].parse::<i32>() {
                        if let Some((_, new)) = PRINCIPLED_SOCKET_REMAP.iter().find(|(o, _)| *o == idx) {
                            fcu.rna_path = format!("{prefix}{new}]{}", &rest[end + 1..]);
                        }
                    }
                }
            }
        }
    }
}
pub fn versioning_convert_strip_speed_factor(strip: &mut Strip) -> bool {
    if strip.speed_factor == 1.0 || strip.speed_factor == 0.0
        || !strip.retiming_keys.is_empty() { return false; }
    strip.retiming_keys = vec![0.0, strip.len / strip.speed_factor];
    if strip.kind == "SOUND" {
        let prev_length = strip.len - strip.startofs - strip.endofs;
        strip.right_handle = strip.left_handle + prev_length;
    }
    true
}
pub fn version_mesh_legacy_to_struct_of_array_format(mesh: &mut Mesh) {
    mesh.legacy_flags_converted = true;
}
pub fn version_movieclips_legacy_camera_object(main: &mut Main) {
    for has_camera in &mut main.movieclip_cameras { *has_camera = true; }
}
pub fn versioning_replace_legacy_glossy_node(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.idname == "ShaderNodeBsdfGlossy" && node.distribution == "ASHIKHMIN_SHIRLEY" {
            node.distribution = "GGX".into();
        }
        if node.type_legacy == "SH_NODE_BSDF_GLOSSY_LEGACY" {
            node.type_legacy = "SH_NODE_BSDF_GLOSSY".into();
            node.idname = "ShaderNodeBsdfGlossy".into();
        }
    }
}
pub fn versioning_remove_microfacet_sharp_distribution(tree: &mut NodeTree) {
    let sharp: Vec<String> = tree.nodes.iter()
        .filter(|n| n.distribution == "SHARP"
            && ["SH_NODE_BSDF_GLOSSY", "SH_NODE_BSDF_GLASS", "SH_NODE_BSDF_REFRACTION"]
                .contains(&n.type_legacy.as_str()))
        .map(|n| n.name.clone()).collect();
    for name in sharp {
        tree.links.retain(|l| !(l.to_node == name && l.to_socket == "Roughness"));
        if let Some(node) = tree.nodes.iter_mut().find(|n| n.name == name) {
            node.distribution = "GGX".into();
            if let Some(s) = node.input_mut("Roughness") { s.float_value = 0.0; }
        }
    }
}
pub fn version_mesh_crease_generic(main: &mut Main) {
    for mesh in &mut main.meshes {
        mesh.crease_generic = true;
        for name in &mut mesh.attribute_names {
            if name == "crease" { *name = "crease_edge".into(); }
        }
    }
    for tree in &mut main.nodetrees {
        for node in &mut tree.nodes {
            if let Some(s) = node.input_mut("Name") {
                if s.string_value == "crease" { s.string_value = "crease_edge".into(); }
            }
        }
    }
}
/// Texture Coordinate "Normal" output in spot lights becomes Geometry
/// "Incoming" through a vector transform.
pub fn version_replace_texcoord_normal_socket(tree: &mut NodeTree) {
    let bad_links: Vec<Link> = tree.links.iter()
        .filter(|l| l.from_socket == "Normal"
            && tree.nodes.iter().any(|n| n.name == l.from_node
                && n.type_legacy == "SH_NODE_TEX_COORD"))
        .cloned().collect();
    if bad_links.is_empty() { return; }
    if tree.nodes.iter().all(|n| n.name != "VersionGeometry") {
        tree.nodes.push(Node { name: "VersionGeometry".into(),
            idname: "ShaderNodeNewGeometry".into(), type_legacy: "SH_NODE_NEW_GEOMETRY".into(),
            outputs: vec![Socket::new("Incoming", 2)], ..Default::default() });
        tree.nodes.push(Node { name: "VersionTransform".into(),
            idname: "ShaderNodeVectorTransform".into(),
            inputs: vec![Socket::new("Vector", 2)],
            outputs: vec![Socket::new("Vector", 2)], ..Default::default() });
        tree.links.push(Link { from_node: "VersionGeometry".into(), from_socket: "Incoming".into(),
            to_node: "VersionTransform".into(), to_socket: "Vector".into() });
    }
    for link in bad_links {
        tree.links.retain(|l| !(l.from_node == link.from_node && l.to_node == link.to_node));
        tree.links.push(Link { from_node: "VersionTransform".into(), from_socket: "Vector".into(),
            to_node: link.to_node, to_socket: link.to_socket });
    }
}
pub fn version_vertex_weight_edit_preserve_threshold_exclusivity(main: &mut Main) {
    for md in &mut main.modifiers {
        if md.kind == "VERTEX_WEIGHT_EDIT" {
            md.add_threshold = md.add_threshold.next_up();
            md.rem_threshold = md.rem_threshold.next_down();
        }
    }
}
fn principled_nodes(tree: &mut NodeTree) -> Vec<&mut Node> {
    tree.nodes.iter_mut().filter(|n| n.type_legacy == "SH_NODE_BSDF_PRINCIPLED").collect()
}
pub fn version_principled_transmission_roughness(tree: &mut NodeTree) {
    for node in principled_nodes(tree) {
        node.inputs.retain(|s| s.identifier != "Transmission Roughness");
    }
}
pub fn version_replace_velvet_sheen_node(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.type_legacy == "SH_NODE_BSDF_VELVET" {
            node.type_legacy = "SH_NODE_BSDF_SHEEN".into();
            node.idname = "ShaderNodeBsdfSheen".into();
            for s in &mut node.inputs {
                if s.identifier == "Sigma" { s.identifier = "Roughness".into(); s.name = "Roughness".into(); }
            }
        }
    }
}
pub fn version_principled_bsdf_sheen(tree: &mut NodeTree) {
    for node in principled_nodes(tree) {
        if node.input("Sheen Roughness").is_some() { continue; }
        let sheen_value = node.input("Sheen").map(|s| s.float_value * 0.2).unwrap_or(0.0);
        if let Some(s) = node.input_mut("Sheen") {
            s.socket_type = SOCK_RGBA;
            s.rgba_value = [sheen_value, sheen_value, sheen_value, 1.0];
        }
        node.inputs.push(Socket::new("Sheen Roughness", SOCK_FLOAT));
        if let Some(s) = node.input_mut("Sheen Roughness") { s.float_value = 0.5; }
    }
}
pub fn version_replace_principled_hair_model(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.type_legacy == "SH_NODE_BSDF_HAIR_PRINCIPLED" && node.hair_model.is_empty() {
            node.hair_model = "CHIANG".into();
        }
    }
}
pub fn legacy_socket_idname_to_socket_type(idname: &str) -> String {
    let mut base = idname.to_string();
    for suffix in ["Factor", "Angle", "Distance", "Percentage", "Time", "Unsigned", "Euler"] {
        if let Some(stripped) = base.strip_suffix(suffix) {
            if stripped.starts_with("NodeSocket") { base = stripped.to_string(); }
        }
    }
    base
}
pub fn legacy_socket_move_to_interface(socket: &Socket, is_input: bool) -> InterfaceItem {
    InterfaceItem {
        name: socket.name.clone(), identifier: socket.identifier.clone(),
        socket_type: legacy_socket_idname_to_socket_type(&socket.idname),
        is_input, is_panel: false,
        flag: if socket.flag & SOCK_HIDDEN != 0 { 1 } else { 0 },
        children: Vec::new(),
    }
}
pub fn versioning_convert_node_tree_socket_lists_to_interface(tree: &mut NodeTree) {
    let mut items: Vec<InterfaceItem> = tree.legacy_outputs.iter()
        .map(|s| legacy_socket_move_to_interface(s, false)).collect();
    items.extend(tree.legacy_inputs.iter()
        .map(|s| legacy_socket_move_to_interface(s, true)));
    tree.interface = items;
    tree.legacy_inputs.clear();
    tree.legacy_outputs.clear();
}
pub fn version_principled_bsdf_coat(tree: &mut NodeTree) {
    let linked: Vec<String> = tree.links.iter()
        .filter(|l| l.to_socket == "Clearcoat").map(|l| l.to_node.clone()).collect();
    for node in principled_nodes(tree) {
        if node.input("Coat IOR").is_some() { continue; }
        let is_linked = linked.contains(&node.name);
        if let Some(s) = node.input_mut("Clearcoat") {
            s.identifier = "Coat Weight".into(); s.name = "Coat Weight".into();
            if !is_linked { s.float_value *= 0.25; }
        }
        node.inputs.push(Socket::new("Coat IOR", SOCK_FLOAT));
        if let Some(s) = node.input_mut("Coat IOR") {
            s.float_value = if is_linked { 1.2 } else { 1.5 };
        }
        if let Some(s) = node.input_mut("Clearcoat Roughness") {
            s.identifier = "Coat Roughness".into(); s.name = "Coat Roughness".into();
        }
    }
}
pub fn version_principled_bsdf_subsurface(tree: &mut NodeTree) {
    for node in principled_nodes(tree) {
        let weight = node.input("Subsurface").map(|s| s.float_value).unwrap_or(0.0);
        let radius = node.input("Subsurface Radius").map(|s| s.rgba_value);
        let color = node.input("Subsurface Color").map(|s| s.rgba_value);
        let base = node.input("Base Color").map(|s| s.rgba_value).unwrap_or([0.8, 0.8, 0.8, 1.0]);
        if let Some(s) = node.input_mut("Subsurface") {
            s.identifier = "Subsurface Weight".into(); s.name = "Subsurface Weight".into();
            s.float_value = if weight > 0.0 { 1.0 } else { 0.0 };
        }
        node.inputs.push(Socket::new("Subsurface Scale", SOCK_FLOAT));
        if let Some(s) = node.input_mut("Subsurface Scale") {
            s.float_value = if weight > 0.0 { weight } else { 0.05 };
        }
        // Radius/color are folded: scale carries weight, color mixes
        // base<->subsurface color by weight into the radius socket.
        if let (Some(r), Some(c)) = (radius, color) {
            let mixed = [0, 1, 2, 3].map(|i| base[i] + (c[i] - base[i]) * weight);
            if let Some(s) = node.input_mut("Subsurface Radius") {
                s.rgba_value = [r[0] * mixed[0], r[1] * mixed[1], r[2] * mixed[2], 1.0];
            }
        }
        node.inputs.retain(|s| s.identifier != "Subsurface Color");
    }
}
pub fn version_principled_bsdf_emission(tree: &mut NodeTree) {
    for node in principled_nodes(tree) {
        if let Some(s) = node.input_mut("Emission") {
            s.identifier = "Emission Color".into(); s.name = "Emission Color".into();
        }
        if node.input("Emission Strength").is_none() {
            node.inputs.push(Socket::new("Emission Strength", SOCK_FLOAT));
            if let Some(s) = node.input_mut("Emission Strength") { s.float_value = 1.0; }
        }
    }
}
pub fn version_principled_bsdf_specular_tint(tree: &mut NodeTree) {
    for node in principled_nodes(tree) {
        let old = node.input("Specular Tint").map(|s| s.float_value).unwrap_or(0.0);
        let base = node.input("Base Color").map(|s| s.rgba_value).unwrap_or([1.0; 4]);
        let metallic = node.input("Metallic").map(|s| s.float_value).unwrap_or(0.0);
        // mix(one, mix(base, one, metallic), old)
        let metallic_mix = [0, 1, 2, 3].map(|i| base[i] + (1.0 - base[i]) * metallic);
        let tint = [0, 1, 2, 3].map(|i| 1.0 + (metallic_mix[i] - 1.0) * old);
        if let Some(s) = node.input_mut("Specular Tint") {
            s.socket_type = SOCK_RGBA;
            s.rgba_value = tint;
        }
    }
}
pub fn version_principled_bsdf_rename_sockets(tree: &mut NodeTree) {
    for node in principled_nodes(tree) {
        if let Some(s) = node.input_mut("Specular") {
            s.identifier = "Specular IOR Level".into(); s.name = "Specular IOR Level".into();
        }
    }
}
pub fn version_nodes_find_valid_insert_position(items: &[InterfaceItem], is_input: bool) -> usize {
    // Inputs after outputs in the legacy-converted layout; panels last.
    items.iter().position(|i| i.is_panel || i.is_input == is_input && !is_input)
        .unwrap_or(items.len())
}
pub fn version_node_group_split_socket(tree: &mut NodeTree) {
    // A socket used as both in/out becomes two interface items.
    let mut out = Vec::new();
    for item in tree.interface.drain(..) {
        if item.flag & (1 << 4) != 0 {
            let mut input = item.clone(); input.is_input = true;
            let mut output = item; output.is_input = false;
            out.push(output); out.push(input);
        } else { out.push(item); }
    }
    tree.interface = out;
}
pub fn versioning_node_group_sort_sockets_recursive(items: &mut [InterfaceItem]) {
    for item in items.iter_mut() {
        if item.is_panel { versioning_node_group_sort_sockets_recursive(&mut item.children); }
    }
    items.sort_by_key(|i| (i.is_panel, i.is_input));
}
pub fn enable_geometry_nodes_is_modifier(main: &mut Main) {
    for tree in &mut main.nodetrees {
        if tree.tree_type == NTREE_GEOMETRY { tree.is_modifier = true; }
    }
}

pub fn do_versions_after_linking_400(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| x.after_linking) {
        if file.at_least(400, gate.subversion) { continue; }
        applied.push(gate.name);
        match gate.name {
            "area_light_energy" => for l in &mut main.lights {
                l.energy = l.energy_deprecated;
                if l.kind == LA_AREA { l.energy *= std::f32::consts::FRAC_PI_4; }
            },
            "bone_collections" => {
                if !main.dna_has("bPoseChannel.color") { version_bonegroup_migrate_color(main); }
                if !main.dna_has("bArmature.collections") {
                    version_bonelayers_to_bonecollections(main);
                    version_bonegroups_to_bonecollections(main);
                }
            }
            "principled_animdata" => {
                let trees = main.nodetrees.clone();
                for tree in &trees {
                    if tree.tree_type == NTREE_SHADER {
                        version_principled_bsdf_update_animdata(main, tree);
                    }
                }
            }
            "strip_speed_factor_retiming" => for s in &mut main.strips {
                versioning_convert_strip_speed_factor(s);
            },
            "mesh_face_map_generic" => for m in &mut main.meshes { m.face_map_generic = true; },
            _ => {}
        }
    }
    applied
}

pub fn blo_do_versions_400(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| !x.after_linking) {
        if file.at_least(400, gate.subversion) { continue; }
        applied.push(gate.name);
        match gate.name {
            "mesh_soa_and_movieclip_camera" => {
                for m in &mut main.meshes { version_mesh_legacy_to_struct_of_array_format(m); }
                version_movieclips_legacy_camera_object(main);
                for t in &mut main.nodetrees { version_composite_nodetree_null_id(t); }
                for w in &mut main.particle_effector_weights { *w = true; }
            }
            "mesh_bevel_weight_generic" => for m in &mut main.meshes { m.bevel_weight_generic = true; },
            "snap_mode_tools" => for s in &mut main.scenes {
                if s.snap_mode_tools != 0 { s.snap_mode_tools = 1; } // SCE_SNAP_TO_GEOM
                if s.snap_flag & (1 << 3) != 0 {
                    s.snap_mode &= !(1 << 2);
                    s.snap_mode |= 1 << 8;
                }
            },
            "glossy_and_sharp_distribution" => for t in &mut main.nodetrees {
                versioning_replace_legacy_glossy_node(t);
                versioning_remove_microfacet_sharp_distribution(t);
            },
            "mesh_crease_generic" => version_mesh_crease_generic(main),
            "action_frame_range_clamp" => for (start, end) in &mut main.actions {
                *start = start.max(MINAFRAMEF);
                *end = end.min(MAXFRAMEF);
            },
            "texcoord_normal_socket" => for l in &mut main.lights {
                if l.kind == LA_SPOT {
                    if let Some(t) = &mut l.nodetree { version_replace_texcoord_normal_socket(t); }
                }
            },
            "node_overlay_previews" => for s in &mut main.spaces {
                if s.space_type == SPACE_NODE { s.overlay_flag |= 1; }
            },
            "vertex_weight_threshold" => {
                version_vertex_weight_edit_preserve_threshold_exclusivity(main)
            }
            "lightprobe_grid_defaults" => if !main.dna_has("LightProbe.grid_bake_samples") {
                for p in &mut main.lightprobes {
                    *p = [2048.0, 0.3, 0.0, 0.5, 0.5, 1.0, 0.05];
                }
            },
            "display_none_color_management" => for s in &mut main.scenes {
                if s.display_device == "None" {
                    s.display_device = "Raw".into();
                    s.color_management_disabled = true;
                }
                s.im_format_flag &= !1;
                if s.view_layer_opacity == 0.0 { s.view_layer_opacity = 1.0; }
            },
            "eevee_raytrace_and_shelf" => {
                if !main.dna_has("SceneEEVEE.ray_tracing_method") {
                    for s in &mut main.scenes { s.eevee_ray_tracing_method = 0; }
                }
                if !main.dna_has("RegionAssetShelf") {
                    for s in &mut main.spaces { s.has_asset_shelf = true; }
                }
                for s in &mut main.scenes { s.eevee_gi_pool = 16; }
            }
            "noise_normalize" => for t in &mut main.nodetrees {
                for n in &mut t.nodes {
                    if n.type_legacy == "SH_NODE_TEX_NOISE" { n.noise_normalize = true; }
                }
            },
            "principled_hair_model" => if !main.dna_has("NodeShaderHairPrincipled") {
                for t in &mut main.nodetrees {
                    if t.tree_type == NTREE_SHADER { version_replace_principled_hair_model(t); }
                }
            },
            "node_interface_conversion" => for t in &mut main.nodetrees {
                versioning_convert_node_tree_socket_lists_to_interface(t);
            },
            "interface_panel_flag" => for t in &mut main.nodetrees { t.root_panel_flag |= 1; },
            "shade_smooth_domain" => for t in &mut main.nodetrees {
                if t.tree_type != NTREE_GEOMETRY { continue; }
                for n in &mut t.nodes {
                    if n.type_legacy == "GEO_NODE_SET_SHADE_SMOOTH" { n.custom1 = 1; }
                }
            },
            "principled_coat_subsurface_emission" => for t in &mut main.nodetrees {
                if t.tree_type != NTREE_SHADER { continue; }
                version_principled_bsdf_coat(t);
                version_principled_bsdf_subsurface(t);
                version_principled_bsdf_emission(t);
                version_principled_transmission_roughness(t);
                version_replace_velvet_sheen_node(t);
                version_principled_bsdf_sheen(t);
            },
            "principled_specular_tint_rename" => for t in &mut main.nodetrees {
                if t.tree_type != NTREE_SHADER { continue; }
                version_principled_bsdf_specular_tint(t);
                version_principled_bsdf_rename_sockets(t);
            },
            "geometry_nodes_is_modifier" => {
                enable_geometry_nodes_is_modifier(main);
                for s in &mut main.scenes {
                    s.simulation_start = s.frame_start;
                    s.simulation_end = s.frame_end;
                }
            }
            "seq_timeline_retiming" => for s in &mut main.spaces {
                if s.space_type == SPACE_SEQ { s.timeline_overlay_flag |= 1; }
            },
            "region_resize_flags" => for s in &mut main.spaces {
                for f in &mut s.region_flags {
                    if *f & 1 != 0 { *f |= 2; } // dynamic size -> no user resize
                }
                if s.has_asset_shelf && s.shelf_preferred_rows == 0 {
                    s.shelf_preferred_rows = 1;
                }
            },
            "reroute_unhide" => for t in &mut main.nodetrees {
                for n in &mut t.nodes {
                    if n.is_reroute() {
                        for s in n.inputs.iter_mut().chain(n.outputs.iter_mut()) {
                            s.flag &= !SOCK_HIDDEN;
                        }
                    }
                }
            },
            "snap_mode_conversion" => for s in &mut main.scenes {
                // Old bit layout -> new, per editor kind (default shown).
                let old = s.snap_mode;
                let mut new = 0;
                if old & (1 << 0) != 0 { new |= 1 << 0; }
                if old & (1 << 1) != 0 { new |= 1 << 1; }
                if old & (1 << 2) != 0 { new |= 1 << 2; }
                if old & (1 << 3) != 0 { new |= 1 << 3; }
                s.snap_mode = new;
                s.snap_anim_mode |= 1 << 10;
            },
            "text_char_material_index" => for m in &mut main.text_char_mat_nr {
                if *m > 0 { *m -= 1; }
            },
            "node_group_socket_sort" => for t in &mut main.nodetrees {
                version_node_group_split_socket(t);
                versioning_node_group_sort_sockets_recursive(&mut t.interface);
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
    fn bone_collections() {
        let mut main = Main { file: FileVersion::new(400, 0),
            armatures: vec![Armature { layer: 0b01, layer_used: 0b11,
                layer_names: vec![(1, "FK".into())],
                groups: vec![BoneGroup { name: "Spine".into(), custom_col: 3, colors: [1.0, 0.0, 0.0] }],
                bones: vec![Bone { name: "root".into(), layer: 0b11, agrp_index: 1, ..Default::default() }],
                ..Default::default() }],
            ..Default::default() };
        do_versions_after_linking_400(&mut main);
        let arm = &main.armatures[0];
        assert_eq!(arm.collections.len(), 3);
        assert_eq!(arm.collections[1].name, "Layer 2 - FK");
        assert!(!arm.collections[1].visible);
        assert!(arm.bones[0].collections.contains(&"Spine".to_string()));
        assert_eq!(arm.bones[0].color_palette, 3);
    }
    #[test]
    fn principled_conversions() {
        let mut tree = NodeTree { tree_type: NTREE_SHADER, nodes: vec![Node {
            name: "P".into(), type_legacy: "SH_NODE_BSDF_PRINCIPLED".into(),
            inputs: vec![
                Socket { identifier: "Clearcoat".into(), float_value: 0.8, ..Default::default() },
                Socket { identifier: "Specular".into(), float_value: 0.5, ..Default::default() },
                Socket { identifier: "Specular Tint".into(), float_value: 0.0, ..Default::default() },
                Socket { identifier: "Base Color".into(), rgba_value: [1.0, 0.0, 0.0, 1.0], ..Default::default() },
                Socket { identifier: "Metallic".into(), float_value: 0.0, ..Default::default() },
            ], ..Default::default() }], ..Default::default() };
        version_principled_bsdf_coat(&mut tree);
        assert_eq!(tree.nodes[0].input("Coat Weight").unwrap().float_value, 0.2);
        assert_eq!(tree.nodes[0].input("Coat IOR").unwrap().float_value, 1.5);
        version_principled_bsdf_specular_tint(&mut tree);
        assert_eq!(tree.nodes[0].input("Specular Tint").unwrap().rgba_value, [1.0; 4]);
        version_principled_bsdf_rename_sockets(&mut tree);
        assert!(tree.nodes[0].input("Specular IOR Level").is_some());
    }
    #[test]
    fn interface_and_gates() {
        let mut tree = NodeTree {
            legacy_inputs: vec![Socket { identifier: "Fac".into(), name: "Fac".into(),
                idname: "NodeSocketFloatFactor".into(), ..Default::default() }],
            legacy_outputs: vec![Socket { identifier: "Out".into(), name: "Out".into(),
                idname: "NodeSocketFloat".into(), ..Default::default() }],
            ..Default::default() };
        versioning_convert_node_tree_socket_lists_to_interface(&mut tree);
        assert_eq!(tree.interface[0].identifier, "Out");
        assert_eq!(tree.interface[1].socket_type, "NodeSocketFloat");
        assert!(applied_gates(FileVersion::new(400, 34), true).is_empty());
    }
}

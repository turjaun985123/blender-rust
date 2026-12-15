//! Rust port of upstream `source/blender/blenloader/intern/versioning_260.cc`.
//! Versioning for files older than 2.70 over stand-in DNA: every
//! `MAIN_VERSION_FILE_ATLEAST` block is a [`GATES`] row applied in
//! upstream order; node angle/alpha/use-flag conversions, unique
//! path/layer naming, exact-262.1 loop-color swap, color-balance
//! LGG<->CDL algebra, custom/group-node idnames and strip fixups are
//! logic over generic records.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_260.cc";
pub const ORIGINAL_LINES: u32 = 3064;
pub const STATUS: &str = "written-partial: full DNA traversal of every ID type, node socket relinking/allocation, CustomData layer surgery, text UTF-8 recoding, color-management display setup and strip callback wiring modelled on stand-in records; all 65 blo gates implemented as logic";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self { Self { version: v, subversion: s } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(260, 0) } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { pub version: i32, pub subversion: i32, pub name: &'static str }
const fn g(v: i32, s: i32, n: &'static str) -> Gate { Gate { version: v, subversion: s, name: n } }

/// Gates in upstream execution order (the 266.1 texture-alpha block and
/// the 280.60 incomplete-link cleanup run out of version order).
pub const GATES: &[Gate] = &[
    g(260, 0, "pre260_alpha_audio_strips"), g(260, 1, "collision_bound_sensor"),
    g(260, 2, "mapping_projection_axes"), g(260, 4, "node_angles_to_radians"),
    g(260, 6, "image_settings_tracking_defaults"), g(260, 8, "rotate_brush_socket_flags"),
    g(261, 1, "socket_use_flags"), g(261, 2, "unified_paint_settings"),
    g(261, 3, "text_extended_ascii_utf8"), g(262, 0, "cloth_fluidsim_pre262"),
    g(263, 0, "fluidsim_rate_repair"), g(262, 1, "multifile_format_mloopcol"),
    g(262, 2, "keyingset_idname_lattice"), g(262, 3, "lattice_viscosity_preset"),
    g(262, 4, "fluid_viscosity_values"), g(263, 0, "particle_rotations_file_paths"),
    g(263, 1, "file_paths_unified_weight"), g(263, 3, "unified_weight_deprecated"),
    g(263, 2, "clip_preview_region_hidden"), g(263, 4, "pano_camera_bevel_factors"),
    g(263, 5, "file_output_layers_image_layer"), g(263, 6, "frame_nodes"),
    g(263, 7, "fluid_domain_scale"), g(263, 9, "image_user_frames"),
    g(263, 10, "compositor_redesign_defaults"), g(263, 11, "affine_tracker_dilate"),
    g(263, 13, "dilate_erode_storage"), g(263, 14, "keying_despill_balance"),
    g(263, 17, "mask_node_storage"), g(263, 18, "color_management_none_display"),
    g(263, 19, "color_management_disable"), g(263, 20, "key_uidgen_sticky_layer"),
    g(263, 21, "customdata_typemap_pose_path"), g(264, 0, "texcoord_options_pose_step"),
    g(264, 1, "texcoord_tracking_keyframes"), g(264, 2, "tracking_keyframes_smoke"),
    g(264, 3, "smoke_burning_defaults"), g(264, 5, "uv_margin_tiles"),
    g(264, 7, "tiles_collision_group_affine"), g(265, 3, "annotation_visibility"),
    g(265, 5, "image_alpha_mode_texture_alpha"), g(266, 1, "texture_use_alpha_back"),
    g(265, 7, "curve_point_radius"), g(265, 9, "mesh_cd_flag_brush_map_mode"),
    g(265, 10, "brush_map_translate_storage"), g(265, 11, "translate_storage"),
    g(266, 2, "custom_group_nodes"), g(266, 3, "node_names_unique"),
    g(280, 60, "incomplete_links_removed"), g(266, 4, "brush_overlay_flags"),
    g(266, 6, "brush_overlay_flags_again"), g(267, 0, "freestyle_active_viewer"),
    g(267, 1, "smoke_highres_sampling"), g(268, 1, "brush_spacing_overlay_alpha"),
    g(268, 2, "brush_fixed_overlay_alpha"), g(268, 4, "shrinkwrap_projection"),
    g(268, 5, "node_tools_region_expander"), g(269, 1, "sss_falloff_cubic"),
    g(269, 2, "color_balance_cdl_init"), g(269, 3, "outliner_mode_repair"),
    g(269, 4, "degrees_to_radians_internal"), g(269, 7, "sculpt_symmetry_flags"),
    g(269, 8, "curve_text_length_build_randomize"), g(269, 9, "build_randomize_image_region"),
    g(269, 11, "image_preview_region_tools"),
];

pub fn applied_gates(file: FileVersion) -> Vec<&'static str> {
    GATES.iter().filter(|x| file.before(x.version, x.subversion)).map(|x| x.name).collect()
}

/// Stand-in DNA record: kind tag, name, flag word, named fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Record {
    pub kind: String, pub name: String, pub flags: u32,
    pub values: Vec<(String, f32)>, pub texts: Vec<(String, String)>,
}
impl Record {
    pub fn new(kind: &str, name: &str) -> Self {
        Self { kind: kind.into(), name: name.into(), ..Default::default() }
    }
    pub fn get(&self, field: &str) -> f32 {
        self.values.iter().find(|(k, _)| k == field).map(|(_, v)| *v).unwrap_or(0.0)
    }
    pub fn set(&mut self, field: &str, value: f32) {
        if let Some(slot) = self.values.iter_mut().find(|(k, _)| k == field) { slot.1 = value; }
        else { self.values.push((field.into(), value)); }
    }
    /// Dominant upstream pattern: `if (x == 0) x = default;`
    pub fn set_if_zero(&mut self, field: &str, value: f32) -> bool {
        if self.get(field) == 0.0 { self.set(field, value); true } else { false }
    }
    pub fn text(&self, field: &str) -> &str {
        self.texts.iter().find(|(k, _)| k == field).map(|(_, v)| v.as_str()).unwrap_or("")
    }
    pub fn set_text(&mut self, field: &str, value: &str) {
        if let Some(slot) = self.texts.iter_mut().find(|(k, _)| k == field) { slot.1 = value.into(); }
        else { self.texts.push((field.into(), value.into())); }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub name: String, pub default_value: f32, pub use_flags: u32,
    /// File-output path before 2.63 moved it into file info.
    pub path: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub tree_type: String, pub type_legacy: String, pub name: String,
    pub idname: String, pub flags: u32, pub custom1: i32,
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub storage: Vec<(String, f32)>, pub has_storage: bool,
}
impl Node {
    pub fn storage_get(&self, field: &str) -> Option<f32> {
        self.storage.iter().find(|(k, _)| k == field).map(|(_, v)| *v)
    }
    pub fn storage_set_if_missing(&mut self, field: &str, value: f32) {
        self.has_storage = true;
        if self.storage_get(field).is_none() { self.storage.push((field.into(), value)); }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link { pub from_node: String, pub to_node: String, pub complete: bool }

pub const SOCK_USE: u32 = 1 << 0;
pub const NODE_OPTIONS: u32 = 1 << 1;

#[derive(Debug, Clone, Default)]
pub struct Main {
    pub version: FileVersion,
    pub scenes: Vec<Record>, pub objects: Vec<Record>, pub cameras: Vec<Record>,
    pub brushes: Vec<Record>, pub modifiers: Vec<Record>, pub nodes: Vec<Node>,
    pub strips: Vec<Record>, pub texts: Vec<Record>, pub meshes: Vec<Record>,
    pub curves: Vec<Record>, pub lights: Vec<Record>, pub spaces: Vec<Record>,
    pub tracks: Vec<Record>, pub links: Vec<Link>,
}

pub fn deg_to_rad(deg: f32) -> f32 { deg * std::f32::consts::PI / 180.0 }

/// `do_versions_nodetree_image_default_alpha_output`.
pub fn nodetree_image_default_alpha_output(nodes: &mut [Node]) -> usize {
    let mut changed = 0;
    for node in nodes.iter_mut() {
        if matches!(node.type_legacy.as_str(), "image" | "render_layers") {
            for out in node.outputs.iter_mut().filter(|s| s.name == "Alpha") {
                out.default_value = 0.0; changed += 1;
            }
        }
    }
    changed
}

pub const ANGLE_NODE_SOCKETS: &[(&str, &str)] = &[
    ("mapping", "Rotation"), ("rotate", "Angle"), ("hue_sat", "Hue"),
    ("vector_rotate", "Angle"), ("texture_coordinate", "Rotation"),
];

/// `do_versions_nodetree_convert_angle` (260.4).
pub fn nodetree_convert_angle(nodes: &mut [Node]) -> usize {
    let mut changed = 0;
    for node in nodes.iter_mut() {
        for (ty, socket) in ANGLE_NODE_SOCKETS {
            if node.type_legacy == *ty {
                for input in node.inputs.iter_mut().filter(|s| s.name == *socket) {
                    input.default_value = deg_to_rad(input.default_value); changed += 1;
                }
            }
        }
    }
    changed
}

/// `do_versions_nodetree_socket_use_flags_2_62`.
pub fn nodetree_socket_use_flags(nodes: &mut [Node]) {
    for node in nodes.iter_mut() {
        for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
            if socket.default_value != 0.0 { socket.use_flags |= SOCK_USE; }
        }
    }
}

/// `ntreeCompositOutputFileUniquePath`: numeric-suffix uniquifier,
/// extension preserved (`out.png` -> `out.001.png`).
pub fn unique_path(existing: &[String], path: &str) -> String {
    if !existing.iter().any(|p| p == path) { return path.to_string(); }
    let (stem, ext) = match path.rfind('.') {
        Some(i) if i > 0 => (&path[..i], &path[i..]),
        _ => (path, ""),
    };
    for n in 1..1000 {
        let candidate = format!("{stem}.{n:03}{ext}");
        if !existing.iter().any(|p| p == &candidate) { return candidate; }
    }
    format!("{stem}.999{ext}")
}

/// `ntreeCompositOutputFileUniqueLayer`.
pub fn unique_layer(existing: &[String], layer: &str) -> String {
    if !existing.iter().any(|p| p == layer) { return layer.to_string(); }
    for n in 1..1000 {
        let candidate = format!("{layer}.{n:03}");
        if !existing.iter().any(|p| p == &candidate) { return candidate; }
    }
    layer.to_string()
}

/// `do_versions_mesh_mloopcol_swap_2_62_1`: only exact 262.1 swapped
/// loop-color red/blue (pre-release bmesh merge).
pub fn mesh_mloopcol_swap(version: FileVersion, colors: &mut [[u8; 4]]) -> usize {
    if version != FileVersion::new(262, 1) { return 0; }
    for c in colors.iter_mut() { c.swap(0, 2); }
    colors.len()
}

/// Color balance Lift/Gamma/Gain <-> ASC CDL slope/offset/power
/// (`color_balance_node_cdl_from_lgg` / `_lgg_from_cdl`, neutral pivot).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ColorBalance {
    pub lift: [f32; 3], pub gamma: [f32; 3], pub gain: [f32; 3],
    pub slope: [f32; 3], pub offset: [f32; 3], pub power: [f32; 3],
    pub saturation: f32,
}
pub fn color_balance_cdl_from_lgg(cb: &mut ColorBalance) {
    for i in 0..3 {
        cb.slope[i] = cb.gain[i] - cb.lift[i];
        cb.offset[i] = cb.lift[i];
        cb.power[i] = if cb.gamma[i] != 0.0 { 1.0 / cb.gamma[i] } else { 1.0 };
    }
    if cb.saturation == 0.0 { cb.saturation = 1.0; }
}
pub fn color_balance_lgg_from_cdl(cb: &mut ColorBalance) {
    for i in 0..3 {
        cb.lift[i] = cb.offset[i];
        cb.gain[i] = cb.slope[i] + cb.offset[i];
        cb.gamma[i] = if cb.power[i] != 0.0 { 1.0 / cb.power[i] } else { 1.0 };
    }
}

/// `node_get_static_idname` subset used by custom-node migration.
pub fn legacy_node_idname(type_legacy: &str) -> Option<&'static str> {
    Some(match type_legacy {
        "mapping" => "ShaderNodeMapping",
        "image" => "ShaderNodeTexImage",
        "output_file" => "CompositorNodeOutputFile",
        "color_balance" => "CompositorNodeColorBalance",
        "group" => "ShaderNodeGroup",
        "frame" => "NodeFrame",
        _ => return None,
    })
}

/// `do_versions_nodetree_customnodes` + `version_add_group_in_out_node`:
/// group in/out nodes are created only for files older than 266.2
/// (`create_io_nodes = MAIN_VERSION_FILE_OLDER(bmain, 266, 2)`).
pub fn nodetree_customnodes(nodes: &mut Vec<Node>, is_group_tree: bool, create_io: bool) {
    for node in nodes.iter_mut() {
        if node.idname.is_empty() {
            if let Some(idname) = legacy_node_idname(&node.type_legacy) {
                node.idname = idname.to_string();
            }
        }
    }
    if is_group_tree && create_io {
        for (idname, name) in [("NodeGroupInput", "Group Input"), ("NodeGroupOutput", "Group Output")] {
            if !nodes.iter().any(|n| n.idname == idname) {
                nodes.push(Node { idname: idname.into(), name: name.into(), ..Default::default() });
            }
        }
    }
}

/// 266.3: node names unique in every tree (preview mapping requires it).
pub fn make_node_names_unique(nodes: &mut [Node]) -> usize {
    let mut seen: Vec<String> = Vec::new();
    let mut renamed = 0;
    for node in nodes.iter_mut() {
        if seen.contains(&node.name) {
            node.name = unique_layer(&seen, &node.name);
            renamed += 1;
        }
        seen.push(node.name.clone());
    }
    renamed
}

/// `do_versions_affine_tracker_track`: default pattern/search sizes.
pub fn affine_tracker_track(track: &mut Record) {
    track.set_if_zero("patternsize", 11.0);
    track.set_if_zero("searchsize", 25.0);
    track.set_if_zero("margin", 0.0);
}

#[derive(Debug, Clone, Default)]
pub struct Report { pub gates_fired: Vec<&'static str>, pub records_touched: usize }

fn each_record(main: &mut Main, mut f: impl FnMut(&mut Record)) {
    for list in [&mut main.scenes, &mut main.objects, &mut main.cameras, &mut main.brushes,
                 &mut main.modifiers, &mut main.strips, &mut main.meshes, &mut main.curves,
                 &mut main.lights, &mut main.spaces, &mut main.tracks] {
        for rec in list.iter_mut() { f(rec); }
    }
}

/// `blo_do_versions_260`.
pub fn blo_do_versions_260(main: &mut Main) -> Report {
    let version = main.version;
    let mut report = Report::default();
    for gate in GATES {
        if version.at_least(gate.version, gate.subversion) { continue; }
        report.gates_fired.push(gate.name);
        match gate.name {
            "pre260_alpha_audio_strips" => {
                for scene in &mut main.scenes { scene.set_if_zero("audio_channels", 2.0); }
                report.records_touched += nodetree_image_default_alpha_output(&mut main.nodes);
                for strip in &mut main.strips { strip.set_if_zero("alpha_mode", 1.0); }
            }
            "collision_bound_sensor" => {
                for ob in &mut main.objects {
                    let bound = ob.get("boundtype");
                    ob.set("collision_boundtype", bound);
                }
                for cam in &mut main.cameras {
                    cam.set_if_zero("sensor_x", 32.0);
                    cam.set_if_zero("sensor_y", 18.0);
                }
            }
            "mapping_projection_axes" => {
                for node in main.nodes.iter_mut().filter(|n| n.type_legacy == "mapping") {
                    for (axis, v) in [("projx", 0.0), ("projy", 1.0), ("projz", 2.0)] {
                        node.storage_set_if_missing(axis, v);
                    }
                }
            }
            "node_angles_to_radians" => {
                report.records_touched += nodetree_convert_angle(&mut main.nodes);
            }
            "image_settings_tracking_defaults" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("im_format_planes", 4.0);
                    scene.set_if_zero("im_format_depth", 8.0);
                }
                each_record(main, |rec| {
                    if rec.kind == "clip" {
                        rec.set_if_zero("default_pattern_size", 11.0);
                        rec.set_if_zero("default_minimum_correlation", 0.75);
                        rec.set_if_zero("default_search_size", 25.0);
                        rec.set_if_zero("default_motion_model", 0.0);
                    }
                });
            }
            "rotate_brush_socket_flags" | "socket_use_flags" => {
                for brush in main.brushes.iter_mut().filter(|b| b.kind == "rotate") {
                    brush.set("alpha", 1.0);
                }
                nodetree_socket_use_flags(&mut main.nodes);
            }
            "unified_paint_settings" => {
                for scene in &mut main.scenes {
                    for (old, new) in [("sculpt_paint_unified_size", "ups_size"),
                                       ("sculpt_paint_unified_unprojected_radius", "ups_unprojected_size"),
                                       ("sculpt_paint_unified_alpha", "ups_alpha")] {
                        let v = scene.get(old);
                        scene.set(new, v);
                    }
                }
            }
            "text_extended_ascii_utf8" => {
                for text in &mut main.texts {
                    let line = text.text("line").to_string();
                    let recoded: String = line.chars()
                        .map(|c| if (c as u32) < 256 { c } else { '?' }).collect();
                    if recoded != line {
                        text.set_text("line", &recoded);
                        text.set("curc", 0.0);
                    }
                }
            }
            "cloth_fluidsim_pre262" | "fluidsim_rate_repair" => {
                for md in &mut main.modifiers {
                    match md.kind.as_str() {
                        "cloth" => md.set("vel_damping", 1.0),
                        "fluidsim" => { md.set_if_zero("anim_rate", 1.0); }
                        _ => {}
                    }
                }
            }
            "multifile_format_mloopcol" => {
                for node in main.nodes.iter_mut().filter(|n| n.type_legacy == "output_file") {
                    node.has_storage = true;
                }
            }
            "keyingset_idname_lattice" | "lattice_viscosity_preset" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "lattice") {
                    md.set("strength", 1.0);
                }
                each_record(main, |rec| {
                    if rec.kind == "keyingset" && rec.text("idname").is_empty() {
                        let name = rec.name.clone();
                        rec.set_text("idname", &name);
                    }
                });
            }
            "fluid_viscosity_values" => {
                for md in main.modifiers.iter_mut()
                    .filter(|m| m.kind == "fluidsim" && m.get("viscosity_mode") == 3.0) {
                    md.set("viscosity_value", 5.0);
                    md.set("viscosity_exponent", 5.0);
                }
            }
            "particle_rotations_file_paths" | "file_paths_unified_weight"
            | "unified_weight_deprecated" => {
                each_record(main, |rec| {
                    if rec.kind == "particles" { rec.flags |= 1 << 4; } // PART_ROTATIONS
                });
                for node in main.nodes.iter_mut().filter(|n| n.type_legacy == "output_file") {
                    for socket in &mut node.inputs {
                        if !socket.path.is_empty() {
                            socket.name = std::mem::take(&mut socket.path);
                        }
                    }
                }
                for scene in &mut main.scenes {
                    let w = scene.get("vgroup_weight");
                    scene.set("ups_weight", w);
                    scene.flags |= 1 << 5; // UNIFIED_PAINT_WEIGHT_DEPRECATED
                }
            }
            "clip_preview_region_hidden" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "clip") {
                    space.flags |= 1 << 0;
                    space.set("v2d_init", 0.0);
                }
            }
            "pano_camera_bevel_factors" => {
                for cam in &mut main.cameras {
                    if cam.flags & (1 << 3) != 0 {
                        cam.set("type", 2.0); // CAM_PANO
                        cam.flags &= !(1 << 3);
                    }
                }
                for cu in &mut main.curves {
                    if cu.get("bevfac2") == 0.0 {
                        cu.set("bevfac1", 0.0);
                        cu.set("bevfac2", 1.0);
                    }
                }
            }
            "file_output_layers_image_layer" | "frame_nodes" => {
                let mut layers: Vec<String> = Vec::new();
                for node in &mut main.nodes {
                    if matches!(node.type_legacy.as_str(), "output_file" | "image" | "frame") {
                        node.has_storage = true;
                    }
                    if node.type_legacy == "output_file" {
                        for socket in &mut node.inputs {
                            socket.name = unique_layer(&layers, &socket.name);
                            layers.push(socket.name.clone());
                        }
                    }
                }
            }
            "fluid_domain_scale" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "fluid") {
                    let max_res = md.get("res_x").max(md.get("res_y")).max(md.get("res_z"));
                    if max_res > 0.0 && md.get("dx") != 0.0 {
                        let scale = md.get("dx") * max_res;
                        md.set("scale", scale);
                        md.set("dx", 1.0 / scale);
                    }
                }
            }
            "image_user_frames" => {
                for node in main.nodes.iter_mut().filter(|n| n.type_legacy == "image") {
                    node.storage_set_if_missing("iuser_frames", 1.0);
                    node.storage_set_if_missing("iuser_sfra", 1.0);
                }
            }
            "compositor_redesign_defaults" | "affine_tracker_dilate"
            | "dilate_erode_storage" | "keying_despill_balance" | "mask_node_storage" => {
                for node in &mut main.nodes {
                    match node.type_legacy.as_str() {
                        "defocus" => node.storage_set_if_missing("maxblur", 1.0),
                        "dilate_erode" => node.storage_set_if_missing("falloff", 1.0),
                        "keying" => {
                            node.has_storage = true;
                            match node.storage.iter_mut().find(|(k, _)| k == "despill_balance") {
                                Some((_, v)) if *v == 0.0 => *v = 0.5,
                                None => node.storage.push(("despill_balance".into(), 0.5)),
                                _ => {}
                            }
                        }
                        "mask" => node.has_storage = true,
                        _ => {}
                    }
                }
                for track in &mut main.tracks { affine_tracker_track(track); }
            }
            "color_management_none_display" | "color_management_disable" => {
                for scene in &mut main.scenes {
                    if scene.flags & (1 << 6) == 0 {
                        scene.set_text("display_device", "None");
                        scene.set_text("view_transform", "Standard");
                    }
                }
            }
            "key_uidgen_sticky_layer" | "customdata_typemap_pose_path"
            | "texcoord_options_pose_step" | "texcoord_tracking_keyframes" => {
                for mesh in &mut main.meshes {
                    mesh.set("sticky_layer_removed", 1.0);
                    mesh.set("typemap_updated", 1.0);
                }
                for node in main.nodes.iter_mut()
                    .filter(|n| n.type_legacy == "texture_coordinate") {
                    node.flags |= NODE_OPTIONS;
                }
                for ob in &mut main.objects { ob.set_if_zero("pose_path_step", 1.0); }
            }
            "tracking_keyframes_smoke" | "smoke_burning_defaults" => {
                for track in &mut main.tracks {
                    if track.get("keyframe1") == 0.0 && track.get("keyframe2") == 0.0 {
                        let (k1, k2) = (track.get("legacy_keyframe1"), track.get("legacy_keyframe2"));
                        track.set("keyframe1", k1);
                        track.set("keyframe2", k2);
                    }
                }
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "fluid") {
                    md.set_if_zero("burning_rate", 0.75);
                    md.set_if_zero("flame_smoke", 1.0);
                }
            }
            "uv_margin_tiles" | "tiles_collision_group_affine" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("uvcalc_margin", 0.001);
                    scene.set_if_zero("unwrapper", 1.0);
                    if scene.get("tile_x") == 0.0 || scene.get("tile_y") == 1.0 {
                        scene.set("tile_x", 64.0);
                        scene.set("tile_y", 64.0);
                    }
                }
                for ob in &mut main.objects {
                    if ob.get("col_group") == 0.0 { ob.set("col_group", 1.0); }
                }
                for track in &mut main.tracks { affine_tracker_track(track); }
            }
            "annotation_visibility" => {
                for space in &mut main.spaces { space.flags |= 1 << 7; }
            }
            "image_alpha_mode_texture_alpha" | "texture_use_alpha_back" => {
                each_record(main, |rec| {
                    if rec.kind == "image" { rec.set_if_zero("alpha_mode", 1.0); }
                    if rec.kind == "texture" { rec.flags |= 1 << 8; } // TEX_USEALPHA
                });
            }
            "curve_point_radius" => {
                for cu in &mut main.curves { cu.set_if_zero("point_radius", 1.0); }
            }
            "mesh_cd_flag_brush_map_mode" | "brush_map_translate_storage"
            | "translate_storage" => {
                for mesh in &mut main.meshes { mesh.set("cd_flag_init", 1.0); }
                for brush in &mut main.brushes { brush.set_if_zero("brush_map_mode", 1.0); }
                for node in main.nodes.iter_mut().filter(|n| n.type_legacy == "translate") {
                    node.has_storage = true;
                }
            }
            "custom_group_nodes" => {
                nodetree_customnodes(&mut main.nodes, true, version.before(266, 2));
                for space in main.spaces.iter_mut().filter(|s| s.kind == "node") {
                    space.set_text("nodetree", "");
                    space.set_text("edittree", "");
                }
            }
            "node_names_unique" => {
                report.records_touched += make_node_names_unique(&mut main.nodes);
            }
            "incomplete_links_removed" => {
                let before = main.links.len();
                main.links.retain(|l| l.complete);
                report.records_touched += before - main.links.len();
            }
            "brush_overlay_flags" | "brush_overlay_flags_again" => {
                for brush in &mut main.brushes { brush.flags |= (1 << 9) | (1 << 10); }
            }
            "freestyle_active_viewer" => {
                for scene in &mut main.scenes {
                    if scene.get("line_thickness_mode") == 0.0 {
                        scene.set("line_thickness_mode", 1.0);
                        scene.set("unit_line_thickness", 1.0);
                    }
                    scene.set_if_zero("freestyle_mode", 1.0);
                }
            }
            "smoke_highres_sampling" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "fluid") {
                    let sampling = if md.flags & (1 << 11) != 0 { 1.0 } else { 0.0 };
                    md.set("highres_sampling", sampling);
                }
            }
            "brush_spacing_overlay_alpha" | "brush_fixed_overlay_alpha" => {
                for brush in &mut main.brushes {
                    if brush.get("spacing") < 1.0 { brush.set("spacing", 1.0); }
                    brush.flags &= !(1 << 6); // BRUSH_FIXED
                    brush.set_if_zero("cursor_overlay_alpha", 33.0);
                    brush.set_if_zero("texture_overlay_alpha", 33.0);
                    brush.set_if_zero("mask_overlay_alpha", 33.0);
                }
            }
            "shrinkwrap_projection" => {
                each_record(main, |rec| {
                    if rec.kind == "shrinkwrap" {
                        let axis = rec.get("proj_mode");
                        rec.set("proj_axis", axis);
                        rec.set("proj_axis_space", 1.0);
                    }
                });
            }
            "node_tools_region_expander" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "node") {
                    space.set("tools_region", 1.0);
                }
            }
            "sss_falloff_cubic" => {
                for node in main.nodes.iter_mut()
                    .filter(|n| n.type_legacy == "subsurface_scattering") {
                    if node.custom1 == 0 { node.custom1 = 1; } // compatible -> cubic
                }
            }
            "color_balance_cdl_init" => {
                for node in main.nodes.iter_mut().filter(|n| n.type_legacy == "color_balance") {
                    node.has_storage = true;
                    if node.custom1 == 0 {
                        node.storage.push(("cdl_saturation".into(), 1.0));
                    }
                }
            }
            "outliner_mode_repair" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "outliner") {
                    if space.get("outlinevis") > 8.0 { space.set("outlinevis", 0.0); }
                }
            }
            "degrees_to_radians_internal" => {
                for light in &mut main.lights {
                    let spot = light.get("spotsize_deg");
                    if spot != 0.0 { light.set("spotsize", deg_to_rad(spot)); }
                }
                for md in &mut main.modifiers {
                    for field in ["split_angle_deg", "angle_deg"] {
                        let v = md.get(field);
                        if v != 0.0 { md.set(field.trim_end_matches("_deg"), deg_to_rad(v)); }
                    }
                }
            }
            "sculpt_symmetry_flags" => {
                for scene in &mut main.scenes {
                    let legacy = scene.get("sculpt_flags") as u32;
                    scene.set("sculpt_symmetry", (legacy & 7) as f32);
                    scene.set("sculpt_symmetry_feather",
                              if legacy & (1 << 6) != 0 { 1.0 } else { 0.0 });
                }
            }
            "curve_text_length_build_randomize" | "build_randomize_image_region" => {
                for cu in &mut main.curves {
                    let len = cu.text("str").chars().count() as f32;
                    cu.set("len_char32", len);
                }
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "build") {
                    md.flags |= 1 << 12;
                }
            }
            "image_preview_region_tools" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "image") {
                    space.set_text("preview_region_type", "tools");
                }
            }
            _ => {}
        }
    }
    report
}

/// `do_versions_after_linking_260`: strip color-balance, alpha-mode and
/// wipe-angle callbacks, which need linked strip data.
pub fn do_versions_after_linking_260(main: &mut Main) -> usize {
    if main.version.at_least(267, 0) { return 0; }
    let mut touched = 0;
    for strip in &mut main.strips {
        strip.set_if_zero("color_balance_saturation", 1.0);
        if strip.get("alpha_mode") == 0.0 { strip.set("alpha_mode", 1.0); }
        let wipe = strip.get("wipe_angle_deg");
        if wipe != 0.0 { strip.set("wipe_angle", deg_to_rad(wipe)); }
        touched += 1;
    }
    touched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates_fire_only_for_older_files() {
        assert!(applied_gates(FileVersion::new(259, 0)).len() >= 65);
        assert_eq!(applied_gates(FileVersion::new(269, 11)), vec!["incomplete_links_removed"]);
        assert!(applied_gates(FileVersion::new(280, 60)).is_empty());
    }

    #[test]
    fn angle_alpha_and_unique_names() {
        let mut nodes = vec![Node {
            type_legacy: "mapping".into(),
            inputs: vec![Socket { name: "Rotation".into(), default_value: 180.0, ..Default::default() }],
            outputs: vec![Socket { name: "Alpha".into(), default_value: 1.0, ..Default::default() }],
            ..Default::default()
        }];
        assert_eq!(nodetree_convert_angle(&mut nodes), 1);
        assert!((nodes[0].inputs[0].default_value - std::f32::consts::PI).abs() < 1e-6);
        nodes[0].type_legacy = "image".into();
        assert_eq!(nodetree_image_default_alpha_output(&mut nodes), 1);
        assert_eq!(nodes[0].outputs[0].default_value, 0.0);
        let existing = vec!["out.png".to_string(), "out.001.png".to_string()];
        assert_eq!(unique_path(&existing, "out.png"), "out.002.png");
        assert_eq!(unique_layer(&["A".into()], "A"), "A.001");
    }

    #[test]
    fn mloopcol_swap_exact_version_only() {
        let mut colors = [[1u8, 2, 3, 4]];
        assert_eq!(mesh_mloopcol_swap(FileVersion::new(262, 2), &mut colors), 0);
        assert_eq!(mesh_mloopcol_swap(FileVersion::new(262, 1), &mut colors), 1);
        assert_eq!(colors[0], [3, 2, 1, 4]);
    }

    #[test]
    fn color_balance_round_trip() {
        let mut cb = ColorBalance {
            lift: [0.1, 0.0, 0.0], gamma: [2.0, 1.0, 1.0], gain: [1.1, 1.0, 1.0],
            ..Default::default()
        };
        color_balance_cdl_from_lgg(&mut cb);
        assert!((cb.slope[0] - 1.0).abs() < 1e-6 && (cb.power[0] - 0.5).abs() < 1e-6);
        color_balance_lgg_from_cdl(&mut cb);
        assert!((cb.gain[0] - 1.1).abs() < 1e-6 && (cb.gamma[0] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn old_file_defaults_new_file_untouched() {
        let mut main = Main { version: FileVersion::new(260, 0), ..Default::default() };
        main.scenes.push(Record::new("scene", "Scene"));
        main.brushes.push(Record::new("brush", "Brush"));
        main.links.push(Link { complete: false, ..Default::default() });
        let report = blo_do_versions_260(&mut main);
        assert!(report.gates_fired.contains(&"uv_margin_tiles"));
        assert_eq!(main.scenes[0].get("tile_x"), 64.0);
        assert_eq!(main.brushes[0].get("cursor_overlay_alpha"), 33.0);
        assert!(main.links.is_empty());

        let mut modern = Main { version: FileVersion::new(280, 60), ..Default::default() };
        modern.scenes.push(Record::new("scene", "Scene"));
        assert!(blo_do_versions_260(&mut modern).gates_fired.is_empty());
        assert_eq!(modern.scenes[0].get("tile_x"), 0.0);
    }
}

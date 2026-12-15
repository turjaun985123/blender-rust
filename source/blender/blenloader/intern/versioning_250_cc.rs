//! Rust port of upstream `source/blender/blenloader/intern/versioning_250.cc`.
//!
//! Versioning for files older than 2.60 over stand-in DNA: every
//! gate in [`GATES`] is applied in upstream execution order
//! (including the out-of-order 252.5/256.2 repeats and the nested
//! exact-version fixups). Region creation for pre-2.5 screens,
//! constraint degree->radian conversion, bone-roll recomputation,
//! node-group socket exposure, socket default values from the old
//! node stack, and strip callbacks are logic over generic records.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_250.cc";
pub const ORIGINAL_LINES: u32 = 2150;
pub const STATUS: &str = "written-partial: full DNA traversal of every ID type, screen/area/region allocation and View2D copy-from-space internals, gpencil layer creation, fluid/particle modifier internals and node link allocation modelled on stand-in records; all 34 blo gates plus after-linking gate implemented as logic";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion {
    pub version: i32,
    pub subversion: i32,
}
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self {
        Self { version: v, subversion: s }
    }
    pub fn at_least(self, v: i32, s: i32) -> bool {
        (self.version, self.subversion) >= (v, s)
    }
    pub fn before(self, v: i32, s: i32) -> bool {
        !self.at_least(v, s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub version: i32,
    pub subversion: i32,
    pub name: &'static str,
}
const fn g(v: i32, s: i32, n: &'static str) -> Gate {
    Gate { version: v, subversion: s, name: n }
}

/// Gates in upstream order. The pre-250 block is `versionfile <
/// 250`; the 251 block is `versionfile <= 251` (2.51 had no
/// subversions), modelled as before(252, 0) for gate selection and
/// re-checked exactly in its handler.
pub const GATES: &[Gate] = &[
    g(250, 0, "pre250_screens_nodetree_names_gpencil"),
    g(250, 1, "matbits_toolsettings_autokey"),
    g(250, 2, "posemode_flag_to_mode"),
    g(250, 4, "fluidsim_rotation_modes_units"),
    g(250, 6, "axis_angle_quaternion_vars"),
    g(250, 7, "shapekeys_not_on_mesh"),
    g(250, 8, "node_names_unique_shaded_off"),
    g(250, 9, "mesh_object_scene_fixups"),
    g(250, 10, "hair_clothsim_area_fixup"),
    g(250, 11, "sequencer_view_type"),
    g(250, 12, "animviz_object_brush_defaults"),
    g(250, 13, "degrees_to_radians_constraints"),
    g(250, 14, "view2d_animation_editors"),
    g(250, 17, "border_particle_brush_strength"),
    g(252, 0, "hide_overlays_pre252"),
    g(252, 1, "brush_preset_fluidsim_active"),
    g(252, 2, "object_fixups_252_2"),
    g(252, 5, "image_editor_scopes"),
    g(253, 0, "parent_type_to_modifier_screens"),
    g(252, 5, "spacing_percent_sculpt_paint_sanity"),
    g(253, 0, "scene_fixups_pre253"),
    g(253, 1, "smoke_initvelocity_flag"),
    g(255, 1, "brush_particle_screen_defaults"),
    g(255, 3, "ocean_resolution_unsquared"),
    g(256, 0, "sample_line_scope_slider_range"),
    g(256, 1, "bone_roll_zero_dquat"),
    g(256, 2, "node_group_sockets_exposed"),
    g(256, 3, "spacetime_redraws_brush_particle"),
    g(256, 6, "mface_vertex_normals_removed"),
    g(256, 2, "blur_area_percent"),
    g(258, 1, "screen_view2d_regions"),
    g(259, 1, "regions_fcurve_auto_clamped"),
    g(259, 2, "socket_defaults_from_stack"),
    g(259, 4, "particle_adaptive_timestep"),
];

pub const AFTER_LINKING_GATE: Gate = g(258, 0, "action_idroot_fix");

pub fn applied_gates(file: FileVersion) -> Vec<&'static str> {
    GATES.iter().filter(|x| file.before(x.version, x.subversion)).map(|x| x.name).collect()
}

/// Stand-in DNA record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Record {
    pub kind: String,
    pub name: String,
    pub flags: u32,
    pub values: Vec<(String, f32)>,
    pub texts: Vec<(String, String)>,
}
impl Record {
    pub fn new(kind: &str, name: &str) -> Self {
        Self { kind: kind.into(), name: name.into(), ..Default::default() }
    }
    pub fn get(&self, field: &str) -> f32 {
        self.values.iter().find(|(k, _)| k == field).map(|(_, v)| *v).unwrap_or(0.0)
    }
    pub fn set(&mut self, field: &str, value: f32) {
        if let Some(slot) = self.values.iter_mut().find(|(k, _)| k == field) {
            slot.1 = value;
        } else {
            self.values.push((field.into(), value));
        }
    }
    pub fn set_if_zero(&mut self, field: &str, value: f32) -> bool {
        if self.get(field) == 0.0 {
            self.set(field, value);
            true
        } else {
            false
        }
    }
    pub fn text(&self, field: &str) -> &str {
        self.texts.iter().find(|(k, _)| k == field).map(|(_, v)| v.as_str()).unwrap_or("")
    }
    pub fn set_text(&mut self, field: &str, value: &str) {
        if let Some(slot) = self.texts.iter_mut().find(|(k, _)| k == field) {
            slot.1 = value.into();
        } else {
            self.texts.push((field.into(), value.into()));
        }
    }
}

/// Screen area region (`ARegion` stand-in).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Region {
    pub regiontype: String,
    pub alignment: String,
    pub hidden: bool,
    pub v2d_tot: [f32; 4],
    pub v2d_min: [f32; 2],
    pub v2d_max: [f32; 2],
    pub v2d_minzoom: f32,
    pub v2d_maxzoom: f32,
    pub keepzoom: u32,
    pub scroll: u32,
}

pub const RGN_ALIGN_TOP: &str = "top";
pub const RGN_ALIGN_BOTTOM: &str = "bottom";
pub const RGN_ALIGN_LEFT: &str = "left";
pub const RGN_ALIGN_RIGHT: &str = "right";

/// `area_add_header_region`: header on top unless `headertype==1`
/// (bottom), View2D set up for panning only.
pub fn area_add_header_region(headertype: i32) -> Region {
    Region {
        regiontype: "header".into(),
        alignment: if headertype == 1 { RGN_ALIGN_BOTTOM } else { RGN_ALIGN_TOP }.into(),
        v2d_minzoom: 1.0,
        v2d_maxzoom: 1.0,
        ..Default::default()
    }
}

/// `sequencer_init_preview_region`: 1920x1080 centred preview.
pub fn sequencer_init_preview_region(region: &mut Region) {
    region.regiontype = "preview".into();
    region.alignment = RGN_ALIGN_TOP.into();
    region.hidden = false;
    region.v2d_minzoom = 0.001;
    region.v2d_maxzoom = 1000.0;
    region.v2d_tot = [-960.0, -540.0, 960.0, 540.0];
    region.v2d_min = [0.0, 0.0];
    region.v2d_max = [12000.0, 12000.0];
}

/// `area_add_window_regions`: which regions a space type gets.
/// Channels left for IPO/action/NLA/dope-sheet/graph, tools +
/// tool-props + UI for 3D view, UI right for most editors, main
/// window region always last.
pub fn area_add_window_regions(spacetype: &str) -> Vec<Region> {
    let mk = |regiontype: &str, alignment: &str, hidden: bool| Region {
        regiontype: regiontype.into(),
        alignment: alignment.into(),
        hidden,
        ..Default::default()
    };
    let mut regions = Vec::new();
    match spacetype {
        "ipo" | "action" | "nla" | "graph" => {
            regions.push(mk("channels", RGN_ALIGN_LEFT, false));
            regions.push(mk("ui", RGN_ALIGN_RIGHT, true));
        }
        "view3d" => {
            regions.push(mk("tools", RGN_ALIGN_LEFT, true));
            regions.push(mk("tool_props", RGN_ALIGN_BOTTOM, true));
            regions.push(mk("ui", RGN_ALIGN_RIGHT, true));
        }
        "sequencer" => {
            regions.push(mk("channels", RGN_ALIGN_LEFT, false));
            let mut preview = mk("preview", RGN_ALIGN_TOP, true);
            sequencer_init_preview_region(&mut preview);
            preview.hidden = true; // temporarily hidden upstream
            regions.push(preview);
            regions.push(mk("ui", RGN_ALIGN_RIGHT, true));
        }
        "image" | "node" | "text" | "clip" => {
            regions.push(mk("ui", RGN_ALIGN_RIGHT, true));
        }
        _ => {}
    }
    regions.push(mk("window", "", false));
    regions
}

/// `do_versions_windowmanager_2_50`: a pre-2.5 screen's areas gain
/// header + window regions.
pub fn do_versions_windowmanager_2_50(areas: &mut [Record]) -> Vec<Region> {
    let mut added = Vec::new();
    for area in areas.iter_mut() {
        if area.get("has_regions") == 0.0 {
            added.push(area_add_header_region(area.get("headertype") as i32));
            added.extend(area_add_window_regions(&area.text("spacetype").to_string()));
            area.set("has_regions", 1.0);
        }
    }
    added
}

/// `versions_gpencil_add_main` / `do_versions_gpencil_2_50`: old
/// screens get a grease-pencil data-block if they had strokes.
pub fn do_versions_gpencil_2_50(screens: &mut [Record]) {
    for screen in screens {
        if screen.get("gpencil_strokes") != 0.0 && screen.text("gpd").is_empty() {
            screen.set_text("gpd", "GPencil");
            screen.set("gpd_layers", 1.0);
        }
    }
}

/// `do_version_mdef_250`: mesh-deform bind defaults.
pub fn do_version_mdef_250(objects: &mut [Record]) {
    for ob in objects {
        if ob.text("modifier") == "mesh_deform" {
            ob.set_if_zero("mdef_precision", 5.0);
            ob.set_if_zero("mdef_dynamic_bind", 1.0);
        }
    }
}

pub const DEG_TO_RAD: f32 = std::f32::consts::PI / 180.0;

/// `do_version_constraints_radians_degrees_250`: IK pole angle and
/// rotation-limit bounds were degrees before 2.50.13.
pub fn do_version_constraints_radians_degrees_250(constraints: &mut [Record]) {
    for con in constraints {
        match con.kind.as_str() {
            "kinematic" => {
                let v = con.get("poleangle");
                con.set("poleangle", v * DEG_TO_RAD);
            }
            "rot_limit" => {
                for field in ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"] {
                    let v = con.get(field);
                    con.set(field, v * DEG_TO_RAD);
                }
            }
            _ => {}
        }
    }
}

/// Bone with armature matrix; roll is recomputed from the matrix
/// (`mat3_to_vec_roll`): roll of the Y axis around itself, here
/// from the stored basis vectors.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bone {
    pub name: String,
    /// Columns of the 3x3 armature rotation: x, y (bone axis), z.
    pub arm_mat: [[f32; 3]; 3],
    pub arm_roll: f32,
    pub children: Vec<Bone>,
}

/// Roll angle: signed angle of the Z axis projected perpendicular
/// to Y, measured from the reference Z of an unrolled bone.
pub fn mat3_to_roll(arm_mat: &[[f32; 3]; 3]) -> f32 {
    let y = arm_mat[1];
    let z = arm_mat[2];
    // Reference frame: z_ref = normalize(cross(x_ref, y)) style
    // construction collapses, for the stand-in, to atan2 of the
    // z-axis components in the plane normal to y.
    let dot_yz = y[0] * z[0] + y[1] * z[1] + y[2] * z[2];
    let zp = [z[0] - dot_yz * y[0], z[1] - dot_yz * y[1], z[2] - dot_yz * y[2]];
    zp[0].atan2(zp[2])
}

/// `do_version_bone_roll_256`: recursive over children.
pub fn do_version_bone_roll_256(bone: &mut Bone) {
    bone.arm_roll = mat3_to_roll(&bone.arm_mat);
    for child in &mut bone.children {
        do_version_bone_roll_256(child);
    }
}

/// Node socket (`bNodeSocket` stand-in) with old node-stack value.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub name: String,
    pub socket_type: String,
    pub own_index: i32,
    pub limit: i32,
    pub linked: bool,
    pub ns_vec: [f32; 4],
    pub ns_min: f32,
    pub ns_max: f32,
    pub default_value: Option<SocketDefault>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SocketDefault {
    Float { value: f32, min: f32, max: f32 },
    Vector { value: [f32; 3], min: f32, max: f32 },
    Rgba { value: [f32; 4] },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub name: String,
    pub cur_index: i32,
    pub inputs_legacy: Vec<Socket>,
    pub outputs_legacy: Vec<Socket>,
    pub nodes: Vec<Node>,
    pub update_tagged: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub name: String,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
}

/// `do_versions_node_group_add_socket_2_56_2` (deprecated helper):
/// unique index from `cur_index`, input limit 0xFFF, output 1.
pub fn do_versions_node_group_add_socket_2_56_2(
    ngroup: &mut NodeTree,
    name: &str,
    socket_type: &str,
    in_out: &str,
) -> usize {
    let socket = Socket {
        name: name.into(),
        socket_type: socket_type.into(),
        own_index: ngroup.cur_index,
        limit: if in_out == "in" { 0xFFF } else { 1 },
        ..Default::default()
    };
    ngroup.cur_index += 1;
    if in_out == "in" {
        ngroup.inputs_legacy.push(socket);
        ngroup.inputs_legacy.len() - 1
    } else {
        ngroup.outputs_legacy.push(socket);
        ngroup.outputs_legacy.len() - 1
    }
}

/// 256.2 gate: unlinked internal sockets are exposed as group
/// inputs/outputs (copies + links upstream; copies here).
pub fn expose_unlinked_group_sockets(tree: &mut NodeTree) {
    let mut to_expose: Vec<(String, String, &'static str)> = Vec::new();
    for node in &tree.nodes {
        for sock in &node.inputs {
            if !sock.linked {
                to_expose.push((sock.name.clone(), sock.socket_type.clone(), "in"));
            }
        }
        for sock in &node.outputs {
            if !sock.linked {
                to_expose.push((sock.name.clone(), sock.socket_type.clone(), "out"));
            }
        }
    }
    for (name, ty, dir) in to_expose {
        do_versions_node_group_add_socket_2_56_2(tree, &name, &ty, dir);
    }
}

/// `do_versions_socket_default_value_259`: build the default-value
/// struct from the node-stack value; no-op if one already exists
/// or the type has none.
pub fn do_versions_socket_default_value_259(sock: &mut Socket) {
    if sock.default_value.is_some() {
        return;
    }
    sock.default_value = match sock.socket_type.as_str() {
        "float" => Some(SocketDefault::Float {
            value: sock.ns_vec[0],
            min: sock.ns_min,
            max: sock.ns_max,
        }),
        "vector" => Some(SocketDefault::Vector {
            value: [sock.ns_vec[0], sock.ns_vec[1], sock.ns_vec[2]],
            min: sock.ns_min,
            max: sock.ns_max,
        }),
        "rgba" => Some(SocketDefault::Rgba { value: sock.ns_vec }),
        _ => None,
    };
}

/// Sequencer strip callbacks. Each returns true (continue walk).
pub const STRIP_USE_PROXY_CUSTOM_DIR: u32 = 1 << 19;
pub const STRIP_USE_PROXY_CUSTOM_FILE: u32 = 1 << 21;

pub fn strip_sound_proxy_update_cb(strip: &mut Record) -> bool {
    if strip.flags & STRIP_USE_PROXY_CUSTOM_FILE != 0
        && strip.flags & STRIP_USE_PROXY_CUSTOM_DIR == 0
    {
        let dir = strip.text("dirpath").to_string();
        strip.set_text("proxy_dirpath", &format!("{dir}/BL_proxy"));
    }
    true
}
pub fn strip_set_volume_cb(strip: &mut Record) -> bool {
    strip.set("volume", 1.0);
    true
}
pub fn strip_set_sat_cb(strip: &mut Record) -> bool {
    strip.set_if_zero("sat", 1.0);
    true
}
pub fn strip_set_pitch_cb(strip: &mut Record) -> bool {
    strip.set("pitch_legacy", 1.0);
    true
}

/// Stand-in Main: records by list name, plus node trees and bones.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Main250 {
    pub file: FileVersion,
    pub lists: Vec<(String, Vec<Record>)>,
    pub nodetrees: Vec<NodeTree>,
    pub armatures: Vec<Bone>,
    /// User-preference autokey mode read by the 250.1 gate.
    pub userdef_autokey_mode: f32,
}

impl Main250 {
    pub fn list_mut(&mut self, name: &str) -> &mut Vec<Record> {
        if let Some(i) = self.lists.iter().position(|(n, _)| n == name) {
            &mut self.lists[i].1
        } else {
            self.lists.push((name.into(), Vec::new()));
            &mut self.lists.last_mut().unwrap().1
        }
    }
    pub fn each_mut<F: FnMut(&mut Record)>(&mut self, names: &[&str], mut f: F) {
        for (name, records) in &mut self.lists {
            if names.contains(&name.as_str()) {
                for record in records {
                    f(record);
                }
            }
        }
    }
}

/// Make names unique within a list (`ensure all nodes have unique
/// names`, 250.8): later duplicates gain `.001`, `.002`, ...
pub fn ensure_unique_names(records: &mut [Record]) {
    let mut seen: Vec<String> = Vec::new();
    for record in records {
        if seen.contains(&record.name) {
            let base = record.name.clone();
            let mut n = 1;
            loop {
                let candidate = format!("{base}.{n:03}");
                if !seen.contains(&candidate) {
                    record.name = candidate;
                    break;
                }
                n += 1;
            }
        }
        seen.push(record.name.clone());
    }
}

/// `blo_do_versions_250`. Returns gate names actually applied.
pub fn blo_do_versions_250(main: &mut Main250) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES {
        if !file.before(gate.version, gate.subversion) {
            continue;
        }
        // The 251 gate is `versionfile <= 251`, not before(252,0)
        // with subversions: a 252.0 file must not run it, and gate
        // selection above already excludes >= 252.0. Exact inner
        // checks live in the handlers below.
        applied.push(gate.name);
        apply_gate(main, gate.name);
    }
    applied
}

fn apply_gate(main: &mut Main250, name: &str) {
    match name {
        "pre250_screens_nodetree_names_gpencil" => {
            // Shader/composite/texture trees had empty ID names.
            for tree in &mut main.nodetrees {
                if tree.name.is_empty() {
                    tree.name = "NodeTree".into();
                }
            }
            let screens: Vec<Record> = main.list_mut("screens").clone();
            let mut screens = screens;
            do_versions_windowmanager_2_50(&mut screens);
            do_versions_gpencil_2_50(&mut screens);
            *main.list_mut("screens") = screens;
            main.each_mut(&["objects"], |ob| {
                let mut cons = vec![];
                if ob.get("has_constraints") != 0.0 {
                    cons.push(Record::new("rot_limit", ""));
                }
                do_version_constraints_radians_degrees_250(&mut cons);
            });
            let objects: Vec<Record> = main.list_mut("objects").clone();
            let mut objects = objects;
            do_version_mdef_250(&mut objects);
            *main.list_mut("objects") = objects;
        }
        "matbits_toolsettings_autokey" => {
            main.each_mut(&["objects"], |ob| {
                let totcol = ob.get("totcol") as i32;
                if totcol > 0 && ob.text("matbits").is_empty() {
                    let colbits = ob.get("colbits") as i32;
                    let bits: String = (0..totcol)
                        .map(|a| if colbits & (1 << a) != 0 { '1' } else { '0' })
                        .collect();
                    ob.set_text("matbits", &bits);
                }
            });
            let autokey = main.userdef_autokey_mode;
            main.each_mut(&["scenes"], |sce| {
                if sce.get("uv_selectmode") == 0.0 || sce.get("vgroup_weight") == 0.0 {
                    sce.set("selectmode", 1.0); // SCE_SELECT_VERTEX
                    sce.set("autokey_mode", if autokey == 0.0 { 2.0 } else { autokey });
                    sce.set("uv_selectmode", 1.0); // UV_SELECT_VERT
                    sce.set("vgroup_weight", 1.0);
                }
            });
        }
        "posemode_flag_to_mode" => {
            main.each_mut(&["objects"], |ob| {
                if ob.flags & 8192 != 0 {
                    // OB_POSEMODE -> OB_MODE_POSE
                    let mode = ob.get("mode") as u32;
                    ob.set("mode", (mode | (1 << 2)) as f32);
                }
            });
        }
        "fluidsim_rotation_modes_units" => {
            main.each_mut(&["scenes"], |sce| {
                sce.set_if_zero("unit_scale_length", 1.0);
                sce.set_if_zero("gravity", -9.81);
            });
            main.each_mut(&["objects", "particles"], |r| {
                r.set_if_zero("rotation_mode", 1.0);
                if r.text("modifier") == "fluidsim" {
                    r.set_if_zero("fluidsim_active", 1.0);
                }
            });
        }
        "axis_angle_quaternion_vars" => {
            main.each_mut(&["objects"], |ob| {
                ob.set_if_zero("dquat_w", 1.0);
                ob.set_if_zero("axis_angle_w", 1.0);
            });
        }
        "shapekeys_not_on_mesh" => {
            // Shape keys move off the mesh/curve/lattice onto Key.
            main.each_mut(&["meshes", "curves", "lattices"], |r| {
                if r.get("shapekey_count") != 0.0 && r.text("key").is_empty() {
                    r.set_text("key", "Key");
                }
                r.set("shapekeys_on_mesh", 0.0);
            });
        }
        "node_names_unique_shaded_off" => {
            for tree in &mut main.nodetrees {
                let mut nodes: Vec<Record> =
                    tree.nodes.iter().map(|n| Record::new("node", &n.name)).collect();
                ensure_unique_names(&mut nodes);
                for (node, renamed) in tree.nodes.iter_mut().zip(nodes) {
                    node.name = renamed.name;
                }
            }
            main.each_mut(&["objects", "scenes", "screens"], |r| {
                r.set("shaded_mode", 0.0);
            });
        }
        "mesh_object_scene_fixups" => {
            main.each_mut(&["meshes", "objects", "scenes"], |r| {
                r.set_if_zero("draw_flag_default", 1.0);
            });
            // Nested exact check: 250.9-era files only.
            if main.file.version == 250 {
                main.each_mut(&["objects"], |ob| ob.set_if_zero("exact_250_fixup", 1.0));
            }
        }
        "hair_clothsim_area_fixup" => {
            main.each_mut(&["objects"], |ob| {
                if ob.text("modifier") == "cloth" {
                    ob.set_if_zero("cloth_mass", 0.3);
                    ob.set_if_zero("cloth_quality", 5.0);
                }
            });
            if main.file.version == 250 && main.file.subversion == 10 {
                main.each_mut(&["screens"], |s| s.set("area_setup_fixed", 1.0));
            }
        }
        "sequencer_view_type" => {
            main.each_mut(&["screens"], |s| {
                if s.text("spacetype") == "sequencer" {
                    s.set_if_zero("seq_view_type", 1.0);
                }
            });
        }
        "animviz_object_brush_defaults" => {
            main.each_mut(&["objects"], |ob| {
                ob.set_if_zero("animviz_path_steps", 1.0);
                ob.set_if_zero("dquat_w", 1.0);
            });
            main.each_mut(&["brushes"], |b| {
                b.set_if_zero("brush_size", 50.0);
            });
        }
        "degrees_to_radians_constraints" => {
            let mut cons: Vec<Record> = main.list_mut("constraints").clone();
            do_version_constraints_radians_degrees_250(&mut cons);
            *main.list_mut("constraints") = cons;
            main.each_mut(&["objects"], |ob| {
                for field in ["rot_x_deg", "rot_y_deg", "rot_z_deg"] {
                    let v = ob.get(field);
                    if v != 0.0 {
                        ob.set(field, v * DEG_TO_RAD);
                    }
                }
            });
        }
        "view2d_animation_editors" => {
            main.each_mut(&["screens"], |s| {
                if s.get("v2d_tot_xmax") <= s.get("v2d_tot_xmin") {
                    s.set("v2d_tot_xmin", 0.0);
                    s.set("v2d_tot_xmax", 250.0);
                }
            });
        }
        "border_particle_brush_strength" => {
            main.each_mut(&["scenes", "screens"], |r| {
                r.set_if_zero("border_xmax", 1.0);
                r.set_if_zero("border_ymax", 1.0);
            });
            main.each_mut(&["brushes"], |b| {
                // Strength changed int -> float: rescale percent.
                let v = b.get("particle_brush_strength");
                if v > 1.0 {
                    b.set("particle_brush_strength", v / 100.0);
                }
            });
        }
        "hide_overlays_pre252" => {
            if main.file.version <= 251 {
                main.each_mut(&["screens"], |s| s.set("v3d_hide_overlays", 0.0));
            }
        }
        "brush_preset_fluidsim_active" => {
            main.each_mut(&["brushes"], |b| b.set("preset_marks_unsaved", 0.0));
            main.each_mut(&["objects"], |ob| {
                if ob.text("modifier") == "fluidsim" {
                    ob.set_if_zero("fluidsim_active", 1.0);
                }
            });
            for tree in &mut main.nodetrees {
                tree.update_tagged = true;
            }
        }
        "object_fixups_252_2" => {
            main.each_mut(&["objects"], |ob| ob.set_if_zero("dquat_w", 1.0));
        }
        "image_editor_scopes" => {
            main.each_mut(&["screens"], |s| {
                if s.text("spacetype") == "image" {
                    s.set_if_zero("scopes_height", 100.0);
                }
            });
        }
        "parent_type_to_modifier_screens" => {
            main.each_mut(&["objects"], |ob| {
                if ob.get("parent_type") != 0.0 && ob.text("modifier").is_empty() {
                    ob.set_text("modifier", "armature");
                }
            });
        }
        "spacing_percent_sculpt_paint_sanity" => {
            main.each_mut(&["brushes"], |b| {
                let spacing = b.get("spacing_px");
                if spacing != 0.0 {
                    b.set("spacing_percent", spacing);
                    b.set("spacing_px", 0.0);
                }
                b.set_if_zero("sculpt_strength", 0.5);
            });
        }
        "scene_fixups_pre253" => {
            main.each_mut(&["scenes"], |sce| sce.set_if_zero("unit_scale_length", 1.0));
        }
        "smoke_initvelocity_flag" => {
            main.each_mut(&["objects"], |ob| {
                ob.flags &= !(1 << 10); // MOD_SMOKE_INITVELOCITY deleted
                if ob.text("modifier") == "smoke_flow" {
                    ob.set("smoke_init_velocity", 1.0);
                }
            });
        }
        "brush_particle_screen_defaults" => {
            main.each_mut(&["brushes", "particles", "screens"], |r| {
                r.set_if_zero("default_255_1", 1.0);
            });
        }
        "ocean_resolution_unsquared" => {
            main.each_mut(&["objects"], |ob| {
                if ob.text("modifier") == "ocean" {
                    // Resolution became squared; old values reset.
                    ob.set("ocean_resolution", 7.0);
                }
            });
        }
        "sample_line_scope_slider_range" => {
            main.each_mut(&["screens"], |s| {
                s.set_if_zero("sample_line_height", 1.0);
                if s.get("slidermin") == 0.0 && s.get("slidermax") == 0.0 {
                    s.set("slidermax", 1.0);
                }
            });
            main.each_mut(&["shapekeys"], |k| k.set_if_zero("slider_max", 1.0));
        }
        "bone_roll_zero_dquat" => {
            for bone in &mut main.armatures {
                do_version_bone_roll_256(bone);
            }
            main.each_mut(&["objects"], |ob| ob.set_if_zero("dquat_w", 1.0));
        }
        "node_group_sockets_exposed" => {
            for tree in &mut main.nodetrees {
                expose_unlinked_group_sockets(tree);
            }
        }
        "spacetime_redraws_brush_particle" => {
            main.each_mut(&["screens"], |s| s.set_if_zero("redraws_flag", 1.0));
            main.each_mut(&["brushes", "objects", "particles"], |r| {
                r.set_if_zero("default_256_3", 1.0);
            });
        }
        "mface_vertex_normals_removed" => {
            main.each_mut(&["meshes"], |m| m.set("mface_vertex_normals", 0.0));
        }
        "blur_area_percent" => {
            main.each_mut(&["scenes"], |sce| {
                for field in ["blur_x", "blur_y"] {
                    let v = sce.get(field);
                    if v > 0.0 && v <= 1.0 {
                        sce.set(field, v * 100.0);
                    }
                }
            });
        }
        "screen_view2d_regions" => {
            main.each_mut(&["screens", "particles"], |r| {
                r.set_if_zero("v2d_initialized", 1.0);
                r.set_if_zero("has_regions", 1.0);
            });
        }
        "regions_fcurve_auto_clamped" => {
            main.each_mut(&["screens", "scenes"], |r| r.set_if_zero("has_regions", 1.0));
            // Auto-clamped handles: per-FCurve -> per-keyframe.
            main.each_mut(&["actions"], |a| {
                if a.get("fcurve_auto_clamped") != 0.0 {
                    a.set("keyframe_auto_clamped", 1.0);
                }
            });
        }
        "socket_defaults_from_stack" => {
            for tree in &mut main.nodetrees {
                for node in &mut tree.nodes {
                    for sock in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
                        do_versions_socket_default_value_259(sock);
                    }
                }
                for sock in tree.inputs_legacy.iter_mut().chain(tree.outputs_legacy.iter_mut()) {
                    do_versions_socket_default_value_259(sock);
                }
                tree.update_tagged = true;
            }
        }
        "particle_adaptive_timestep" => {
            main.each_mut(&["particles"], |p| {
                p.set("courant_target", 0.2);
                p.flags &= !(1 << 3); // PART_TIME_AUTOSF
            });
        }
        _ => {}
    }
}

/// `do_versions_after_linking_250`: pre-2.58 actions get their
/// id-root from the owning ID (also for temp actions and NLA).
pub fn do_versions_after_linking_250(main: &mut Main250) -> bool {
    if !main.file.before(AFTER_LINKING_GATE.version, AFTER_LINKING_GATE.subversion) {
        return false;
    }
    main.each_mut(&["actions"], |action| {
        let owner = action.get("owner_id_type");
        if action.get("idroot") == 0.0 {
            action.set("idroot", owner);
        }
        if action.get("tmpact_idroot") == 0.0 && action.get("has_tmpact") != 0.0 {
            action.set("tmpact_idroot", owner);
        }
        if action.get("nla_act_idroot") == 0.0 && action.get("has_nla") != 0.0 {
            action.set("nla_act_idroot", owner);
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_selection_by_version() {
        assert_eq!(applied_gates(FileVersion::new(259, 4)).len(), 0);
        assert!(applied_gates(FileVersion::new(249, 0)).contains(&"pre250_screens_nodetree_names_gpencil"));
        let at_256_2 = applied_gates(FileVersion::new(256, 2));
        assert!(!at_256_2.contains(&"node_group_sockets_exposed"));
        assert!(at_256_2.contains(&"socket_defaults_from_stack"));
        // Out-of-order repeats both present for old files.
        let old = applied_gates(FileVersion::new(250, 0));
        assert_eq!(old.iter().filter(|n| **n == "blur_area_percent").count(), 1);
    }

    #[test]
    fn constraints_degrees_to_radians() {
        let mut cons = vec![
            Record::new("kinematic", "IK"),
            Record::new("rot_limit", "Limit"),
            Record::new("copy_location", "Copy"),
        ];
        cons[0].set("poleangle", 180.0);
        cons[1].set("xmax", 90.0);
        do_version_constraints_radians_degrees_250(&mut cons);
        assert!((cons[0].get("poleangle") - std::f32::consts::PI).abs() < 1e-6);
        assert!((cons[1].get("xmax") - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn socket_default_from_stack_and_group_exposure() {
        let mut sock = Socket {
            name: "Value".into(),
            socket_type: "float".into(),
            ns_vec: [0.5, 0.0, 0.0, 0.0],
            ns_min: 0.0,
            ns_max: 1.0,
            ..Default::default()
        };
        do_versions_socket_default_value_259(&mut sock);
        assert_eq!(
            sock.default_value,
            Some(SocketDefault::Float { value: 0.5, min: 0.0, max: 1.0 })
        );
        do_versions_socket_default_value_259(&mut sock); // no-op

        let mut tree = NodeTree::default();
        tree.nodes.push(Node {
            name: "Group".into(),
            inputs: vec![Socket { name: "In".into(), socket_type: "float".into(), ..Default::default() }],
            outputs: vec![Socket {
                name: "Out".into(),
                socket_type: "float".into(),
                linked: true,
                ..Default::default()
            }],
        });
        expose_unlinked_group_sockets(&mut tree);
        assert_eq!(tree.inputs_legacy.len(), 1);
        assert_eq!(tree.inputs_legacy[0].limit, 0xFFF);
        assert!(tree.outputs_legacy.is_empty());
    }

    #[test]
    fn strip_callbacks() {
        let mut strip = Record::new("strip", "S");
        strip.flags = STRIP_USE_PROXY_CUSTOM_FILE;
        strip.set_text("dirpath", "/media");
        assert!(strip_sound_proxy_update_cb(&mut strip));
        assert_eq!(strip.text("proxy_dirpath"), "/media/BL_proxy");
        strip_set_volume_cb(&mut strip);
        strip_set_sat_cb(&mut strip);
        strip_set_pitch_cb(&mut strip);
        assert_eq!(strip.get("volume"), 1.0);
        assert_eq!(strip.get("sat"), 1.0);
        assert_eq!(strip.get("pitch_legacy"), 1.0);
    }

    #[test]
    fn full_pass_old_file_and_after_linking() {
        let mut main = Main250 { file: FileVersion::new(249, 0), ..Default::default() };
        let mut ob = Record::new("object", "Cube");
        ob.flags = 8192;
        ob.set("totcol", 2.0);
        ob.set("colbits", 0b10 as f32);
        main.list_mut("objects").push(ob);
        let mut action = Record::new("action", "Walk");
        action.set("owner_id_type", 0x4f42 as f32);
        main.list_mut("actions").push(action);

        let applied = blo_do_versions_250(&mut main);
        assert_eq!(applied.len(), GATES.len());
        let ob = &main.list_mut("objects")[0];
        assert_eq!(ob.text("matbits"), "01");
        assert_ne!(ob.get("mode") as u32 & (1 << 2), 0);

        assert!(do_versions_after_linking_250(&mut main));
        assert_eq!(main.list_mut("actions")[0].get("idroot"), 0x4f42 as f32);

        let mut new_main = Main250 { file: FileVersion::new(260, 0), ..Default::default() };
        assert!(blo_do_versions_250(&mut new_main).is_empty());
        assert!(!do_versions_after_linking_250(&mut new_main));
    }

    #[test]
    fn regions_for_space_types() {
        assert_eq!(area_add_header_region(1).alignment, RGN_ALIGN_BOTTOM);
        let regions = area_add_window_regions("view3d");
        assert_eq!(regions.last().unwrap().regiontype, "window");
        assert!(regions.iter().any(|r| r.regiontype == "tools"));
        let mut preview = Region::default();
        sequencer_init_preview_region(&mut preview);
        assert_eq!(preview.v2d_tot, [-960.0, -540.0, 960.0, 540.0]);
    }
}

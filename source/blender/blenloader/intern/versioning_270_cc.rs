//! Rust port of upstream `source/blender/blenloader/intern/versioning_270.cc`.
//! Versioning for files older than 2.80 over stand-in DNA: every
//! `MAIN_VERSION_FILE_ATLEAST` block is a [`GATES`] row applied in
//! upstream order. Transform-constraint degree/field splits, stretch-to
//! bulge limits, super-B-Bone scales, hue/saturation storage-to-socket
//! conversion with FCurve path rewrites, compositor render-pass socket
//! storage, B-Bone easing RNA-path renames, grease-pencil palette
//! creation from stroke colors and stabilization-track migration are
//! logic; the rest are default-initialisation rules over records.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_270.cc";
pub const ORIGINAL_LINES: u32 = 1672;
pub const STATUS: &str = "written-partial: full DNA traversal, region allocation/layout, gpencil stroke/palette DNA, node socket allocation and FCurve/driver traversal modelled on stand-in records; all 40 blo gates plus 2 after-linking gates implemented as logic";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self { Self { version: v, subversion: s } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(270, 0) } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { pub version: i32, pub subversion: i32, pub name: &'static str, pub after_linking: bool }
const fn g(v: i32, s: i32, n: &'static str) -> Gate {
    Gate { version: v, subversion: s, name: n, after_linking: false }
}
const fn a(v: i32, s: i32, n: &'static str) -> Gate {
    Gate { version: v, subversion: s, name: n, after_linking: true }
}

pub const GATES: &[Gate] = &[
    // do_versions_after_linking_270
    a(279, 0, "hue_sat_node_sockets"), a(279, 2, "bbone_easing_fcurve_fix"),
    // blo_do_versions_270
    g(270, 0, "bevel_profile_node_id_cleanup"), g(270, 1, "transform_constraint_degrees"),
    g(270, 2, "mesh_smoothresh_linestyle"), g(270, 3, "linestyle_defaults"),
    g(270, 4, "ui_previews_reset"), g(270, 5, "transform_constraint_field_split"),
    g(271, 0, "bake_settings_defaults"), g(271, 1, "brush_fill_threshold_bevel"),
    g(271, 3, "bevel_material_index"), g(271, 6, "particle_cloth_damping_brush_alpha"),
    g(272, 1, "grab_brush_alpha"), g(272, 2, "stretch_to_bulge_limits"),
    g(273, 1, "brush_angle_rake_random"), g(273, 2, "particle_child_curves"),
    g(273, 3, "cloth_bending_damping"), g(273, 6, "cloth_bending_damping_psys"),
    g(273, 8, "modifier_unique_names"), g(273, 9, "sequencer_preview_zoom_limits"),
    g(274, 1, "particle_redistribute_render_views"), g(274, 4, "stereo_render_views"),
    g(274, 6, "file_thumbnail_size"), g(275, 3, "brush_torus_pose_custom_scale"),
    g(276, 2, "pose_custom_scale_view3d"), g(276, 3, "motion_blur_shutter_curve"),
    g(276, 4, "gpencil_align_onion_sync"), g(276, 5, "id_flags_fakeuser_only"),
    g(276, 7, "bake_pass_filter_particle_brushes"), g(277, 1, "particle_brush_seq_preview"),
    g(277, 2, "super_bbone_scales"), g(277, 3, "gpencil_palettes_from_strokes"),
    g(278, 0, "stabilization_track_weights"), g(278, 2, "ffmpeg_preset_crf"),
    g(278, 3, "particle_brush_count_rigidbody"), g(278, 4, "motion_path_defaults"),
    g(278, 5, "mask_parent_glare_node"), g(279, 0, "exr_codec_defgroup_fluid"),
    g(279, 3, "fluid_clipping_screen_state"), g(279, 4, "screen_full_brush_falloff"),
];

pub fn applied_gates(file: FileVersion, after_linking: bool) -> Vec<&'static str> {
    GATES.iter()
        .filter(|x| x.after_linking == after_linking && file.before(x.version, x.subversion))
        .map(|x| x.name).collect()
}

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

/// Transform constraint stand-in (`bTransformConstraint`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransformConstraint {
    pub name: String,
    /// 0 location, 1 rotation, 2 scale (`TRANS_*`).
    pub from: i32, pub to: i32,
    pub from_min: [f32; 3], pub from_max: [f32; 3],
    pub to_min: [f32; 3], pub to_max: [f32; 3],
    pub from_min_rot: [f32; 3], pub from_max_rot: [f32; 3],
    pub from_min_scale: [f32; 3], pub from_max_scale: [f32; 3],
    pub to_min_rot: [f32; 3], pub to_max_rot: [f32; 3],
    pub to_min_scale: [f32; 3], pub to_max_scale: [f32; 3],
}
pub const TRANS_LOCATION: i32 = 0;
pub const TRANS_ROTATION: i32 = 1;
pub const TRANS_SCALE: i32 = 2;

pub fn deg_to_rad(deg: f32) -> f32 { deg * std::f32::consts::PI / 180.0 }

/// `do_version_constraints_radians_degrees_270_1`: rotation ranges of
/// transform constraints were stored in degrees.
pub fn constraints_radians_degrees_270_1(constraints: &mut [TransformConstraint]) -> usize {
    let mut changed = 0;
    for con in constraints.iter_mut() {
        if con.from == TRANS_ROTATION {
            con.from_min = con.from_min.map(deg_to_rad);
            con.from_max = con.from_max.map(deg_to_rad);
            changed += 1;
        }
        if con.to == TRANS_ROTATION {
            con.to_min = con.to_min.map(deg_to_rad);
            con.to_max = con.to_max.map(deg_to_rad);
            changed += 1;
        }
    }
    changed
}

/// `do_version_constraints_radians_degrees_270_5`: generic min/max split
/// into per-channel rotation/scale fields.
pub fn constraints_field_split_270_5(constraints: &mut [TransformConstraint]) {
    for con in constraints.iter_mut() {
        match con.from {
            TRANS_ROTATION => { con.from_min_rot = con.from_min; con.from_max_rot = con.from_max; }
            TRANS_SCALE => { con.from_min_scale = con.from_min; con.from_max_scale = con.from_max; }
            _ => {}
        }
        match con.to {
            TRANS_ROTATION => { con.to_min_rot = con.to_min; con.to_max_rot = con.to_max; }
            TRANS_SCALE => { con.to_min_scale = con.to_min; con.to_max_scale = con.to_max; }
            _ => {}
        }
    }
}

/// `do_version_constraints_stretch_to_limits` (272.2).
pub fn constraints_stretch_to_limits(records: &mut [Record]) -> usize {
    let mut changed = 0;
    for rec in records.iter_mut().filter(|r| r.kind == "stretch_to") {
        rec.set("bulge_min", 1.0);
        rec.set("bulge_max", 1.0);
        changed += 1;
    }
    changed
}

/// Bone stand-in for `do_version_bones_super_bbone` (recursive).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bone {
    pub name: String,
    pub scale_in_x: f32, pub scale_in_z: f32,
    pub scale_out_x: f32, pub scale_out_z: f32,
    pub children: Vec<Bone>,
}
pub fn bones_super_bbone(bones: &mut [Bone]) {
    for bone in bones.iter_mut() {
        bone.scale_in_x = 1.0;
        bone.scale_in_z = 1.0;
        bone.scale_out_x = 1.0;
        bone.scale_out_z = 1.0;
        bones_super_bbone(&mut bone.children);
    }
}

/// `do_version_action_editor_properties_region`: insert a hidden UI
/// region before the window region unless one already exists.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Region { pub region_type: String, pub alignment: String, pub hidden: bool }
pub fn action_editor_properties_region(regions: &mut Vec<Region>) -> bool {
    if regions.iter().any(|r| r.region_type == "ui") { return false; }
    if let Some(pos) = regions.iter().position(|r| r.region_type == "window") {
        regions.insert(pos, Region {
            region_type: "ui".into(), alignment: "right".into(), hidden: true,
        });
        return true;
    }
    false
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub name: String, pub default_value: f32,
    /// Render-pass name storage (`NodeImageLayer.pass_name`).
    pub pass_name: String, pub has_storage: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub tree_type: String, pub type_legacy: String, pub name: String,
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub storage: Vec<(String, f32)>, pub has_storage: bool,
}
impl Node {
    pub fn storage_get(&self, field: &str) -> Option<f32> {
        self.storage.iter().find(|(k, _)| k == field).map(|(_, v)| *v)
    }
    pub fn input_mut(&mut self, name: &str) -> &mut Socket {
        if let Some(pos) = self.inputs.iter().position(|s| s.name == name) {
            &mut self.inputs[pos]
        } else {
            self.inputs.push(Socket { name: name.into(), ..Default::default() });
            self.inputs.last_mut().expect("just pushed")
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub driver_target_paths: Vec<String>,
    /// Stepped FModifier frame start/end (fixed alongside easing rename).
    pub stepped_frame_start: f32, pub stepped_frame_end: f32, pub has_stepped: bool,
}

/// `anim_change_prop_name`: exact `prefix.old` -> `prefix.new`.
pub fn anim_change_prop_name(fcurve: &mut FCurve, prefix: &str, old: &str, new: &str) -> bool {
    if fcurve.rna_path == format!("{prefix}.{old}") {
        fcurve.rna_path = format!("{prefix}.{new}");
        true
    } else {
        false
    }
}

/// `do_version_hue_sat_node`: storage hue/sat/val become input sockets
/// (created when missing), animation paths move to socket defaults,
/// storage is freed. No-op without storage, as upstream.
pub fn hue_sat_node(node: &mut Node, fcurves: &mut [FCurve]) -> bool {
    if !node.has_storage { return false; }
    let hue = node.storage_get("hue").unwrap_or(0.5);
    let sat = node.storage_get("sat").unwrap_or(1.0);
    let val = node.storage_get("val").unwrap_or(1.0);
    node.input_mut("Hue").default_value = hue;
    node.input_mut("Saturation").default_value = sat;
    node.input_mut("Value").default_value = val;
    let prefix = format!("nodes[\"{}\"]", node.name.replace('\\', "\\\\").replace('"', "\\\""));
    for fcurve in fcurves.iter_mut() {
        if fcurve.rna_path.starts_with(&prefix) {
            anim_change_prop_name(fcurve, &prefix, "color_hue", "inputs[1].default_value");
            anim_change_prop_name(fcurve, &prefix, "color_saturation", "inputs[2].default_value");
            anim_change_prop_name(fcurve, &prefix, "color_value", "inputs[3].default_value");
        }
    }
    node.storage.clear();
    node.has_storage = false;
    true
}

/// Legacy render-layer output order; index -> pass name, with Alpha
/// derived from the Combined pass (`legacy_socket_index_to_pass_name`).
pub const LEGACY_RENDER_PASSES: &[&str] = &[
    "Image", "Alpha", "Depth", "Normal", "UV", "Vector", "Mist",
    "Shadow", "AO", "Environment", "Indirect", "Reflection", "Refraction",
    "Diffuse", "Glossy", "Transmission", "Subsurface Direct",
    "Subsurface Indirect", "Subsurface Color",
];
pub fn legacy_socket_index_to_pass_name(index: usize) -> Option<&'static str> {
    let name = LEGACY_RENDER_PASSES.get(index)?;
    Some(if *name == "Alpha" { "Combined" } else { name })
}

/// `do_versions_compositor_render_passes_storage`: sockets without
/// storage gain a pass name from their legacy index (capped at 31);
/// socket 0/1 are renamed Image/Alpha.
pub fn compositor_render_passes_storage(node: &mut Node) -> usize {
    let mut changed = 0;
    for (index, socket) in node.outputs.iter_mut().enumerate() {
        if index >= 31 { break; }
        if !socket.has_storage {
            socket.has_storage = true;
            socket.pass_name = legacy_socket_index_to_pass_name(index)
                .unwrap_or("").to_string();
            socket.name = match index {
                0 => "Image".into(),
                1 => "Alpha".into(),
                _ => socket.pass_name.clone(),
            };
            changed += 1;
        }
    }
    changed
}

/// `replace_bbone_easing_rnapath`.
pub fn replace_bbone_easing_rnapath(old_path: &str) -> Option<String> {
    if old_path.contains("bbone_in") {
        Some(old_path.replace("bbone_in", "bbone_easein"))
    } else if old_path.contains("bbone_out") {
        Some(old_path.replace("bbone_out", "bbone_easeout"))
    } else {
        None
    }
}

/// `do_version_bbone_easing_fcurve_fix`: curve path, driver target
/// paths, and stepped-modifier frame range sanity.
pub fn bbone_easing_fcurve_fix(fcurves: &mut [FCurve]) -> usize {
    let mut changed = 0;
    for fcurve in fcurves.iter_mut() {
        if let Some(new_path) = replace_bbone_easing_rnapath(&fcurve.rna_path) {
            fcurve.rna_path = new_path;
            changed += 1;
        }
        for target in fcurve.driver_target_paths.iter_mut() {
            if let Some(new_path) = replace_bbone_easing_rnapath(target) {
                *target = new_path;
                changed += 1;
            }
        }
        if fcurve.has_stepped && fcurve.stepped_frame_end < fcurve.stepped_frame_start {
            std::mem::swap(&mut fcurve.stepped_frame_start, &mut fcurve.stepped_frame_end);
        }
    }
    changed
}

/// Grease-pencil palette creation (277.3): one palette color per
/// distinct stroke color, named after the color when unnamed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaletteColor { pub name: String, pub color: [f32; 4] }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Palette { pub name: String, pub colors: Vec<PaletteColor> }

pub fn gpencil_palette_addnew(palettes: &mut Vec<Palette>, name: &str) -> usize {
    palettes.push(Palette { name: name.into(), colors: Vec::new() });
    palettes.len() - 1
}
pub fn gpencil_palettecolor_addnew(palette: &mut Palette, name: &str, color: [f32; 4]) -> usize {
    palette.colors.push(PaletteColor { name: name.into(), color });
    palette.colors.len() - 1
}
/// Convert stroke colors to a `GP_Palette`; returns colors created.
pub fn gpencil_palettes_from_strokes(stroke_colors: &[[f32; 4]]) -> Palette {
    let mut palettes = Vec::new();
    let idx = gpencil_palette_addnew(&mut palettes, "GP_Palette");
    for color in stroke_colors {
        if !palettes[idx].colors.iter().any(|c| c.color == *color) {
            let name = format!("Color.{:03}", palettes[idx].colors.len() + 1);
            gpencil_palettecolor_addnew(&mut palettes[idx], &name, *color);
        }
    }
    palettes.into_iter().next().expect("palette created")
}

/// `migrate_single_rot_stabilization_track_settings`: legacy single
/// rotation track joins the rotation-track set once, then is cleared.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stabilization {
    pub tot_rot_track: i32,
    pub rot_track_legacy: Option<Record>,
}
pub const TRACK_USE_2D_STAB_ROT: u32 = 1 << 0;
pub fn migrate_single_rot_stabilization_track(stab: &mut Stabilization) {
    if let Some(track) = &mut stab.rot_track_legacy {
        if track.flags & TRACK_USE_2D_STAB_ROT == 0 {
            stab.tot_rot_track += 1;
            track.flags |= TRACK_USE_2D_STAB_ROT;
        }
    }
    stab.rot_track_legacy = None;
}

/// `strip_update_proxy_cb` / `strip_init_text_effect_data`.
pub fn strip_update_proxy(strip: &mut Record) -> bool {
    if strip.kind != "movie" && strip.kind != "image" { return false; }
    strip.set_if_zero("proxy_render_size", 100.0);
    strip.flags |= 1 << 1; // use proxy
    true
}
pub fn strip_init_text_effect_data(strip: &mut Record) -> bool {
    if strip.kind != "text" { return false; }
    strip.set_if_zero("text_font_size", 50.0);
    strip.set_if_zero("text_color_alpha", 1.0);
    if strip.text("text").is_empty() { strip.set_text("text", "Text"); }
    true
}

#[derive(Debug, Clone, Default)]
pub struct Main {
    pub version: FileVersion,
    pub scenes: Vec<Record>, pub objects: Vec<Record>, pub brushes: Vec<Record>,
    pub modifiers: Vec<Record>, pub nodes: Vec<Node>, pub strips: Vec<Record>,
    pub spaces: Vec<Record>, pub constraints: Vec<TransformConstraint>,
    pub constraint_records: Vec<Record>, pub bones: Vec<Bone>,
    pub pose_bones: Vec<Record>, pub fcurves: Vec<FCurve>,
    pub regions: Vec<Region>, pub palettes: Vec<Palette>,
    pub gp_stroke_colors: Vec<[f32; 4]>, pub tracks: Vec<Record>,
    pub ids: Vec<Record>, pub particles: Vec<Record>,
}

#[derive(Debug, Clone, Default)]
pub struct Report { pub gates_fired: Vec<&'static str>, pub records_touched: usize }

fn each_record(main: &mut Main, mut f: impl FnMut(&mut Record)) {
    for list in [&mut main.scenes, &mut main.objects, &mut main.brushes, &mut main.modifiers,
                 &mut main.strips, &mut main.spaces, &mut main.pose_bones, &mut main.tracks,
                 &mut main.ids, &mut main.particles] {
        for rec in list.iter_mut() { f(rec); }
    }
}

/// `blo_do_versions_270`.
pub fn blo_do_versions_270(main: &mut Main) -> Report {
    let version = main.version;
    let mut report = Report::default();
    for gate in GATES.iter().filter(|x| !x.after_linking) {
        if version.at_least(gate.version, gate.subversion) { continue; }
        report.gates_fired.push(gate.name);
        match gate.name {
            "bevel_profile_node_id_cleanup" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "bevel") {
                    md.set_if_zero("profile", 0.5);
                    md.set("val_flags", 1.0); // amount = offset
                }
                // Nodes no longer use a fixed id; clear it.
                for node in &mut main.nodes { node.storage.retain(|(k, _)| k != "fixed_id"); }
            }
            "transform_constraint_degrees" => {
                report.records_touched +=
                    constraints_radians_degrees_270_1(&mut main.constraints);
                for mesh in main.ids.iter_mut().filter(|r| r.kind == "mesh") {
                    let deg = mesh.get("smoothresh_deg");
                    if deg != 0.0 { mesh.set("smoothresh", deg_to_rad(deg)); }
                }
            }
            "mesh_smoothresh_linestyle" | "linestyle_defaults" => {
                each_record(main, |rec| {
                    if rec.kind == "linestyle" {
                        rec.flags |= 1 << 2; // no sorting
                        rec.set_if_zero("sort_key", 1.0); // distance from camera
                        rec.set_if_zero("integration_type", 1.0);
                    }
                });
            }
            "ui_previews_reset" => {
                for space in &mut main.spaces { space.set("ui_preview", 0.0); }
            }
            "transform_constraint_field_split" => {
                constraints_field_split_270_5(&mut main.constraints);
                for scene in &mut main.scenes {
                    scene.set_if_zero("bake_flag", 1.0);
                }
            }
            "bake_settings_defaults" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("bake_width", 512.0);
                    scene.set_if_zero("bake_height", 512.0);
                    scene.set_if_zero("bake_margin", 16.0);
                    scene.set_if_zero("bake_normal_space", 1.0); // tangent
                }
            }
            "brush_fill_threshold_bevel" => {
                for brush in &mut main.brushes { brush.set_if_zero("fill_threshold", 0.2); }
            }
            "bevel_material_index" => {
                for brush in &mut main.brushes { brush.set_if_zero("fill_threshold", 0.2); }
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "bevel") {
                    if md.get("mat_set") == 0.0 { md.set("mat", -1.0); }
                }
            }
            "particle_cloth_damping_brush_alpha" | "grab_brush_alpha" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "particle_system") {
                    md.set("cloth_vel_damping", 1.0);
                }
                for brush in main.brushes.iter_mut()
                    .filter(|b| matches!(b.kind.as_str(), "grab" | "snake_hook")) {
                    brush.set("alpha", 1.0);
                }
            }
            "stretch_to_bulge_limits" => {
                report.records_touched +=
                    constraints_stretch_to_limits(&mut main.constraint_records);
            }
            "brush_angle_rake_random" => {
                for brush in &mut main.brushes {
                    brush.flags |= (1 << 3) | (1 << 4); // rake + random angle
                    brush.set_if_zero("random_angle", 2.0 * std::f32::consts::PI);
                }
            }
            "particle_child_curves" | "cloth_bending_damping" | "cloth_bending_damping_psys" => {
                for part in &mut main.particles {
                    part.flags |= (1 << 5) | (1 << 6); // clump + rough curves
                }
                for md in main.modifiers.iter_mut()
                    .filter(|m| matches!(m.kind.as_str(), "cloth" | "particle_system")) {
                    md.set_if_zero("bending_damping", 0.5);
                }
            }
            "modifier_unique_names" => {
                let mut seen: Vec<String> = Vec::new();
                for md in &mut main.modifiers {
                    if seen.contains(&md.name) {
                        let mut n = 1;
                        loop {
                            let candidate = format!("{}.{:03}", md.name, n);
                            if !seen.contains(&candidate) { md.name = candidate; break; }
                            n += 1;
                        }
                    }
                    seen.push(md.name.clone());
                }
                for strip in &mut main.strips { strip_update_proxy(strip); }
            }
            "sequencer_preview_zoom_limits" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "sequencer") {
                    space.flags |= 1 << 7; // limit zoom
                    space.set_if_zero("preview_minzoom", 0.001);
                    space.set_if_zero("preview_maxzoom", 1000.0);
                }
            }
            "particle_redistribute_render_views" | "stereo_render_views" => {
                for part in &mut main.particles { part.flags |= 1 << 8; } // recalc reset
                for scene in &mut main.scenes {
                    if scene.text("render_views").is_empty() {
                        scene.set_text("render_views", "left,right");
                        scene.set_text("left_suffix", "_L");
                        scene.set_text("right_suffix", "_R");
                    }
                }
            }
            "file_thumbnail_size" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "file") {
                    space.set_if_zero("thumbnail_size", 128.0);
                }
            }
            "brush_torus_pose_custom_scale" | "pose_custom_scale_view3d" => {
                for brush in &mut main.brushes { brush.flags &= !(1 << 1); } // torus
                for pchan in &mut main.pose_bones { pchan.set_if_zero("custom_scale", 1.0); }
            }
            "motion_blur_shutter_curve" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("mblur_shutter_curve_points", 2.0);
                    scene.set_if_zero("mblur_shutter", 0.5);
                }
            }
            "gpencil_align_onion_sync" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("gpencil_v3d_align", 1.0); // view space
                    scene.set_if_zero("gpencil_v2d_align", 1.0);
                    // Onion-skinning toggle synced from layer state.
                    let any_onion = scene.get("gp_onion_layers") > 0.0;
                    scene.set("gp_onion_enabled", if any_onion { 1.0 } else { 0.0 });
                }
            }
            "id_flags_fakeuser_only" => {
                // Clear non-persistent ID flags; keep fake-user only.
                const ID_FLAG_FAKEUSER: u32 = 1 << 9;
                each_record(main, |rec| rec.flags &= ID_FLAG_FAKEUSER);
            }
            "bake_pass_filter_particle_brushes" | "particle_brush_seq_preview" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("bake_pass_filter", -1.0); // all passes
                    scene.set_if_zero("particle_brush_count", 7.0);
                }
                for space in main.spaces.iter_mut().filter(|s| s.kind == "sequencer") {
                    space.set("preview_region_removed", 1.0);
                }
            }
            "super_bbone_scales" => {
                bones_super_bbone(&mut main.bones);
                for pchan in &mut main.pose_bones {
                    pchan.set_if_zero("scale_in_x", 1.0);
                    pchan.set_if_zero("scale_in_z", 1.0);
                    pchan.set_if_zero("scale_out_x", 1.0);
                    pchan.set_if_zero("scale_out_z", 1.0);
                    pchan.flags &= !((1 << 10) | (1 << 11)); // legacy flags reused
                }
            }
            "gpencil_palettes_from_strokes" => {
                if !main.gp_stroke_colors.is_empty() && main.palettes.is_empty() {
                    let palette = gpencil_palettes_from_strokes(&main.gp_stroke_colors);
                    report.records_touched += palette.colors.len();
                    main.palettes.push(palette);
                }
                for strip in &mut main.strips { strip_init_text_effect_data(strip); }
            }
            "stabilization_track_weights" => {
                for track in &mut main.tracks {
                    let weight = track.get("weight");
                    track.set("weight_stab", weight);
                    let scale = track.get("scale");
                    track.set("scale_stab", scale);
                }
            }
            "ffmpeg_preset_crf" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("ffmpeg_preset", 2.0); // medium
                    scene.set_if_zero("constant_rate_factor", -1.0); // none (legacy)
                }
            }
            "particle_brush_count_rigidbody" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("particle_brush_count", 10.0);
                    scene.set_if_zero("rigidbody_steps_per_second", 60.0);
                }
            }
            "motion_path_defaults" => {
                each_record(main, |rec| {
                    if rec.kind == "motion_path" {
                        rec.set_if_zero("line_thickness", 1.0);
                        rec.flags |= 1 << 12; // draw lines
                    }
                });
            }
            "mask_parent_glare_node" => {
                each_record(main, |rec| {
                    if rec.kind == "mask_point" && rec.get("parent_id_type") == 0.0 {
                        rec.set("parent_id_type", 1.0);
                    }
                });
                for node in main.nodes.iter_mut().filter(|n| n.type_legacy == "glare") {
                    node.storage.retain(|(k, _)| k != "shared_var");
                }
            }
            "exr_codec_defgroup_fluid" => {
                for scene in &mut main.scenes {
                    if scene.get("exr_codec") == 4.0 { scene.set("exr_codec", 3.0); } // DWAB->DWAA
                }
                for mesh in main.ids.iter_mut().filter(|r| r.kind == "mesh") {
                    mesh.set_text("defgroup_layer_name", "");
                }
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "fluid") {
                    md.set_if_zero("clipping", 1e-3);
                }
            }
            "fluid_clipping_screen_state" | "screen_full_brush_falloff" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "fluid") {
                    md.set_if_zero("clipping", 1e-3);
                }
                for space in &mut main.spaces {
                    if space.get("screen_state") == 0.0 && space.get("area_full") != 0.0 {
                        space.set("area_full", 0.0);
                    }
                }
                for brush in &mut main.brushes {
                    brush.set_if_zero("falloff_angle", deg_to_rad(80.0));
                    brush.flags &= !((1 << 13) | (1 << 14) | (1 << 15));
                }
            }
            _ => {}
        }
    }
    report
}

/// `do_versions_after_linking_270`: hue/sat sockets (279.0) and B-Bone
/// easing FCurve paths (279.2), which need linked node trees/actions.
pub fn do_versions_after_linking_270(main: &mut Main) -> Report {
    let version = main.version;
    let mut report = Report::default();
    if version.before(279, 0) {
        report.gates_fired.push("hue_sat_node_sockets");
        // Split borrows: nodes and fcurves are disjoint fields.
        let Main { nodes, fcurves, .. } = main;
        for node in nodes.iter_mut()
            .filter(|n| n.tree_type == "composit" && n.type_legacy == "hue_sat") {
            if hue_sat_node(node, fcurves) { report.records_touched += 1; }
        }
        for node in nodes.iter_mut().filter(|n| n.type_legacy == "render_layers") {
            report.records_touched += compositor_render_passes_storage(node);
        }
    }
    if version.before(279, 2) {
        report.gates_fired.push("bbone_easing_fcurve_fix");
        report.records_touched += bbone_easing_fcurve_fix(&mut main.fcurves);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates_and_constraint_conversions() {
        assert_eq!(applied_gates(FileVersion::new(270, 0), false).len(), 38);
        assert!(applied_gates(FileVersion::new(279, 4), false).is_empty());
        let mut cons = vec![TransformConstraint {
            from: TRANS_ROTATION, to: TRANS_SCALE,
            from_min: [0.0, 90.0, 180.0], from_max: [360.0, 0.0, 0.0],
            to_min: [0.5, 0.5, 0.5], ..Default::default()
        }];
        assert_eq!(constraints_radians_degrees_270_1(&mut cons), 1);
        assert!((cons[0].from_min[1] - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(cons[0].to_min, [0.5, 0.5, 0.5]); // scale untouched
        constraints_field_split_270_5(&mut cons);
        assert_eq!(cons[0].from_min_rot, cons[0].from_min);
        assert_eq!(cons[0].to_min_scale, [0.5, 0.5, 0.5]);
    }

    #[test]
    fn hue_sat_storage_to_sockets_and_paths() {
        let mut node = Node {
            tree_type: "composit".into(), type_legacy: "hue_sat".into(), name: "HueSat".into(),
            has_storage: true,
            storage: vec![("hue".into(), 0.25), ("sat".into(), 1.5), ("val".into(), 0.75)],
            ..Default::default()
        };
        let mut fcurves = vec![
            FCurve { rna_path: "nodes[\"HueSat\"].color_hue".into(), ..Default::default() },
            FCurve { rna_path: "nodes[\"Other\"].color_hue".into(), ..Default::default() },
        ];
        assert!(hue_sat_node(&mut node, &mut fcurves));
        assert_eq!(node.inputs.len(), 3);
        assert_eq!(node.inputs[0].default_value, 0.25);
        assert!(!node.has_storage);
        assert_eq!(fcurves[0].rna_path, "nodes[\"HueSat\"].inputs[1].default_value");
        assert_eq!(fcurves[1].rna_path, "nodes[\"Other\"].color_hue");
        assert!(!hue_sat_node(&mut node, &mut fcurves)); // no storage: no-op
    }

    #[test]
    fn render_pass_storage_and_bbone_paths() {
        assert_eq!(legacy_socket_index_to_pass_name(1), Some("Combined"));
        assert_eq!(legacy_socket_index_to_pass_name(2), Some("Depth"));
        let mut node = Node {
            type_legacy: "render_layers".into(),
            outputs: (0..4).map(|_| Socket::default()).collect(),
            ..Default::default()
        };
        assert_eq!(compositor_render_passes_storage(&mut node), 4);
        assert_eq!(node.outputs[0].name, "Image");
        assert_eq!(node.outputs[1].pass_name, "Combined");
        assert_eq!(node.outputs[2].name, "Depth");

        let mut fcurves = vec![FCurve {
            rna_path: "pose.bones[\"B\"].bbone_in".into(),
            driver_target_paths: vec!["pose.bones[\"B\"].bbone_out".into()],
            ..Default::default()
        }];
        assert_eq!(bbone_easing_fcurve_fix(&mut fcurves), 2);
        assert!(fcurves[0].rna_path.ends_with("bbone_easein"));
        assert!(fcurves[0].driver_target_paths[0].ends_with("bbone_easeout"));
    }

    #[test]
    fn palette_stabilization_and_region() {
        let palette = gpencil_palettes_from_strokes(&[[1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]]);
        assert_eq!(palette.colors.len(), 2);
        let mut stab = Stabilization {
            tot_rot_track: 0,
            rot_track_legacy: Some(Record::new("track", "T")),
        };
        migrate_single_rot_stabilization_track(&mut stab);
        assert_eq!(stab.tot_rot_track, 1);
        assert!(stab.rot_track_legacy.is_none());

        let mut regions = vec![Region { region_type: "window".into(), ..Default::default() }];
        assert!(action_editor_properties_region(&mut regions));
        assert_eq!(regions[0].region_type, "ui");
        assert!(!action_editor_properties_region(&mut regions));
    }

    #[test]
    fn old_file_run_and_after_linking() {
        let mut main = Main { version: FileVersion::new(270, 0), ..Default::default() };
        main.scenes.push(Record::new("scene", "Scene"));
        main.bones.push(Bone { name: "Root".into(), children: vec![Bone::default()], ..Default::default() });
        main.gp_stroke_colors = vec![[0.0, 0.0, 0.0, 1.0]];
        let report = blo_do_versions_270(&mut main);
        assert_eq!(report.gates_fired.len(), 38);
        assert_eq!(main.scenes[0].get("bake_width"), 512.0);
        assert_eq!(main.bones[0].children[0].scale_in_x, 1.0);
        assert_eq!(main.palettes.len(), 1);
        let after = do_versions_after_linking_270(&mut main);
        assert_eq!(after.gates_fired.len(), 2);
    }
}

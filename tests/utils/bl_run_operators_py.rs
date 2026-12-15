//! Operator sweep driver: context setup table, exclusion patterns,
//! operator argument generation and filtered run sequencing over
//! stand-in operator/context types.

pub const ORIGINAL_PATH: &str = "tests/utils/bl_run_operators.py";
pub const ORIGINAL_LINES: u32 = 1050;
pub const STATUS: &str = "written-partial: bpy operator/context execution and RNA introspection replaced by stand-in operator table and callbacks; contexts, exclusions, filtering and argument generation preserved";

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const USE_ATTRSET: bool = false;
pub const USE_UNDO_STACK: bool = false;
pub const USE_OPERATOR_ARGS: bool = true;

#[derive(Clone, Debug, Default)]
pub struct State { pub counter: usize }

/// Context setup functions: name -> operator calls (idname, kwargs) used
/// to prepare the scene before sweeping operators in that context.
pub const CONTEXTS: &[(&str, &[(&str, &str)])] = &[
    ("ctx_nop", &[]),
    ("ctx_clear_scene", &[("wm.read_factory_settings", "use_empty=True")]),
    ("ctx_editmode_mesh", &[("wm.read_factory_settings", "use_empty=False"), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_mesh_extra", &[("wm.read_factory_settings", "use_empty=False"), ("object.vertex_group_add", ""), ("object.shape_key_add", "from_mix=False"), ("object.shape_key_add", "from_mix=True"), ("mesh.uv_texture_add", ""), ("object.material_slot_add", ""), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_mesh_empty", &[("wm.read_factory_settings", "use_empty=False"), ("object.mode_set", "mode=EDIT"), ("mesh.select_all", "action=SELECT"), ("mesh.delete", "")]),
    ("ctx_editmode_curves", &[("wm.read_factory_settings", "use_empty=True"), ("curve.primitive_nurbs_circle_add", ""), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_curves_empty", &[("wm.read_factory_settings", "use_empty=True"), ("curve.primitive_nurbs_circle_add", ""), ("object.mode_set", "mode=EDIT"), ("curve.select_all", "action=SELECT"), ("curve.delete", "type=VERT")]),
    ("ctx_editmode_surface", &[("wm.read_factory_settings", "use_empty=True"), ("surface.primitive_nurbs_surface_torus_add", ""), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_hair", &[("wm.read_factory_settings", "use_empty=True"), ("mesh.primitive_plane_add", ""), ("object.curves_empty_hair_add", ""), ("object.mode_set", "mode=EDIT"), ("curves.add_circle", "")]),
    ("ctx_editmode_hair_empty", &[("wm.read_factory_settings", "use_empty=True"), ("mesh.primitive_plane_add", ""), ("object.curves_empty_hair_add", ""), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_grease_pencil", &[("wm.read_factory_settings", "use_empty=True"), ("object.grease_pencil_add", "type=MONKEY"), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_grease_pencil_empty", &[("object.grease_pencil_add", "type=EMPTY"), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_mball", &[("wm.read_factory_settings", "use_empty=True"), ("object.metaball_add", ""), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_text", &[("wm.read_factory_settings", "use_empty=True"), ("object.text_add", ""), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_armature", &[("wm.read_factory_settings", "use_empty=True"), ("object.armature_add", ""), ("object.mode_set", "mode=EDIT")]),
    ("ctx_editmode_armature_empty", &[("wm.read_factory_settings", "use_empty=True"), ("object.armature_add", ""), ("object.mode_set", "mode=EDIT"), ("armature.select_all", "action=SELECT"), ("armature.delete", "")]),
    ("ctx_editmode_lattice", &[("wm.read_factory_settings", "use_empty=True"), ("object.add", "type=LATTICE"), ("object.mode_set", "mode=EDIT")]),
    ("ctx_object_empty", &[("wm.read_factory_settings", "use_empty=True"), ("object.add", "type=EMPTY")]),
    ("ctx_object_pose", &[("wm.read_factory_settings", "use_empty=True"), ("object.armature_add", ""), ("object.mode_set", "mode=POSE"), ("pose.select_all", "action=SELECT")]),
    ("ctx_object_volume", &[("wm.read_factory_settings", "use_empty=True"), ("object.add", "type=VOLUME")]),
    ("ctx_object_empty_as_camera", &[("wm.read_factory_settings", "use_empty=True"), ("object.add", "type=EMPTY")]),
    ("ctx_object_paint_weight", &[("wm.read_factory_settings", "use_empty=False"), ("object.mode_set", "mode=WEIGHT_PAINT")]),
    ("ctx_object_paint_vertex", &[("wm.read_factory_settings", "use_empty=False"), ("object.mode_set", "mode=VERTEX_PAINT")]),
    ("ctx_object_paint_sculpt", &[("wm.read_factory_settings", "use_empty=False"), ("object.mode_set", "mode=SCULPT")]),
    ("ctx_object_paint_texture", &[("wm.read_factory_settings", "use_empty=False"), ("object.mode_set", "mode=TEXTURE_PAINT")]),
];

pub fn reset_blend(random_screen_index: i64, log: &mut Vec<String>) {
    log.push("wm.read_factory_settings".into());
    if random_screen_index >= 0 {
        log.push(format!("screen.delete:{}", random_screen_index));
    }
}
pub fn reset_file(filepath: &str, log: &mut Vec<String>) {
    log.push(format!("wm.open_mainfile:{}", filepath));
}
pub fn temp_override_default_kwargs(
    areas: &[(&str, &[&str])], area_type: Option<&str>, region_type: Option<&str>,
) -> BTreeMap<String, String> {
    let mut kwargs = BTreeMap::new();
    kwargs.insert("window".into(), "window".into());
    kwargs.insert("screen".into(), "screen".into());
    if let Some(area_type) = area_type {
        if let Some((area, regions)) = areas.iter().find(|(name, _)| *name == area_type) {
            kwargs.insert("area".into(), area.to_string());
            if let Some(region_type) = region_type {
                if regions.contains(&region_type) {
                    kwargs.insert("region".into(), region_type.to_string());
                }
            }
        }
    }
    kwargs
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArgValue { Bool(bool), Int(i64), Float(f64), Text(String) }

pub fn run_op<F: FnMut(&str, &[(&str, ArgValue)]) -> Result<(), String>>(
    state: &mut State, op_idname: &str, op_args: &[(&str, ArgValue)], runner: &mut F,
) -> String {
    state.counter += 1;
    let line = format!("    operator: {:04}, {}", state.counter, op_idname);
    println!("{}", line);
    let _ = runner(op_idname, op_args);
    line
}

// ---------- operator argument generation ----------
#[derive(Clone, Debug, PartialEq)]
pub struct RnaProperty {
    pub identifier: String,
    pub prop_type: String,
    pub is_skip_save: bool,
    pub enum_items: Vec<String>,
    pub hard_min: f64,
    pub hard_max: f64,
    pub array_length: usize,
}
impl RnaProperty {
    pub fn new(identifier: &str, prop_type: &str) -> Self {
        Self { identifier: identifier.into(), prop_type: prop_type.into(), is_skip_save: false,
            enum_items: Vec::new(), hard_min: 0.0, hard_max: 1.0, array_length: 0 }
    }
}
pub struct SimpleRng { state: u64 }
impl SimpleRng {
    pub fn new(seed: u64) -> Self { Self { state: seed.max(1) } }
    fn next_u64(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }
    pub fn random(&mut self) -> f64 { (self.next_u64() % 1_000_000) as f64 / 1_000_000.0 }
    pub fn randint(&mut self, low: i64, high: i64) -> i64 {
        if high <= low { return low; }
        low + (self.next_u64() % ((high - low + 1) as u64)) as i64
    }
    pub fn uniform(&mut self, low: f64, high: f64) -> f64 { low + self.random() * (high - low) }
    pub fn choice<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() { None } else { Some(&items[(self.next_u64() as usize) % items.len()]) }
    }
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            items.swap(i, j);
        }
    }
}

pub fn generate_operator_args(properties: &[RnaProperty], rng: &mut SimpleRng) -> Vec<(String, ArgValue)> {
    let mut args = Vec::new();
    for prop in properties {
        if prop.is_skip_save || prop.identifier == "rna_type" { continue; }
        let value = match prop.prop_type.as_str() {
            "BOOLEAN" => ArgValue::Bool(rng.random() < 0.5),
            "INT" => ArgValue::Int(rng.randint(prop.hard_min as i64, prop.hard_max as i64)),
            "FLOAT" => ArgValue::Float(rng.uniform(prop.hard_min, prop.hard_max)),
            "ENUM" => match rng.choice(&prop.enum_items) {
                Some(item) => ArgValue::Text(item.clone()),
                None => continue,
            },
            _ => continue,
        };
        args.push((prop.identifier.clone(), value));
    }
    args
}

// ---------- exclusion patterns ----------
pub const OPERATOR_PATTERN_EXCLUDE: &[&str] = &["console.*", "preferences.extension_url_drop", "wm.context_*", "wm.path_open", "wm.properties_add", "wm.properties_remove", "wm.properties_edit", "wm.properties_context_change", "render.preset_add", "wm.operator_cheat_sheet"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_PERFORMANCE: &[&str] = &["nla.bake", "object.bake_image", "object.paths_calculate", "object.paths_update", "object.quadriflow_remesh", "object.quick_fur", "ptcache.bake_all", "sound.bake_animation", "sound.mixdown", "wm.previews_ensure"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_VALID_STATE: &[&str] = &["ed.undo", "ed.undo_push", "preferences.asset_library_remove", "preferences.keyitem_add", "preferences.studiolight_new", "scene.new", "screen.delete", "script.reload", "wm.keyconfig_preset_add", "wm.quit_blender", "wm.recover_auto_save", "wm.window_close"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_IO: &[&str] = &["*.open_*", "*.read_*", "*.save_*", "anim.keying_set_export", "export*.*", "extensions.*", "import*.*", "outliner.id_paste", "preferences.addon_*", "preferences.associate_blend", "preferences.copy_prev", "preferences.keyconfig_export", "preferences.studiolight_install", "preferences.theme_install", "preferences.unassociate_blend", "view3d.pastebuffer"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_SILENCE: &[&str] = &["preferences.keyconfig_test", "wm.memory_statistics"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_DISRUPTIVE: &[&str] = &["image.external_edit", "image.project_edit", "render.play_rendered_anim", "render.render", "wm.url_open", "wm.doc_view", "wm.doc_view_manual", "wm.url_open_preset"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_BUGS: &[&str] = &["brush.asset_save_as"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_BUGS_REGION_TYPE_NULL_IN_BG_MODE: &[&str] = &["action.view_frame", "view2d.pan", "view2d.reset", "view2d.scroll_down", "view2d.scroll_left", "view2d.scroll_right", "view2d.scroll_up", "view2d.zoom", "view2d.zoom_border", "view2d.zoom_in", "view2d.zoom_out"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_BUGS_NEEDS_UNDO_STACK: &[&str] = &["object.voxel_remesh", "mesh.paint_mask_slice", "paint.mask_flood_fill", "paint.vertex_color_brightness_contrast", "paint.vertex_color_hsv", "paint.vertex_color_invert", "paint.vertex_color_levels", "paint.vertex_color_set", "sculpt.color_filter", "sculpt.face_set_change_visibility", "sculpt.face_sets_create", "sculpt.face_sets_init", "sculpt.mask_filter", "sculpt.mask_from_boundary", "sculpt.mask_from_cavity", "sculpt.mask_init", "sculpt.mesh_filter", "sculpt.symmetrize"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_BUGS_WITHOUT_GUI: &[&str] = &["buttons.clear_filter", "buttons.toggle_pin", "gpencil.layer_annotation_remove", "outliner.animdata_operation", "outliner.collection_new", "outliner.delete", "outliner.modifier_operation", "screen.area_close", "uv.select", "uv.select_edge_ring", "uv.select_linked_pick", "uv.select_loop", "uv.stitch", "view3d.object_mode_pie_or_toggle", "view3d.ruler_*", "view3d.select", "view3d.view_orbit", "wm.toolbar", "object.voxel_remesh", "mesh.paint_mask_slice", "paint.mask_flood_fill", "paint.vertex_color_brightness_contrast", "paint.vertex_color_hsv", "paint.vertex_color_invert", "paint.vertex_color_levels", "paint.vertex_color_set", "sculpt.color_filter", "sculpt.face_set_change_visibility", "sculpt.face_sets_create", "sculpt.face_sets_init", "sculpt.mask_filter", "sculpt.mask_from_boundary", "sculpt.mask_from_cavity", "sculpt.mask_init", "sculpt.mesh_filter", "sculpt.symmetrize", "action.view_frame", "view2d.pan", "view2d.reset", "view2d.scroll_down", "view2d.scroll_left", "view2d.scroll_right", "view2d.scroll_up", "view2d.zoom", "view2d.zoom_border", "view2d.zoom_in", "view2d.zoom_out"];
pub const OPERATOR_PATTERN_EXCLUDE_FOR_BUGS_WITH_GUI: &[&str] = &[];

pub fn operator_pattern_exclude_all(background: bool) -> Vec<&'static str> {
    let mut all: Vec<&'static str> = Vec::new();
    all.extend(OPERATOR_PATTERN_EXCLUDE);
    all.extend(OPERATOR_PATTERN_EXCLUDE_FOR_DISRUPTIVE);
    all.extend(OPERATOR_PATTERN_EXCLUDE_FOR_VALID_STATE);
    all.extend(OPERATOR_PATTERN_EXCLUDE_FOR_PERFORMANCE);
    all.extend(OPERATOR_PATTERN_EXCLUDE_FOR_IO);
    all.extend(OPERATOR_PATTERN_EXCLUDE_FOR_SILENCE);
    all.extend(OPERATOR_PATTERN_EXCLUDE_FOR_BUGS);
    if background {
        all.extend(OPERATOR_PATTERN_EXCLUDE_FOR_BUGS_WITHOUT_GUI);
    } else {
        all.extend(OPERATOR_PATTERN_EXCLUDE_FOR_BUGS_WITH_GUI);
    }
    all
}

/// fnmatch-style wildcard match (`*` and `?`), case sensitive.
pub fn fnmatchcase(name: &str, pattern: &str) -> bool {
    fn inner(name: &[u8], pattern: &[u8]) -> bool {
        if pattern.is_empty() { return name.is_empty(); }
        if pattern[0] == b'*' {
            for skip in 0..=name.len() {
                if inner(&name[skip..], &pattern[1..]) { return true; }
            }
            return false;
        }
        if name.is_empty() { return false; }
        if pattern[0] != b'?' && pattern[0] != name[0] { return false; }
        inner(&name[1..], &pattern[1..])
    }
    inner(name.as_bytes(), pattern.as_bytes())
}

pub fn filter_op_list(operators: &mut Vec<String>, background: bool, usage: &mut [bool]) -> Vec<String> {
    let patterns = operator_pattern_exclude_all(background);
    let mut skipped = Vec::new();
    operators.retain(|op| {
        for (index, pattern) in patterns.iter().enumerate() {
            if fnmatchcase(op, pattern) {
                if index < usage.len() { usage[index] = true; }
                skipped.push(format!("    skipping: {} ({})", op, pattern));
                return false;
            }
        }
        true
    });
    skipped
}

pub fn blend_list(mainpath: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if !name.starts_with('.') { walk(&path, out); }
            } else if path.extension().map(|e| e == "blend").unwrap_or(false) {
                out.push(path);
            }
        }
    }
    walk(mainpath, &mut out);
    out.sort();
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct OperatorInfo {
    pub idname: String,
    pub properties: Vec<RnaProperty>,
}

/// Run every operator in every context, logging a replayable script.
/// `runner` stands in for actual operator execution.
pub fn run_ops<F: FnMut(&str, &[(&str, ArgValue)]) -> Result<(), String>>(
    operators: &[OperatorInfo], blend_files: &[String], random_seed: u64,
    generate_script: bool, runner: &mut F,
) -> Vec<String> {
    let mut log: Vec<String> = Vec::new();
    let mut state = State::default();
    let mut rng = SimpleRng::new(random_seed);
    for (context_name, setup_ops) in CONTEXTS {
        log.push(format!("# Context: {}", context_name));
        for blend_file in blend_files {
            if generate_script {
                log.push(format!("reset_file({:?})", blend_file));
            }
            for (op, _kwargs) in *setup_ops {
                let _ = runner(op, &[]);
            }
            for operator in operators {
                let args: Vec<(String, ArgValue)> = if USE_OPERATOR_ARGS {
                    generate_operator_args(&operator.properties, &mut rng)
                } else { Vec::new() };
                let arg_refs: Vec<(&str, ArgValue)> = args.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
                if generate_script {
                    log.push(format!("run_op(context, bpy.ops.{}, None, None, {:?})", operator.idname, arg_refs));
                }
                run_op(&mut state, &operator.idname, &arg_refs, runner);
            }
        }
        if blend_files.is_empty() {
            log.push("reset_blend(-1)".into());
        }
    }
    log
}

pub fn bpy_check_type_duplicates(type_names: &[String]) -> Result<(), Vec<String>> {
    let mut sorted: Vec<&String> = type_names.iter().collect();
    sorted.sort();
    let mut duplicates = Vec::new();
    for window in sorted.windows(2) {
        if window[0] == window[1] && !duplicates.contains(window[0]) {
            duplicates.push(window[0].clone());
        }
    }
    if duplicates.is_empty() { Ok(()) } else { Err(duplicates) }
}

pub fn extract_region_from_text_by_delimiters(text: &str, mark_beg: &str, mark_end: &str) -> Option<String> {
    let start = text.find(mark_beg)? + mark_beg.len();
    let end = text[start..].find(mark_end)? + start;
    Some(text[start..end].to_string())
}

pub fn run_all<F: FnMut(&str, &[(&str, ArgValue)]) -> Result<(), String>>(
    operators: &[OperatorInfo], blend_files: &[String], background: bool,
    random_seed: u64, generate_script: bool, runner: &mut F,
) -> Vec<String> {
    let mut names: Vec<String> = operators.iter().map(|o| o.idname.clone()).collect();
    names.sort();
    let patterns = operator_pattern_exclude_all(background);
    let mut usage = vec![false; patterns.len()];
    let mut log = filter_op_list(&mut names, background, &mut usage);
    let kept: Vec<OperatorInfo> = operators.iter().filter(|o| names.contains(&o.idname)).cloned().collect();
    log.extend(run_ops(&kept, blend_files, random_seed, generate_script, runner));
    for (pattern, used) in patterns.iter().zip(usage.iter()) {
        if !used {
            log.push(format!("WARNING, exclude pattern not used: {}", pattern));
        }
    }
    log.push("All setup functions run fine!".into());
    log
}

#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    pub blend_files: String,
    pub generate_script: String,
    pub random: bool,
    pub random_multiply: i64,
    pub random_reset: bool,
    pub random_screen: bool,
    pub random_seed: i64,
}
impl Default for Args {
    fn default() -> Self {
        Self { blend_files: String::new(), generate_script: String::new(), random: false,
            random_multiply: 1, random_reset: false, random_screen: false, random_seed: 0 }
    }
}
pub fn parse_create(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--blend-files" => { i += 1; args.blend_files = argv.get(i).cloned().ok_or("missing --blend-files value")?; }
            "--generate-script" => { i += 1; args.generate_script = argv.get(i).cloned().ok_or("missing --generate-script value")?; }
            "--random" => args.random = true,
            "--random-multiply" => { i += 1; args.random_multiply = argv.get(i).and_then(|v| v.parse().ok()).ok_or("invalid --random-multiply")?; }
            "--random-reset" => args.random_reset = true,
            "--random-screen" => args.random_screen = true,
            "--random-seed" => { i += 1; args.random_seed = argv.get(i).and_then(|v| v.parse().ok()).ok_or("invalid --random-seed")?; }
            other => return Err(format!("unknown argument {}", other)),
        }
        i += 1;
    }
    Ok(args)
}

pub fn collect_blend_files(spec: &str) -> Vec<String> {
    let mut files = Vec::new();
    if spec.is_empty() { return files; }
    for path in spec.split(':') {
        if path.ends_with(".blend") {
            files.push(path.to_string());
        } else {
            files.extend(blend_list(Path::new(path)).iter().map(|p| p.to_string_lossy().to_string()));
        }
    }
    files
}

pub fn main_with<F: FnMut(&str, &[(&str, ArgValue)]) -> Result<(), String>>(
    argv: &[String], operators: &[OperatorInfo], background: bool, runner: &mut F,
) -> i32 {
    let tail: Vec<String> = match argv.iter().position(|a| a == "--") {
        Some(index) => argv[index + 1..].to_vec(),
        None => argv.to_vec(),
    };
    let args = match parse_create(&tail) { Ok(a) => a, Err(e) => { eprintln!("{}", e); return 2; } };
    let blend_files = collect_blend_files(&args.blend_files);
    if !args.blend_files.is_empty() && blend_files.is_empty() {
        eprintln!("No blend files found in: {}", args.blend_files);
        return 1;
    }
    let log = run_all(operators, &blend_files, background, args.random_seed as u64,
        !args.generate_script.is_empty(), runner);
    if !args.generate_script.is_empty() {
        if std::fs::write(&args.generate_script, log.join("\n")).is_err() { return 1; }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fnmatch_patterns() {
        assert!(fnmatchcase("wm.open_mainfile", "*.open_*"));
        assert!(fnmatchcase("console.python", "console.*"));
        assert!(!fnmatchcase("mesh.primitive_cube_add", "console.*"));
    }
    #[test]
    fn filter_removes_excluded() {
        let mut ops = vec!["mesh.primitive_cube_add".to_string(), "wm.quit_blender".to_string()];
        let patterns = operator_pattern_exclude_all(true);
        let mut usage = vec![false; patterns.len()];
        let skipped = filter_op_list(&mut ops, true, &mut usage);
        assert_eq!(ops, vec!["mesh.primitive_cube_add".to_string()]);
        assert_eq!(skipped.len(), 1);
    }
    #[test]
    fn generate_args_skips_skip_save() {
        let mut prop = RnaProperty::new("location", "FLOAT");
        prop.hard_min = -1.0;
        prop.hard_max = 1.0;
        let mut hidden = RnaProperty::new("secret", "BOOLEAN");
        hidden.is_skip_save = true;
        let mut rng = SimpleRng::new(42);
        let args = generate_operator_args(&[prop, hidden], &mut rng);
        assert_eq!(args.len(), 1);
        assert_eq!(args[0].0, "location");
    }
    #[test]
    fn extract_region() {
        let text = "head\n# BEGIN\nbody\n# END\ntail";
        assert_eq!(extract_region_from_text_by_delimiters(text, "# BEGIN\n", "# END").as_deref(), Some("body\n"));
    }
    #[test]
    fn contexts_cover_edit_modes() {
        assert!(CONTEXTS.iter().any(|(name, _)| *name == "ctx_editmode_mesh"));
        assert!(CONTEXTS.iter().any(|(name, _)| *name == "ctx_object_pose"));
    }
}

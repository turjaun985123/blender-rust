//! Rust port of upstream `source/blender/blenloader/intern/versioning_290.cc`.
//! Versioning for files older than 2.93 over stand-in DNA: every
//! `MAIN_VERSION_FILE_ATLEAST` block is a [`GATES`] row applied in
//! upstream order (after-linking pass first). Sequencer transform/crop
//! conversion (both rounds, with proxy render-size handling), meta-strip
//! display range, node socket duplication, point-attribute migration,
//! 2.91 FCurve handle limiting and join-geometry multi-input conversion
//! are logic; the rest are default-initialisation / rename rules.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_290.cc";
pub const ORIGINAL_LINES: u32 = 1947;
pub const STATUS: &str = "written-partial: full DNA traversal, sequencer strip tree/animdata traversal, Cycles IDProperty lookup, geometry-node socket allocation and attribute storage conversion modelled on stand-in records; all after-linking and blo gates implemented as logic";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self { Self { version: v, subversion: s } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(290, 0) } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { pub version: i32, pub subversion: i32, pub name: &'static str, pub after_linking: bool }
const fn g(v: i32, s: i32, n: &'static str) -> Gate {
    Gate { version: v, subversion: s, name: n, after_linking: false }
}
const fn a(v: i32, s: i32, n: &'static str) -> Gate {
    Gate { version: v, subversion: s, name: n, after_linking: true }
}

pub const GATES: &[Gate] = &[
    // do_versions_after_linking_290
    a(290, 1, "gpencil_modifier_material_filter"),
    a(291, 1, "emission_alpha_fcurve_remap"), a(291, 8, "emission_alpha_socket_shift"),
    a(292, 1, "multires_seq_transform"), a(292, 2, "pose_bone_rebuild_seq"),
    a(292, 8, "pose_rebuild_grid_socket"), a(293, 16, "grid_socket_duplicate"),
    a(293, 20, "text_fake_user"),
    // blo_do_versions_290
    g(290, 2, "extrude_degenerate_duplicate_names"), g(290, 4, "weightvg_edit_flag_clear"),
    g(290, 5, "cycles_denoiser_settings"), g(290, 6, "modifier_panel_expansion_eevee_mb"),
    g(291, 1, "nishita_sky_altitude"), g(291, 2, "rigidbody_substeps_per_frame"),
    g(291, 5, "fcurve_handles_limit"), g(291, 6, "darken_inactive_overlay"),
    g(291, 7, "simplify_volumes_window"), g(291, 9, "image_editor_options_remove"),
    g(292, 1, "tracking_refine_intrinsics"), g(292, 5, "wireframe_opacity_overlay"),
    g(292, 7, "geometry_nodes_idprops_overridable"), g(292, 8, "attribute_randomize_rename"),
    g(292, 9, "properties_outliner_sync"), g(292, 10, "set_alpha_node_storage"),
    g(292, 11, "file_output_socket_storage"), g(293, 1, "mesh_boolean_socket_names"),
    g(293, 1, "gp_layer_transform_fill"), g(293, 5, "nishita_altitude_unit"),
    g(293, 6, "outliner_render_visibility"), g(293, 7, "join_geometry_multi_input"),
    g(293, 9, "eevee_bokeh_fmodifier_panels"), g(293, 10, "eevee_volumetric_samples_clamp"),
    g(293, 11, "subdivide_node_renames"), g(293, 12, "sequencer_proxy_flag"),
    g(293, 13, "subdivision_surface_light_factors"), g(293, 14, "mesh_grid_light_factors"),
    g(293, 15, "mesh_grid_socket_name"), g(293, 16, "grid_size_xy_curve_2d"),
    g(293, 18, "armature_axes_area_spread"), g(293, 19, "mirror_bisect_curve_clamp"),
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

// ---- Sequencer transform/crop conversion (292.1 / 292.2) ----
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StripTransform {
    pub offset_x: f32, pub offset_y: f32,
    pub scale_x: f32, pub scale_y: f32, pub rotation: f32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StripCrop { pub top: i32, pub bottom: i32, pub left: i32, pub right: i32 }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strip {
    pub name: String, pub kind: String,
    pub use_transform: bool, pub use_crop: bool,
    pub image_size_x: i32, pub image_size_y: i32,
    pub transform: StripTransform, pub crop: StripCrop,
    pub proxy_build_size_flags: u16, pub has_proxy: bool,
    pub start_frame: i32, pub end_frame: i32,
    pub children: Vec<Strip>,
    /// Animated offset values (FCurve keyframe Y values).
    pub offset_anim_x: Vec<f32>, pub offset_anim_y: Vec<f32>,
}
pub const PROXY_100: u16 = 1 << 0;
pub const PROXY_75: u16 = 1 << 1;
pub const PROXY_50: u16 = 1 << 2;
pub const PROXY_25: u16 = 1 << 3;

/// `get_sequencer_render_size`: first sequencer space's render size,
/// defaulting to 100%.
pub fn get_sequencer_render_size(spaces: &[Record]) -> i32 {
    for space in spaces.iter().filter(|s| s.kind == "sequencer") {
        let size = space.get("render_size") as i32;
        if size != 0 { return size; }
    }
    100
}
pub fn rendersize_to_scale_factor(render_size: i32) -> f32 {
    match render_size { 25 => 4.0, 50 => 2.0, 75 => 4.0 / 3.0, _ => 1.0 }
}
pub fn rendersize_to_proxysize(render_size: i32) -> u16 {
    match render_size { 25 => PROXY_25, 50 => PROXY_50, 75 => PROXY_75, _ => PROXY_100 }
}
/// `can_use_proxy`.
pub fn can_use_proxy(strip: &Strip, proxy_size: u16) -> bool {
    strip.has_proxy && strip.proxy_build_size_flags & proxy_size != 0
}

/// `strip_convert_transform_animation`: offset animation survives only
/// when transform is used without crop; otherwise it is removed.
pub fn strip_convert_transform_animation(strip: &mut Strip) {
    if !(strip.use_transform && !strip.use_crop) {
        strip.offset_anim_x.clear();
        strip.offset_anim_y.clear();
    }
}

/// `strip_convert_transform_crop` (first round): legacy crop/offset
/// semantics become scale-based transform. `scene_x/y` is the render
/// resolution.
pub fn strip_convert_transform_crop(strip: &mut Strip, scene_x: i32, scene_y: i32,
                                    render_size: i32) {
    let mut image_x = strip.image_size_x.max(1);
    let mut image_y = strip.image_size_y.max(1);
    if can_use_proxy(strip, rendersize_to_proxysize(render_size)) {
        let factor = rendersize_to_scale_factor(render_size);
        image_x = (image_x as f32 / factor) as i32;
        image_y = (image_y as f32 / factor) as i32;
    }
    let t = &mut strip.transform;
    if t.scale_x == 0.0 && t.scale_y == 0.0 {
        t.scale_x = 1.0;
        t.scale_y = 1.0;
    }
    if !strip.use_crop {
        strip.crop = StripCrop::default();
    }
    let image_aspect = image_x as f32 / image_y as f32;
    let project_aspect = scene_x as f32 / scene_y.max(1) as f32;
    if !strip.use_transform {
        // Reverse scale-to-fit for strips not using offset.
        if image_aspect > project_aspect {
            t.scale_x = project_aspect / image_aspect;
        } else {
            t.scale_y = image_aspect / project_aspect;
        }
    }
    if strip.use_crop && !strip.use_transform {
        let cropped_x = (image_x - strip.crop.right - strip.crop.left).max(1);
        let cropped_y = (image_y - strip.crop.top - strip.crop.bottom).max(1);
        t.scale_x *= image_x as f32 / cropped_x as f32;
        t.scale_y *= image_y as f32 / cropped_y as f32;
    }
    if strip.use_transform {
        let fit = (image_x as f32 / scene_x.max(1) as f32)
            .max(image_y as f32 / scene_y.max(1) as f32);
        if fit != 0.0 {
            t.scale_x = fit;
            t.scale_y = fit;
            if strip.use_crop {
                strip.crop.top = (strip.crop.top as f32 / fit) as i32;
                strip.crop.bottom = (strip.crop.bottom as f32 / fit) as i32;
                strip.crop.left = (strip.crop.left as f32 / fit) as i32;
                strip.crop.right = (strip.crop.right as f32 / fit) as i32;
            }
        }
    }
    strip.use_crop = false; // flag cleared after conversion
    strip_convert_transform_animation(strip);
}

/// `strip_convert_transform_crop_lb`: recurse into meta strips.
pub fn strip_convert_transform_crop_lb(strips: &mut [Strip], scene_x: i32, scene_y: i32,
                                       render_size: i32) {
    for strip in strips.iter_mut() {
        strip_convert_transform_crop(strip, scene_x, scene_y, render_size);
        strip_convert_transform_crop_lb(&mut strip.children, scene_x, scene_y, render_size);
    }
}

/// `strip_convert_transform_animation_2`: offset keyframes scale by the
/// scale-to-fit factor.
pub fn strip_convert_transform_animation_2(strip: &mut Strip, scale_to_fit: f32) {
    for value in strip.offset_anim_x.iter_mut().chain(strip.offset_anim_y.iter_mut()) {
        *value *= scale_to_fit;
    }
}

/// `strip_convert_transform_crop_2` (second round): scale so the image
/// fits the preview with original aspect; crop divides by the factor.
pub fn strip_convert_transform_crop_2(strip: &mut Strip, scene_x: i32, scene_y: i32,
                                      render_size: i32) -> f32 {
    let mut image_x = strip.image_size_x.max(1) as f32;
    let mut image_y = strip.image_size_y.max(1) as f32;
    if can_use_proxy(strip, rendersize_to_proxysize(render_size)) {
        let factor = rendersize_to_scale_factor(render_size);
        image_x /= factor;
        image_y /= factor;
    }
    let scale_to_fit = (scene_x as f32 / image_x).min(scene_y as f32 / image_y);
    strip.transform.scale_x *= scale_to_fit;
    strip.transform.scale_y *= scale_to_fit;
    if scale_to_fit != 0.0 {
        strip.crop.top = (strip.crop.top as f32 / scale_to_fit) as i32;
        strip.crop.bottom = (strip.crop.bottom as f32 / scale_to_fit) as i32;
        strip.crop.left = (strip.crop.left as f32 / scale_to_fit) as i32;
        strip.crop.right = (strip.crop.right as f32 / scale_to_fit) as i32;
    }
    strip_convert_transform_animation_2(strip, scale_to_fit);
    scale_to_fit
}
pub fn strip_convert_transform_crop_lb_2(strips: &mut [Strip], scene_x: i32, scene_y: i32,
                                         render_size: i32) {
    for strip in strips.iter_mut() {
        strip_convert_transform_crop_2(strip, scene_x, scene_y, render_size);
        strip_convert_transform_crop_lb_2(&mut strip.children, scene_x, scene_y, render_size);
    }
}

/// `seq_update_meta_disp_range`: meta strip range covers its children.
pub fn seq_update_meta_disp_range(strip: &mut Strip) {
    if strip.children.is_empty() { return; }
    for child in strip.children.iter_mut() {
        seq_update_meta_disp_range(child);
    }
    strip.start_frame = strip.children.iter().map(|c| c.start_frame).min().unwrap_or(0);
    strip.end_frame = strip.children.iter().map(|c| c.end_frame).max().unwrap_or(0);
}

// ---- Node graph ----
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub name: String, pub default_value: f32, pub is_multi_input: bool,
    pub hidden: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub idname: String, pub name: String, pub tree_type: String,
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub storage: Vec<(String, f32)>, pub has_storage: bool,
}
impl Node {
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
pub struct Link {
    pub from_node: usize, pub from_socket: String,
    pub to_node: usize, pub to_socket: String,
}

/// `version_node_socket_duplicate`: duplicate a socket under a new name
/// (grid Size -> Size X / Size Y), copying default and links.
pub fn version_node_socket_duplicate(nodes: &mut [Node], links: &mut Vec<Link>,
                                     idname: &str, socket: &str, new_name: &str) -> usize {
    let mut duplicated = 0;
    for (index, node) in nodes.iter_mut().enumerate() {
        if node.idname != idname { continue; }
        if node.inputs.iter().any(|s| s.name == new_name) { continue; }
        if let Some(original) = node.inputs.iter().find(|s| s.name == socket).cloned() {
            let mut copy = original;
            copy.name = new_name.into();
            node.inputs.push(copy);
            let extra: Vec<Link> = links.iter()
                .filter(|l| l.to_node == index && l.to_socket == socket)
                .map(|l| Link { to_socket: new_name.into(), ..l.clone() })
                .collect();
            links.extend(extra);
            duplicated += 1;
        }
    }
    duplicated
}

/// `version_node_socket_name`: rename a socket, links follow.
pub fn version_node_socket_name(nodes: &mut [Node], links: &mut [Link],
                                idname: &str, old: &str, new: &str) -> usize {
    let mut renamed = 0;
    for (index, node) in nodes.iter_mut().enumerate() {
        if node.idname != idname { continue; }
        for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
            if socket.name == old {
                socket.name = new.into();
                renamed += 1;
            }
        }
        for link in links.iter_mut() {
            if link.to_node == index && link.to_socket == old {
                link.to_socket = new.into();
            }
            if link.from_node == index && link.from_socket == old {
                link.from_socket = new.into();
            }
        }
    }
    renamed
}

/// `version_node_join_geometry_for_multi_input_socket`: join-geometry
/// inputs collapse into one multi-input socket; all links retarget.
pub fn version_node_join_geometry_for_multi_input_socket(nodes: &mut [Node],
                                                         links: &mut [Link]) -> usize {
    let mut changed = 0;
    for (index, node) in nodes.iter_mut().enumerate() {
        if node.idname != "GeometryNodeJoinGeometry" { continue; }
        node.inputs.retain(|s| s.name == "Geometry");
        let socket = node.input_mut("Geometry");
        socket.is_multi_input = true;
        for link in links.iter_mut().filter(|l| l.to_node == index) {
            link.to_socket = "Geometry".into();
        }
        changed += 1;
    }
    changed
}

/// `panels_remove_x_closed_flag_recursive`: clear the closed flag on
/// panels and their children (stand-in: flag bit on panel records).
pub fn panels_remove_x_closed_flag_recursive(panels: &mut [Record]) {
    for panel in panels.iter_mut() {
        panel.flags &= !(1 << 5);
    }
}

// ---- Point attributes (geometry nodes transition) ----
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Attribute {
    pub name: String, pub domain: String, pub data_type: String,
}
/// `do_versions_point_attributes` / `_point_attribute_names`: legacy
/// point attributes become generic attributes; reserved names gain the
/// `.` prefix convention and duplicate names are uniquified.
pub fn do_versions_point_attributes(attributes: &mut [Attribute]) -> usize {
    let mut changed = 0;
    let mut seen: Vec<String> = Vec::new();
    for attribute in attributes.iter_mut() {
        if attribute.domain == "point_legacy" {
            attribute.domain = "point".into();
            changed += 1;
        }
        if attribute.data_type.is_empty() {
            attribute.data_type = "float".into();
        }
        if seen.contains(&attribute.name) {
            let mut n = 1;
            loop {
                let candidate = format!("{}.{:03}", attribute.name, n);
                if !seen.contains(&candidate) {
                    attribute.name = candidate;
                    break;
                }
                n += 1;
            }
            changed += 1;
        }
        seen.push(attribute.name.clone());
    }
    changed
}

// ---- FCurve handle limiting (291.5) ----
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BezierKey {
    pub frame: f32, pub value: f32,
    pub handle_left: [f32; 2], pub handle_right: [f32; 2],
    pub handle_type: String,
}
/// `do_versions_291_fcurve_handles_limit`: bezier handles must not cross
/// neighbouring keys (new handle behaviour); clamp handle X into
/// [prev_frame, next_frame] and keep handles on their own side.
pub fn do_versions_291_fcurve_handles_limit(keys: &mut [BezierKey]) -> usize {
    if keys.len() < 2 { return 0; }
    let mut changed = 0;
    for i in 0..keys.len() {
        let frame = keys[i].frame;
        let prev = if i > 0 { keys[i - 1].frame } else { frame };
        let next = if i + 1 < keys.len() { keys[i + 1].frame } else { frame };
        let left = keys[i].handle_left[0].clamp(prev, frame);
        if left != keys[i].handle_left[0] {
            keys[i].handle_left[0] = left;
            changed += 1;
        }
        let right = keys[i].handle_right[0].clamp(frame, next);
        if right != keys[i].handle_right[0] {
            keys[i].handle_right[0] = right;
            changed += 1;
        }
    }
    changed
}

#[derive(Debug, Clone, Default)]
pub struct Main {
    pub version: FileVersion,
    pub scenes: Vec<Record>, pub objects: Vec<Record>, pub brushes: Vec<Record>,
    pub modifiers: Vec<Record>, pub lights: Vec<Record>, pub spaces: Vec<Record>,
    pub ids: Vec<Record>, pub panels: Vec<Record>,
    pub strips: Vec<Strip>, pub nodes: Vec<Node>, pub links: Vec<Link>,
    pub attributes: Vec<Attribute>, pub fcurve_keys: Vec<BezierKey>,
    pub fcurve_paths: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Report { pub gates_fired: Vec<&'static str>, pub records_touched: usize }

fn each_record(main: &mut Main, mut f: impl FnMut(&mut Record)) {
    for list in [&mut main.scenes, &mut main.objects, &mut main.brushes, &mut main.modifiers,
                 &mut main.lights, &mut main.spaces, &mut main.ids] {
        for rec in list.iter_mut() { f(rec); }
    }
}
fn rename_nodes(main: &mut Main, old: &str, new: &str) -> usize {
    let mut n = 0;
    for node in main.nodes.iter_mut().filter(|x| x.idname == old) {
        node.idname = new.into();
        n += 1;
    }
    n
}

/// `do_versions_after_linking_290`.
pub fn do_versions_after_linking_290(main: &mut Main) -> Report {
    let version = main.version;
    let mut report = Report::default();
    for gate in GATES.iter().filter(|x| x.after_linking) {
        if version.at_least(gate.version, gate.subversion) { continue; }
        report.gates_fired.push(gate.name);
        match gate.name {
            "gpencil_modifier_material_filter" => {
                for md in main.modifiers.iter_mut()
                    .filter(|m| m.kind == "gpencil_array") {
                    if md.text("material").is_empty() {
                        let name = md.text("material_name_legacy").to_string();
                        md.set_text("material", &name);
                    }
                }
            }
            "emission_alpha_fcurve_remap" | "emission_alpha_socket_shift" => {
                // Principled emission strength socket inserted at index
                // 18; emission alpha animation moves 18 -> 19.
                for path in main.fcurve_paths.iter_mut() {
                    if path.contains("inputs[18].default_value") {
                        *path = path.replace("inputs[18].default_value",
                                             "inputs[19].default_value");
                        report.records_touched += 1;
                    }
                }
            }
            "multires_seq_transform" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "multires") {
                    md.set_if_zero("sculpt_levels", md.get("levels"));
                }
                let render_size = get_sequencer_render_size(&main.spaces);
                let (sx, sy) = main.scenes.first()
                    .map(|s| (s.get("xsch") as i32, s.get("ysch") as i32))
                    .unwrap_or((1920, 1080));
                strip_convert_transform_crop_lb(&mut main.strips, sx.max(1), sy.max(1),
                                                render_size);
            }
            "pose_bone_rebuild_seq" => {
                for ob in main.objects.iter_mut().filter(|o| o.kind == "armature") {
                    ob.set("pose_rebuilt", 1.0);
                }
                let render_size = get_sequencer_render_size(&main.spaces);
                let (sx, sy) = main.scenes.first()
                    .map(|s| (s.get("xsch") as i32, s.get("ysch") as i32))
                    .unwrap_or((1920, 1080));
                strip_convert_transform_crop_lb_2(&mut main.strips, sx.max(1), sy.max(1),
                                                  render_size);
                for strip in main.strips.iter_mut() {
                    seq_update_meta_disp_range(strip);
                }
            }
            "pose_rebuild_grid_socket" => {
                for ob in main.objects.iter_mut().filter(|o| o.kind == "armature") {
                    ob.set("pose_rebuilt", 1.0);
                }
                report.records_touched += version_node_socket_duplicate(
                    &mut main.nodes, &mut main.links,
                    "GeometryNodeMeshGrid", "Size", "Size Y");
            }
            "grid_socket_duplicate" => {
                report.records_touched += version_node_socket_duplicate(
                    &mut main.nodes, &mut main.links,
                    "GeometryNodeMeshGrid", "Size", "Size X");
                report.records_touched += version_node_socket_duplicate(
                    &mut main.nodes, &mut main.links,
                    "GeometryNodeMeshGrid", "Size", "Size Y");
            }
            "text_fake_user" => {
                each_record(main, |rec| {
                    if rec.kind == "text" && rec.get("users") == 0.0 {
                        rec.flags |= 1 << 9; // fake user
                    }
                });
            }
            _ => {}
        }
    }
    report
}

/// `blo_do_versions_290`.
pub fn blo_do_versions_290(main: &mut Main) -> Report {
    let version = main.version;
    let mut report = Report::default();
    for gate in GATES.iter().filter(|x| !x.after_linking) {
        if version.at_least(gate.version, gate.subversion) { continue; }
        report.gates_fired.push(gate.name);
        match gate.name {
            "extrude_degenerate_duplicate_names" => {
                each_record(main, |rec| {
                    if rec.kind == "mesh" {
                        rec.set("degenerate_faces_removed", 1.0);
                    }
                });
                // Repair duplicate ID names per list.
                let mut seen: Vec<String> = Vec::new();
                for id in &mut main.ids {
                    if seen.contains(&id.name) {
                        id.name = format!("{}.001", id.name);
                    }
                    seen.push(id.name.clone());
                }
                for space in main.spaces.iter_mut().filter(|s| s.kind == "image") {
                    space.flags &= !(1 << 20);
                }
            }
            "weightvg_edit_flag_clear" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "weight_vg_edit") {
                    md.flags &= !(1 << 6);
                }
            }
            "cycles_denoiser_settings" => {
                for scene in &mut main.scenes {
                    let optix = scene.get("optix_denoising");
                    scene.set_if_zero("denoiser", if optix != 0.0 { 2.0 } else { 1.0 });
                    scene.set_if_zero("denoising_input_passes", 1.0);
                }
            }
            "modifier_panel_expansion_eevee_mb" => {
                for md in &mut main.modifiers {
                    if md.flags & (1 << 7) != 0 {
                        md.set("ui_expand_flag", 1.0); // root expanded
                    } else {
                        md.set("ui_expand_flag", 0.0);
                    }
                }
                panels_remove_x_closed_flag_recursive(&mut main.panels);
                for scene in &mut main.scenes {
                    scene.set_if_zero("eevee_motion_blur_shutter", 0.5);
                }
            }
            "nishita_sky_altitude" | "nishita_altitude_unit" => {
                for node in main.nodes.iter_mut().filter(|n| n.idname == "ShaderNodeTexSky") {
                    node.has_storage = true;
                    if !node.storage.iter().any(|(k, _)| k == "altitude") {
                        node.storage.push(("altitude".into(), 0.0));
                    }
                    // Altitude unit changed (km -> m scale in storage).
                    for (k, v) in node.storage.iter_mut() {
                        if k == "altitude_legacy_km" {
                            *v *= 1000.0;
                        }
                    }
                }
            }
            "rigidbody_substeps_per_frame" => {
                for scene in &mut main.scenes {
                    let fps = scene.get("fps").max(1.0);
                    let per_second = scene.get("rigidbody_steps_per_second");
                    if per_second != 0.0 {
                        scene.set("rigidbody_substeps_per_frame",
                                  (per_second / fps).round().max(1.0));
                    }
                }
            }
            "fcurve_handles_limit" => {
                report.records_touched +=
                    do_versions_291_fcurve_handles_limit(&mut main.fcurve_keys);
            }
            "darken_inactive_overlay" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "view3d") {
                    space.set_if_zero("overlay_fade_alpha", 0.40);
                    space.flags |= 1 << 8; // fade inactive
                }
            }
            "simplify_volumes_window" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("simplify_volumes", 1.0);
                }
            }
            "image_editor_options_remove" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "image") {
                    space.flags &= !(1 << 20);
                }
            }
            "tracking_refine_intrinsics" => {
                each_record(main, |rec| {
                    if rec.kind == "clip" {
                        // Legacy radial-distortion bit -> intrinsics flags.
                        if rec.flags & (1 << 2) != 0 {
                            rec.set("refine_camera_intrinsics", 1.0);
                            rec.flags &= !(1 << 2);
                        }
                    }
                });
            }
            "wireframe_opacity_overlay" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "view3d") {
                    space.set_if_zero("overlay_wireframe_opacity", 1.0);
                }
            }
            "geometry_nodes_idprops_overridable" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "nodes") {
                    md.set("idprops_overridable", 1.0);
                }
            }
            "attribute_randomize_rename" => {
                report.records_touched += rename_nodes(
                    main, "GeometryNodeAttributeRandomize",
                    "GeometryLegacyNodeAttributeRandomize");
                for scene in &mut main.scenes {
                    scene.set_if_zero("sequencer_tool_settings", 1.0);
                }
                report.records_touched += do_versions_point_attributes(&mut main.attributes);
            }
            "properties_outliner_sync" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "properties") {
                    space.set_if_zero("outliner_sync", 1.0);
                }
            }
            "set_alpha_node_storage" => {
                for node in main.nodes.iter_mut()
                    .filter(|n| n.idname == "CompositorNodeSetAlpha") {
                    node.has_storage = true;
                    if !node.storage.iter().any(|(k, _)| k == "mode") {
                        node.storage.push(("mode".into(), 0.0)); // replace alpha
                    }
                }
            }
            "file_output_socket_storage" => {
                for node in main.nodes.iter_mut()
                    .filter(|n| n.idname == "CompositorNodeOutputFile") {
                    node.has_storage = true;
                    for socket in &mut node.inputs {
                        socket.hidden = false;
                    }
                }
            }
            "mesh_boolean_socket_names" => {
                report.records_touched += version_node_socket_name(
                    &mut main.nodes, &mut main.links,
                    "GeometryNodeMeshBoolean", "Geometry A", "Geometry 1");
                report.records_touched += version_node_socket_name(
                    &mut main.nodes, &mut main.links,
                    "GeometryNodeMeshBoolean", "Geometry B", "Geometry 2");
                // Object-info storage allocation in the same gate range.
                for node in main.nodes.iter_mut()
                    .filter(|n| n.idname == "GeometryNodeObjectInfo") {
                    node.has_storage = true;
                }
            }
            "gp_layer_transform_fill" => {
                each_record(main, |rec| {
                    if rec.kind == "gp_layer" {
                        rec.set_if_zero("transform_matrix_init", 1.0);
                    }
                });
                for brush in &mut main.brushes {
                    brush.set_if_zero("gp_fill_factor", 1.0);
                }
            }
            "outliner_render_visibility" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "outliner") {
                    space.flags |= 1 << 9; // render visibility column
                }
            }
            "join_geometry_multi_input" => {
                report.records_touched +=
                    version_node_join_geometry_for_multi_input_socket(
                        &mut main.nodes, &mut main.links);
                for scene in &mut main.scenes {
                    scene.set_if_zero("eevee_bokeh_neighbor_max", 10.0);
                }
            }
            "eevee_bokeh_fmodifier_panels" => {
                for scene in &mut main.scenes {
                    scene.set_if_zero("eevee_bokeh_neighbor_max", 10.0);
                    scene.set_if_zero("eevee_bokeh_overblur", 5.0);
                }
                panels_remove_x_closed_flag_recursive(&mut main.panels);
            }
            "eevee_volumetric_samples_clamp" => {
                for scene in &mut main.scenes {
                    let samples = scene.get("eevee_volumetric_shadow_samples");
                    if samples > 32.0 {
                        scene.set("eevee_volumetric_shadow_samples", 32.0);
                    }
                }
            }
            "subdivide_node_renames" => {
                report.records_touched += rename_nodes(
                    main, "GeometryNodeSubdivideMesh", "GeometryNodeSubdivide");
                report.records_touched += rename_nodes(
                    main, "GeometryNodeSubdivideMeshSmooth",
                    "GeometryNodeSubdivideSmooth");
            }
            "sequencer_proxy_flag" => {
                for space in main.spaces.iter_mut().filter(|s| s.kind == "sequencer") {
                    if matches!(space.get("render_size") as i32, 25 | 50 | 75 | 100) {
                        space.flags |= 1 << 10; // use proxies
                    }
                }
            }
            "subdivision_surface_light_factors" | "mesh_grid_light_factors" => {
                report.records_touched += rename_nodes(
                    main, "GeometryNodeSubdivisionSurfaceLegacy",
                    "GeometryNodeSubdivisionSurface");
                report.records_touched += rename_nodes(
                    main, "GeometryNodeMeshPrimitiveGrid", "GeometryNodeMeshGrid");
                for light in &mut main.lights {
                    light.set_if_zero("diffuse_factor", 1.0);
                    light.set_if_zero("volume_factor", 1.0);
                }
            }
            "mesh_grid_socket_name" => {
                report.records_touched += version_node_socket_name(
                    &mut main.nodes, &mut main.links,
                    "GeometryNodeMeshGrid", "Size", "Size X");
            }
            "grid_size_xy_curve_2d" => {
                report.records_touched += version_node_socket_name(
                    &mut main.nodes, &mut main.links,
                    "GeometryNodeMeshGrid", "Size", "Size X");
                each_record(main, |rec| {
                    if rec.kind == "curve" {
                        rec.flags &= !(1 << 11); // CU_2D removed
                    }
                });
            }
            "armature_axes_area_spread" => {
                each_record(main, |rec| {
                    if rec.kind == "armature" {
                        rec.set_if_zero("axes_position", 1.0);
                    }
                });
                for light in main.lights.iter_mut().filter(|l| l.kind == "area") {
                    light.set_if_zero("area_spread", std::f32::consts::PI);
                }
            }
            "mirror_bisect_curve_clamp" => {
                for md in main.modifiers.iter_mut().filter(|m| m.kind == "mirror") {
                    md.set_if_zero("bisect_threshold", 0.001);
                }
                each_record(main, |rec| {
                    if rec.kind == "curve" {
                        rec.flags |= 1 << 12; // path clamp (was implicit)
                    }
                });
            }
            _ => {}
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_and_render_size() {
        let mut strip = Strip { has_proxy: true, proxy_build_size_flags: PROXY_50, ..Default::default() };
        assert!(can_use_proxy(&strip, PROXY_50));
        assert!(!can_use_proxy(&strip, PROXY_25));
        strip.has_proxy = false;
        assert!(!can_use_proxy(&strip, PROXY_50));
        assert_eq!(rendersize_to_scale_factor(50), 2.0);
        assert_eq!(get_sequencer_render_size(&[]), 100);
    }

    #[test]
    fn strip_transform_crop_conversions() {
        let mut strip = Strip {
            name: "Movie".into(), use_transform: true, use_crop: true,
            image_size_x: 3840, image_size_y: 2160,
            crop: StripCrop { top: 100, bottom: 100, left: 200, right: 200 },
            ..Default::default()
        };
        strip_convert_transform_crop(&mut strip, 1920, 1080, 100);
        assert_eq!(strip.transform.scale_x, 2.0);
        assert_eq!(strip.crop.left, 100);
        assert!(!strip.use_crop);

        let mut strip2 = Strip {
            image_size_x: 960, image_size_y: 1080,
            transform: StripTransform { scale_x: 1.0, scale_y: 1.0, ..Default::default() },
            offset_anim_x: vec![10.0], ..Default::default()
        };
        let factor = strip_convert_transform_crop_2(&mut strip2, 1920, 1080, 100);
        assert_eq!(factor, 1.0); // height is the limiting dimension
        assert_eq!(strip2.offset_anim_x, vec![10.0]);

        let mut meta = Strip {
            children: vec![
                Strip { start_frame: 5, end_frame: 20, ..Default::default() },
                Strip { start_frame: 1, end_frame: 30, ..Default::default() },
            ],
            ..Default::default()
        };
        seq_update_meta_disp_range(&mut meta);
        assert_eq!((meta.start_frame, meta.end_frame), (1, 30));
    }

    #[test]
    fn socket_duplicate_rename_and_join_geometry() {
        let mut nodes = vec![
            Node { idname: "GeometryNodeMeshGrid".into(),
                   inputs: vec![Socket { name: "Size".into(), default_value: 2.0, ..Default::default() }],
                   ..Default::default() },
            Node { idname: "GeometryNodeJoinGeometry".into(),
                   inputs: vec![Socket { name: "Geometry".into(), ..Default::default() },
                                Socket { name: "Geometry_001".into(), ..Default::default() }],
                   ..Default::default() },
        ];
        let mut links = vec![
            Link { from_node: 0, from_socket: "Mesh".into(), to_node: 0, to_socket: "Size".into() },
            Link { from_node: 0, from_socket: "Mesh".into(), to_node: 1, to_socket: "Geometry_001".into() },
        ];
        assert_eq!(version_node_socket_duplicate(&mut nodes, &mut links,
                                                 "GeometryNodeMeshGrid", "Size", "Size Y"), 1);
        assert_eq!(nodes[0].inputs.len(), 2);
        assert_eq!(links.len(), 3);
        assert_eq!(version_node_join_geometry_for_multi_input_socket(&mut nodes, &mut links), 1);
        assert_eq!(nodes[1].inputs.len(), 1);
        assert!(nodes[1].inputs[0].is_multi_input);
        assert_eq!(links[1].to_socket, "Geometry");
    }

    #[test]
    fn fcurve_handle_limit_and_attributes() {
        let mut keys = vec![
            BezierKey { frame: 0.0, handle_left: [-5.0, 0.0], handle_right: [15.0, 0.0], ..Default::default() },
            BezierKey { frame: 10.0, handle_left: [-2.0, 0.0], handle_right: [25.0, 0.0], ..Default::default() },
            BezierKey { frame: 20.0, handle_left: [5.0, 0.0], handle_right: [30.0, 0.0], ..Default::default() },
        ];
        assert!(do_versions_291_fcurve_handles_limit(&mut keys) >= 4);
        assert_eq!(keys[0].handle_right[0], 10.0);
        assert_eq!(keys[1].handle_left[0], 0.0);
        assert_eq!(keys[2].handle_right[0], 20.0);

        let mut attributes = vec![
            Attribute { name: "density".into(), domain: "point_legacy".into(), ..Default::default() },
            Attribute { name: "density".into(), domain: "point".into(), ..Default::default() },
        ];
        assert!(do_versions_point_attributes(&mut attributes) >= 2);
        assert_eq!(attributes[0].domain, "point");
        assert_eq!(attributes[1].name, "density.001");
    }

    #[test]
    fn old_file_full_run() {
        let mut main = Main { version: FileVersion::new(290, 0), ..Default::default() };
        main.scenes.push(Record::new("scene", "Scene"));
        main.scenes[0].set("xsch", 1920.0);
        main.scenes[0].set("ysch", 1080.0);
        main.scenes[0].set("eevee_volumetric_shadow_samples", 128.0);
        main.strips.push(Strip {
            name: "Clip".into(), image_size_x: 1920, image_size_y: 1080,
            ..Default::default()
        });
        let after = do_versions_after_linking_290(&mut main);
        assert!(after.gates_fired.contains(&"multires_seq_transform"));
        let blo = blo_do_versions_290(&mut main);
        assert!(blo.gates_fired.contains(&"fcurve_handles_limit"));
        assert_eq!(main.scenes[0].get("eevee_volumetric_shadow_samples"), 32.0);
        assert!(applied_gates(FileVersion::new(293, 20), true).is_empty());
        assert!(applied_gates(FileVersion::new(293, 19), false).is_empty());
    }
}

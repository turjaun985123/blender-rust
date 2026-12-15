//! BVH motion-capture import/export entry point: `bl_info`, both operators'
//! full property tables, the file-browser panels and layout rows, and the
//! execute/invoke planning logic.
//! SPDX-License-Identifier: GPL-2.0-or-later
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_anim_bvh/__init__.py";
pub const ORIGINAL_LINES: u32 = 403;
pub const STATUS: &str = "written-partial: bpy operator/panel registration, file selector, axis_conversion matrix and import_bvh/export_bvh execution are caller responsibilities";

pub struct BlInfo {
    pub name: &'static str, pub author: &'static str,
    pub version: (u32, u32, u32), pub blender: (u32, u32, u32),
    pub location: &'static str, pub description: &'static str, pub warning: &'static str,
    pub doc_url: &'static str, pub support: &'static str, pub category: &'static str,
}
pub const BL_INFO: BlInfo = BlInfo {
    name: "BioVision Motion Capture (BVH) format",
    author: "Blender Foundation", version: (1, 0, 1), blender: (2, 81, 6),
    location: "File > Import-Export",
    description: "Import-Export BVH from armature objects", warning: "",
    doc_url: "{BLENDER_MANUAL_URL}/addons/import_export/anim_bvh.html",
    support: "OFFICIAL", category: "Import-Export",
};
pub const RELOAD_MODULES: &[&str] = &["import_bvh", "export_bvh"];

#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str, pub kind: &'static str, pub name: &'static str,
    pub description: &'static str, pub default: &'static str,
    pub items: &'static [(&'static str, &'static str, &'static str)],
    pub min_max: Option<(f64, f64)>, pub soft_min_max: Option<(f64, f64)>,
}
const fn prop(identifier: &'static str, kind: &'static str, name: &'static str,
              description: &'static str, default: &'static str) -> PropertyDef {
    PropertyDef { identifier, kind, name, description, default, items: &[], min_max: None, soft_min_max: None }
}
pub const TARGET_ITEMS: &[(&str, &str, &str)] = &[
    ("ARMATURE", "Armature", ""), ("OBJECT", "Object", ""),
];
pub const IMPORT_ROTATE_ITEMS: &[(&str, &str, &str)] = &[
    ("QUATERNION", "Quaternion", "Convert rotations to quaternions"),
    ("NATIVE", "Euler (Native)", "Use the rotation order defined in the BVH file"),
    ("XYZ", "Euler (XYZ)", "Convert rotations to euler XYZ"),
    ("XZY", "Euler (XZY)", "Convert rotations to euler XZY"),
    ("YXZ", "Euler (YXZ)", "Convert rotations to euler YXZ"),
    ("YZX", "Euler (YZX)", "Convert rotations to euler YZX"),
    ("ZXY", "Euler (ZXY)", "Convert rotations to euler ZXY"),
    ("ZYX", "Euler (ZYX)", "Convert rotations to euler ZYX"),
];
/// Export has no QUATERNION item.
pub const EXPORT_ROTATE_ITEMS: &[(&str, &str, &str)] = &[
    ("NATIVE", "Euler (Native)", "Use the rotation order defined in the BVH file"),
    ("XYZ", "Euler (XYZ)", "Convert rotations to euler XYZ"),
    ("XZY", "Euler (XZY)", "Convert rotations to euler XZY"),
    ("YXZ", "Euler (YXZ)", "Convert rotations to euler YXZ"),
    ("YZX", "Euler (YZX)", "Convert rotations to euler YZX"),
    ("ZXY", "Euler (ZXY)", "Convert rotations to euler ZXY"),
    ("ZYX", "Euler (ZYX)", "Convert rotations to euler ZYX"),
];
const SCALE: PropertyDef = PropertyDef {
    identifier: "global_scale", kind: "FloatProperty", name: "Scale",
    description: "Scale the BVH by this value", default: "1.0", items: &[],
    min_max: Some((0.0001, 1000000.0)), soft_min_max: Some((0.001, 100.0)),
};

pub const IMPORT_OPERATOR: (&str, &str, &str, &[&str]) =
    ("import_anim.bvh", "Import BVH", "Load a BVH motion capture file", &["REGISTER", "UNDO"]);
/// `@orientation_helper(axis_forward='-Z', axis_up='Y')` on ImportBVH.
pub const IMPORT_AXIS_FORWARD: &str = "-Z";
pub const IMPORT_AXIS_UP: &str = "Y";
pub const IMPORT_PROPERTIES: &[PropertyDef] = &[
    prop("filter_glob", "StringProperty", "", "HIDDEN", "*.bvh"),
    PropertyDef { items: TARGET_ITEMS, ..prop("target", "EnumProperty", "Target", "Import target type", "ARMATURE") },
    SCALE,
    prop("frame_start", "IntProperty", "Start Frame", "Starting frame for the animation", "1"),
    prop("use_fps_scale", "BoolProperty", "Scale FPS",
         "Scale the frame-rate from the BVH to the current scenes, otherwise each BVH frame maps directly to a Blender frame", "False"),
    prop("update_scene_fps", "BoolProperty", "Update Scene FPS",
         "Set the scene frame-rate to that of the BVH file (note that this nullifies the 'Scale FPS' option, as the scale will be 1:1)", "False"),
    prop("update_scene_duration", "BoolProperty", "Update Scene Duration",
         "Extend the scene's duration to the BVH duration (never shortens the scene)", "False"),
    prop("use_cyclic", "BoolProperty", "Loop", "Loop the animation playback", "False"),
    PropertyDef { items: IMPORT_ROTATE_ITEMS,
        ..prop("rotate_mode", "EnumProperty", "Rotation", "Rotation conversion", "NATIVE") },
];
/// Keywords ignored when forwarding import properties to `import_bvh.load`.
pub const IMPORT_IGNORE_KEYWORDS: &[&str] = &["axis_forward", "axis_up", "filter_glob"];

pub const EXPORT_OPERATOR: (&str, &str, &str) =
    ("export_anim.bvh", "Export BVH", "Save a BVH motion capture file from an armature");
pub const EXPORT_PROPERTIES: &[PropertyDef] = &[
    prop("filter_glob", "StringProperty", "", "HIDDEN", "*.bvh"),
    SCALE,
    prop("frame_start", "IntProperty", "Start Frame", "Starting frame to export", "0"),
    prop("frame_end", "IntProperty", "End Frame", "End frame to export", "0"),
    PropertyDef { items: EXPORT_ROTATE_ITEMS,
        ..prop("rotate_mode", "EnumProperty", "Rotation", "Rotation conversion", "NATIVE") },
    prop("root_transform_only", "BoolProperty", "Root Translation Only",
         "Only write out translation channels for the root bone", "False"),
    prop("sort_children_by_names", "BoolProperty", "Sort Children By Name",
         "Sort the children of each bone alphabetically", "False"),
];
pub const EXPORT_IGNORE_KEYWORDS: &[&str] = &["axis_forward", "axis_up", "check_existing", "filter_glob"];
pub const FILENAME_EXT: &str = ".bvh";

#[derive(Clone, Copy, Debug)]
pub struct PanelDef {
    pub idname: &'static str, pub label: &'static str, pub parent_id: &'static str,
    pub options: &'static [&'static str], pub poll_operator: &'static str,
    pub rows: &'static [(&'static str, Option<&'static str>)],
}
const fn fb_panel(idname: &'static str, label: &'static str, options: &'static [&'static str],
                  poll_operator: &'static str, rows: &'static [(&'static str, Option<&'static str>)]) -> PanelDef {
    PanelDef { idname, label, parent_id: "FILE_PT_operator", options, poll_operator, rows }
}
pub const PANEL_SPACE_TYPE: &str = "FILE_BROWSER";
pub const PANEL_REGION_TYPE: &str = "TOOL_PROPS";
pub const PANELS: &[PanelDef] = &[
    fb_panel("BVH_PT_import_main", "", &["HIDE_HEADER"], "IMPORT_ANIM_OT_bvh",
             &[("target", None)]),
    fb_panel("BVH_PT_import_transform", "Transform", &[], "IMPORT_ANIM_OT_bvh",
             &[("global_scale", None), ("rotate_mode", None), ("axis_forward", None), ("axis_up", None)]),
    fb_panel("BVH_PT_import_animation", "Animation", &[], "IMPORT_ANIM_OT_bvh",
             &[("frame_start", None), ("use_fps_scale", None), ("use_cyclic", None),
               ("update_scene_fps", None), ("update_scene_duration", None)]),
    fb_panel("BVH_PT_export_transform", "Transform", &[], "EXPORT_ANIM_OT_bvh",
             &[("global_scale", None), ("rotate_mode", None),
               ("root_transform_only", None), ("sort_children_by_names", None)]),
    fb_panel("BVH_PT_export_animation", "Animation", &[], "EXPORT_ANIM_OT_bvh",
             &[("frame_start", Some("Frame Start")), ("frame_end", Some("End"))]),
];
/// Panel poll: the file browser's active operator must be the BVH one.
pub fn panel_poll(panel: &PanelDef, active_operator_idname: &str) -> bool {
    active_operator_idname == panel.poll_operator
}

pub const CLASSES: &[&str] = &[
    "ImportBVH", "BVH_PT_import_main", "BVH_PT_import_transform", "BVH_PT_import_animation",
    "ExportBVH", "BVH_PT_export_transform", "BVH_PT_export_animation",
];
pub const MENU_IMPORT: (&str, &str) = ("TOPBAR_MT_file_import", "Motion Capture (.bvh)");
pub const MENU_EXPORT: (&str, &str) = ("TOPBAR_MT_file_export", "Motion Capture (.bvh)");

/// Import operator state (defaults from the property table).
#[derive(Clone, Debug, PartialEq)]
pub struct ImportBvh {
    pub filepath: String, pub target: String, pub global_scale: f64,
    pub frame_start: i32, pub use_fps_scale: bool, pub update_scene_fps: bool,
    pub update_scene_duration: bool, pub use_cyclic: bool, pub rotate_mode: String,
    pub axis_forward: String, pub axis_up: String,
}
impl Default for ImportBvh {
    fn default() -> Self {
        Self { filepath: String::new(), target: "ARMATURE".into(), global_scale: 1.0,
               frame_start: 1, use_fps_scale: false, update_scene_fps: false,
               update_scene_duration: false, use_cyclic: false, rotate_mode: "NATIVE".into(),
               axis_forward: IMPORT_AXIS_FORWARD.into(), axis_up: IMPORT_AXIS_UP.into() }
    }
}
/// Keyword arguments forwarded to `import_bvh.load` (axis pair becomes the
/// caller-computed `global_matrix`, represented here by its inputs).
pub fn import_keywords(op: &ImportBvh) -> Vec<(&'static str, String)> {
    vec![
        ("filepath", op.filepath.clone()), ("target", op.target.clone()),
        ("global_scale", op.global_scale.to_string()), ("frame_start", op.frame_start.to_string()),
        ("use_fps_scale", op.use_fps_scale.to_string()),
        ("update_scene_fps", op.update_scene_fps.to_string()),
        ("update_scene_duration", op.update_scene_duration.to_string()),
        ("use_cyclic", op.use_cyclic.to_string()), ("rotate_mode", op.rotate_mode.clone()),
        ("global_matrix_from", format!("{}:{}", op.axis_forward, op.axis_up)),
    ]
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportBvh {
    pub filepath: String, pub global_scale: f64, pub frame_start: i32, pub frame_end: i32,
    pub rotate_mode: String, pub root_transform_only: bool, pub sort_children_by_names: bool,
}
impl Default for ExportBvh {
    fn default() -> Self {
        Self { filepath: String::new(), global_scale: 1.0, frame_start: 0, frame_end: 0,
               rotate_mode: "NATIVE".into(), root_transform_only: false, sort_children_by_names: false }
    }
}
/// `ExportBVH.poll`: active object exists and is an armature.
pub fn export_poll(object_type: Option<&str>) -> bool { object_type == Some("ARMATURE") }
/// `invoke` seeds the frame range from the scene.
pub fn export_invoke(op: &mut ExportBvh, scene_frame_start: i32, scene_frame_end: i32) {
    op.frame_start = scene_frame_start;
    op.frame_end = scene_frame_end;
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportExecute { Proceed, CancelledInvalidContext }
/// `execute` guard + frame-range fallback: when invoked, a changed
/// context (no armature) cancels with "Invalid context"; a 0/0 range
/// falls back to the scene range.
pub fn export_execute(op: &mut ExportBvh, is_invoke: bool, object_type: Option<&str>,
                      scene_frame_start: i32, scene_frame_end: i32) -> ExportExecute {
    if is_invoke && !export_poll(object_type) { return ExportExecute::CancelledInvalidContext; }
    if op.frame_start == 0 && op.frame_end == 0 {
        op.frame_start = scene_frame_start;
        op.frame_end = scene_frame_end;
    }
    ExportExecute::Proceed
}
pub const EXPORT_INVALID_CONTEXT_MSG: &str = "Invalid context";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registration { pub classes: Vec<&'static str>, pub menus: Vec<&'static str> }
impl Registration {
    pub fn register(&mut self) {
        for c in CLASSES { if !self.classes.contains(c) { self.classes.push(c); } }
        self.menus = vec![MENU_IMPORT.0, MENU_EXPORT.0];
    }
    pub fn unregister(&mut self) {
        for c in CLASSES { self.classes.retain(|x| x != c); }
        self.menus.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn property_tables() {
        assert_eq!(IMPORT_PROPERTIES.len(), 9);
        assert_eq!(EXPORT_PROPERTIES.len(), 7);
        assert_eq!(IMPORT_ROTATE_ITEMS.len(), 8);
        assert_eq!(EXPORT_ROTATE_ITEMS.len(), 7);
        assert_eq!(PANELS.len(), 5);
        assert!(panel_poll(&PANELS[0], "IMPORT_ANIM_OT_bvh"));
        assert!(!panel_poll(&PANELS[0], "EXPORT_ANIM_OT_bvh"));
    }
    #[test]
    fn export_frame_logic() {
        let mut op = ExportBvh::default();
        assert_eq!(export_execute(&mut op, true, Some("MESH"), 1, 250),
                   ExportExecute::CancelledInvalidContext);
        assert_eq!(export_execute(&mut op, false, None, 1, 250), ExportExecute::Proceed);
        assert_eq!((op.frame_start, op.frame_end), (1, 250));
        export_invoke(&mut op, 5, 60);
        assert_eq!((op.frame_start, op.frame_end), (5, 60));
    }
}

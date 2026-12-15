//! VR sidebar panels, menus and UI lists for the 3D Viewport "VR"
//! category. Class definitions and every layout call (prop / operator /
//! label / menu / template_list / popover / separator / column / row /
//! box, with literal arguments) extracted in full as data; conditional
//! draw logic implemented over stand-ins. Registering with bpy and
//! drawing through layout objects is the named omission.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/gui.py";
pub const ORIGINAL_LINES: u32 = 410;
pub const STATUS: &str = "written-partial: bpy Panel/Menu/UIList registration and layout drawing (layout calls are data)";

/// Imports in source order (module, names); the reload guard re-imports
/// the sibling `properties` module, and `space_view3d` is reached by
/// appending `../../startup/bl_ui` to sys.path.
pub const IMPORTS: &[(&str, &[&str])] = &[
    (".", &["properties"]),
    ("bpy", &[]),
    ("bpy.app.translations", &["pgettext_n as n_", "pgettext_iface as iface_", "contexts as i18n_contexts"]),
    ("bpy.types", &["Menu", "Panel", "UIList"]),
    ("os.path", &[]),
    ("sys", &[]),
    ("space_view3d", &["VIEW3D_PT_object_type_visibility"]),
];
pub const SYS_PATH_APPEND: &str = "../../startup/bl_ui";

/// One layout call inside a draw method. Non-literal arguments keep
/// their source expression text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutCall {
    pub kind: &'static str,
    pub args: &'static [&'static str],
    pub kwargs: &'static [(&'static str, &'static str)],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MethodDef {
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub layout_calls: &'static [LayoutCall],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub bl_label: &'static str,
    pub bl_parent_id: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_category: &'static str,
    pub bl_options: &'static str,
    pub methods: &'static [MethodDef],
}

/// All classes in source order, complete. `VRButtonsPanel` is the
/// shared mixin (VIEW_3D / UI / "VR"); panels without explicit
/// space/region/category inherit those.
pub const CLASSES: &[ClassDef] = &[
    ClassDef { name: "VRButtonsPanel", bases: &[], bl_label: "", bl_parent_id: "",
        bl_space_type: "VIEW_3D", bl_region_type: "UI", bl_category: "VR", bl_options: "",
        methods: &[] }, ClassDef { name: "VIEW3D_PT_vr_session", bases: &["VRButtonsPanel", "Panel"], bl_label: "VR Session", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "operator", args: &["wm.xr_session_toggle"], kwargs: &[("text", "toggle_info[0]"), ("translate", "False"), ("icon", "toggle_info[1]")] }, LayoutCall { kind: "box", args: &[], kwargs: &[] }, LayoutCall { kind: "row", args: &[], kwargs: &[] }, LayoutCall { kind: "label", args: &[], kwargs: &[("text", "f'{iface_('Connected:')} {session_state.runtime_name}'"), ("translate", "False")] }, LayoutCall { kind: "label", args: &[], kwargs: &[("text", "Disconnected")] }, LayoutCall { kind: "separator", args: &[], kwargs: &[] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True"), ("heading", "Tracking")] }, LayoutCall { kind: "prop", args: &["session_settings", "use_positional_tracking"], kwargs: &[("text", "Positional")] }, LayoutCall { kind: "prop", args: &["session_settings", "use_absolute_tracking"], kwargs: &[("text", "Absolute")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True"), ("heading", "Actions")] }, LayoutCall { kind: "prop", args: &["scene", "vr_actions_enable"], kwargs: &[] }] }] }, ClassDef { name: "VIEW3D_PT_vr_session_view", bases: &["VRButtonsPanel", "Panel"], bl_label: "View", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True"), ("heading", "Show")] }, LayoutCall { kind: "prop", args: &["session_settings", "show_floor"], kwargs: &[("text", "Floor")] }, LayoutCall { kind: "prop", args: &["session_settings", "show_passthrough"], kwargs: &[("text", "Passthrough")] }, LayoutCall { kind: "prop", args: &["session_settings", "show_annotation"], kwargs: &[("text", "Annotations")] }, LayoutCall { kind: "prop", args: &["session_settings", "show_selection"], kwargs: &[("text", "Selection")] }, LayoutCall { kind: "prop", args: &["session_settings", "show_controllers"], kwargs: &[("text", "Controllers")] }, LayoutCall { kind: "prop", args: &["session_settings", "show_custom_overlays"], kwargs: &[("text", "Custom Overlays")] }, LayoutCall { kind: "prop", args: &["session_settings", "show_object_extras"], kwargs: &[("text", "Object Extras")] }, LayoutCall { kind: "row", args: &[], kwargs: &[("align", "True"), ("heading", " ")] }, LayoutCall { kind: "popover", args: &[], kwargs: &[("panel", "VIEW3D_PT_vr_session_view_object_type_visibility"), ("icon_value", "session_settings.icon_from_show_object_viewport"), ("text", "")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True")] }, LayoutCall { kind: "prop", args: &["session_settings", "controller_draw_style"], kwargs: &[("text", "Controller Style")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True")] }, LayoutCall { kind: "prop", args: &["session_settings", "clip_start"], kwargs: &[("text", "Clip Start")] }, LayoutCall { kind: "prop", args: &["session_settings", "clip_end"], kwargs: &[("text", "End"), ("text_ctxt", "i18n_contexts.id_camera")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True")] }, LayoutCall { kind: "prop", args: &["session_settings", "view_scale"], kwargs: &[("text", "View Scale")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True")] }, LayoutCall { kind: "prop", args: &["session_settings", "fly_speed"], kwargs: &[("text", "Fly Speed")] }] }] }, ClassDef { name: "VIEW3D_PT_vr_session_view_object_type_visibility", bases: &["VIEW3D_PT_object_type_visibility"], bl_label: "", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[] }] }, ClassDef { name: "VIEW3D_UL_vr_captures", bases: &["UIList"], bl_label: "", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "draw_item", args: &["self", "context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "index"], layout_calls: &[LayoutCall { kind: "label", args: &[], kwargs: &[("icon", "OUTLINER_OB_CAMERA")] }, LayoutCall { kind: "prop", args: &["capture", "name"], kwargs: &[("text", "")] }] }] }, ClassDef { name: "VIEW3D_PT_vr_location_scouting", bases: &["VRButtonsPanel", "Panel"], bl_label: "Location Scouting", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "DEFAULT_CLOSED",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[] }] }, ClassDef { name: "VIEW3D_PT_vr_location_scouting_captures", bases: &["VRButtonsPanel", "Panel"], bl_label: "Captured Shots", bl_parent_id: "VIEW3D_PT_vr_location_scouting",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "row", args: &[], kwargs: &[] }, LayoutCall { kind: "template_list", args: &["VIEW3D_UL_vr_captures", "", "scene", "vr_captures", "scene", "vr_captures_selected"], kwargs: &[("rows", "5")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True")] }, LayoutCall { kind: "operator", args: &["view3d.vr_location_scouting_remove_capture"], kwargs: &[("icon", "REMOVE"), ("text", "")] }, LayoutCall { kind: "separator", args: &[], kwargs: &[] }, LayoutCall { kind: "operator", args: &["view3d.vr_location_scouting_add_camera_from_capture"], kwargs: &[("icon", "OUTLINER_OB_CAMERA"), ("text", "")] }, LayoutCall { kind: "operator", args: &["view3d.vr_location_scouting_add_marker_from_capture"], kwargs: &[("icon", "MARKER"), ("text", "")] }, LayoutCall { kind: "separator", args: &[], kwargs: &[] }, LayoutCall { kind: "operator", args: &["view3d.vr_location_scouting_browse_captures"], kwargs: &[("icon", "TRIA_UP"), ("text", "")] }, LayoutCall { kind: "operator", args: &["view3d.vr_location_scouting_browse_captures"], kwargs: &[("icon", "TRIA_DOWN"), ("text", "")] }, LayoutCall { kind: "operator", args: &["view3d.vr_location_scouting_capture_review"], kwargs: &[("text", "capture_review_text"), ("icon", "capture_review_icon"), ("depress", "is_reviewing")] }] }] }, ClassDef { name: "VIEW3D_PT_vr_location_scouting_viewfinder", bases: &["VRButtonsPanel", "Panel"], bl_label: "VR Viewfinder", bl_parent_id: "VIEW3D_PT_vr_location_scouting",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "draw_header", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "prop", args: &["session_settings", "viewfinder_enabled"], kwargs: &[("text", "")] }] }, MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "prop", args: &["session_settings", "viewfinder_hand"], kwargs: &[("text", "Hand"), ("expand", "True")] }, LayoutCall { kind: "prop", args: &["session_settings", "viewfinder_scale"], kwargs: &[("text", "Scale")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True"), ("heading", "Display")] }, LayoutCall { kind: "prop", args: &["session_settings", "viewfinder_crosshair_enabled"], kwargs: &[("text", "Crosshair")] }] }] }, ClassDef { name: "VIEW3D_PT_vr_location_scouting_viewfinder_passepartout", bases: &["VRButtonsPanel", "Panel"], bl_label: "Passepartout", bl_parent_id: "VIEW3D_PT_vr_location_scouting_viewfinder",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "DEFAULT_CLOSED",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "prop", args: &["session_settings", "viewfinder_passepartout_overscan"], kwargs: &[("text", "Overscan")] }, LayoutCall { kind: "prop", args: &["session_settings", "viewfinder_passepartout_opacity"], kwargs: &[("text", "Opacity")] }] }] }, ClassDef { name: "VIEW3D_MT_vr_landmark_menu", bases: &["Menu"], bl_label: "Landmark Controls", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "draw", args: &["self", "_context"], layout_calls: &[LayoutCall { kind: "operator", args: &["view3d.vr_camera_landmark_from_session"], kwargs: &[] }, LayoutCall { kind: "operator", args: &["view3d.vr_landmark_from_camera"], kwargs: &[] }, LayoutCall { kind: "operator", args: &["view3d.update_vr_landmark"], kwargs: &[] }, LayoutCall { kind: "separator", args: &[], kwargs: &[] }, LayoutCall { kind: "operator", args: &["view3d.cursor_to_vr_landmark"], kwargs: &[] }, LayoutCall { kind: "operator", args: &["view3d.camera_to_vr_landmark"], kwargs: &[] }, LayoutCall { kind: "operator", args: &["view3d.add_camera_from_vr_landmark"], kwargs: &[] }] }] }, ClassDef { name: "VIEW3D_UL_vr_landmarks", bases: &["UIList"], bl_label: "", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "draw_item", args: &["self", "context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "index"], layout_calls: &[LayoutCall { kind: "prop", args: &["landmark", "name"], kwargs: &[("text", "")] }, LayoutCall { kind: "operator", args: &["view3d.vr_landmark_activate"], kwargs: &[("text", ""), ("icon", "icon")] }] }] }, ClassDef { name: "VIEW3D_PT_vr_landmarks", bases: &["VRButtonsPanel", "Panel"], bl_label: "Landmarks", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "DEFAULT_CLOSED",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "row", args: &[], kwargs: &[] }, LayoutCall { kind: "template_list", args: &["VIEW3D_UL_vr_landmarks", "", "scene", "vr_landmarks", "scene", "vr_landmarks_selected"], kwargs: &[("rows", "3")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True")] }, LayoutCall { kind: "operator", args: &["view3d.vr_landmark_add"], kwargs: &[("icon", "ADD"), ("text", "")] }, LayoutCall { kind: "operator", args: &["view3d.vr_landmark_remove"], kwargs: &[("icon", "REMOVE"), ("text", "")] }, LayoutCall { kind: "operator", args: &["view3d.vr_landmark_from_session"], kwargs: &[("icon", "PLUS"), ("text", "")] }, LayoutCall { kind: "menu", args: &["VIEW3D_MT_vr_landmark_menu"], kwargs: &[("icon", "DOWNARROW_HLT"), ("text", "")] }, LayoutCall { kind: "prop", args: &["landmark_selected", "type"], kwargs: &[] }, LayoutCall { kind: "prop", args: &["landmark_selected", "base_pose_object"], kwargs: &[] }, LayoutCall { kind: "prop", args: &["landmark_selected", "base_scale"], kwargs: &[("text", "Scale")] }, LayoutCall { kind: "prop", args: &["landmark_selected", "base_pose_location"], kwargs: &[("text", "Location")] }, LayoutCall { kind: "prop", args: &["landmark_selected", "base_pose_angle"], kwargs: &[("text", "Angle")] }, LayoutCall { kind: "prop", args: &["landmark_selected", "base_scale"], kwargs: &[("text", "Scale")] }] }] }, ClassDef { name: "VIEW3D_PT_vr_actionmaps", bases: &["VRButtonsPanel", "Panel"], bl_label: "Action Maps", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "DEFAULT_CLOSED",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True")] }, LayoutCall { kind: "prop", args: &["scene", "vr_actions_use_gamepad"], kwargs: &[("text", "Gamepad")] }, LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True"), ("heading", "Extensions")] }, LayoutCall { kind: "prop", args: &["scene", "vr_actions_enable_reverb_g2"], kwargs: &[("text", "HP Reverb G2")] }, LayoutCall { kind: "prop", args: &["scene", "vr_actions_enable_vive_cosmos"], kwargs: &[("text", "HTC Vive Cosmos")] }, LayoutCall { kind: "prop", args: &["scene", "vr_actions_enable_vive_focus"], kwargs: &[("text", "HTC Vive Focus")] }, LayoutCall { kind: "prop", args: &["scene", "vr_actions_enable_huawei"], kwargs: &[("text", "Huawei")] }] }] }, ClassDef { name: "VIEW3D_PT_vr_viewport_feedback", bases: &["VRButtonsPanel", "Panel"], bl_label: "Viewport Feedback", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "DEFAULT_CLOSED",
        methods: &[MethodDef { name: "draw", args: &["self", "context"], layout_calls: &[LayoutCall { kind: "column", args: &[], kwargs: &[("align", "True")] }, LayoutCall { kind: "label", args: &[], kwargs: &[("icon", "STATUS_WARNING"), ("text", "Note:")] }, LayoutCall { kind: "label", args: &[], kwargs: &[("text", "Settings here may have a significant")] }, LayoutCall { kind: "label", args: &[], kwargs: &[("text", "performance impact!")] }, LayoutCall { kind: "separator", args: &[], kwargs: &[] }, LayoutCall { kind: "prop", args: &["view3d.shading", "vr_show_virtual_camera"], kwargs: &[] }, LayoutCall { kind: "prop", args: &["view3d.shading", "vr_show_controllers"], kwargs: &[] }, LayoutCall { kind: "prop", args: &["view3d.shading", "vr_show_landmarks"], kwargs: &[] }, LayoutCall { kind: "prop", args: &["view3d.shading", "vr_show_captures"], kwargs: &[] }, LayoutCall { kind: "prop", args: &["view3d", "mirror_xr_session"], kwargs: &[] }] }] }, ClassDef { name: "VIEW3D_PT_vr_info", bases: &["VRButtonsPanel", "Panel"], bl_label: "VR Info", bl_parent_id: "",
        bl_space_type: "", bl_region_type: "", bl_category: "", bl_options: "",
        methods: &[MethodDef { name: "poll", args: &["cls", "_context"], layout_calls: &[] }, MethodDef { name: "draw", args: &["self", "_context"], layout_calls: &[LayoutCall { kind: "label", args: &[], kwargs: &[("icon", "STATUS_ERROR"), ("text", "missing_support_string")] }] }] },
];

/// The `classes` registration tuple, in order. Note
/// `VIEW3D_PT_vr_info` is defined but deliberately absent here.
pub const REGISTER_CLASSES: &[&str] = &["VIEW3D_PT_vr_session", "VIEW3D_PT_vr_session_view", "VIEW3D_PT_vr_session_view_object_type_visibility", "VIEW3D_PT_vr_location_scouting", "VIEW3D_PT_vr_location_scouting_captures", "VIEW3D_PT_vr_location_scouting_viewfinder", "VIEW3D_PT_vr_location_scouting_viewfinder_passepartout", "VIEW3D_PT_vr_landmarks", "VIEW3D_PT_vr_actionmaps", "VIEW3D_PT_vr_viewport_feedback", "VIEW3D_UL_vr_landmarks", "VIEW3D_UL_vr_captures", "VIEW3D_MT_vr_landmark_menu"];

/// BoolProperties attached to `View3DShading` in register (the only
/// per-3D-View struct with custom property support):
/// (attribute, name, default).
pub const SHADING_PROPS: &[(&str, &str, bool)] = &[
    ("vr_show_virtual_camera", "Show VR Camera", false),
    ("vr_show_controllers", "Show VR Controllers", false),
    ("vr_show_landmarks", "Show Landmarks", false),
    ("vr_show_captures", "Show Location Scouting Captures", true),
];

pub fn class_def(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

/// Effective (space, region, category): own attributes, else the
/// VRButtonsPanel mixin's.
pub fn effective_space(c: &ClassDef) -> (&'static str, &'static str, &'static str) {
    let mixin = class_def("VRButtonsPanel").expect("mixin defined");
    let pick = |own: &'static str, inh: &'static str| if own.is_empty() { inh } else { own };
    (pick(c.bl_space_type, mixin.bl_space_type),
     pick(c.bl_region_type, mixin.bl_region_type),
     pick(c.bl_category, mixin.bl_category))
}

/// Child panels of a parent panel, in source order.
pub fn child_panels(parent: &str) -> Vec<&'static str> {
    CLASSES.iter().filter(|c| c.bl_parent_id == parent).map(|c| c.name).collect()
}

/// All operator idnames referenced by any layout call, deduplicated
/// in first-use order.
pub fn referenced_operators() -> Vec<&'static str> {
    let mut out: Vec<&str> = Vec::new();
    for c in CLASSES { for m in c.methods { for call in m.layout_calls {
        if call.kind == "operator" {
            if let Some(id) = call.args.first() {
                if !out.contains(id) { out.push(id); }
            }
        }
    } } }
    out
}

// ---- Conditional draw logic over stand-ins ----

/// Session toggle button: (text, icon). SNAP_FACE doubles as a stop
/// icon while running.
pub fn session_toggle(running: bool) -> (&'static str, &'static str) {
    if running { ("Stop VR Session", "SNAP_FACE") } else { ("Start VR Session", "PLAY") }
}

/// Connection status row: (text, active). Connected shows the runtime
/// name; otherwise an inactive "Disconnected" label.
pub fn connection_label(running: bool, runtime_name: Option<&str>) -> (String, bool) {
    match (running, runtime_name) {
        (true, Some(name)) => (format!("Connected: {name}"), true),
        _ => ("Disconnected".to_string(), false),
    }
}

/// Capture-review button: (text, icon, depress).
pub fn capture_review_button(reviewing: bool) -> (&'static str, &'static str, bool) {
    if reviewing { ("Exit Review", "CANCEL", true) }
    else { ("Review VR Captures", "HIDE_OFF", false) }
}

/// Landmark list row activate icon.
pub fn landmark_row_icon(index: usize, active_index: usize) -> &'static str {
    if index == active_index { "RADIOBUT_ON" } else { "RADIOBUT_OFF" }
}

/// Property rows under the landmark list for the selected landmark
/// type: (property, text-or-empty). No selection -> no rows; the type
/// row itself is always shown first when a landmark is selected.
pub fn landmark_prop_rows(selected_type: Option<&str>) -> Vec<(&'static str, &'static str)> {
    let Some(t) = selected_type else { return Vec::new() };
    let mut rows = vec![("type", "")];
    match t {
        "OBJECT" => rows.extend([("base_pose_object", ""), ("base_scale", "Scale")]),
        "CUSTOM" => rows.extend([("base_pose_location", "Location"),
            ("base_pose_angle", "Angle"), ("base_scale", "Scale")]),
        _ => {}
    }
    rows
}

/// `VIEW3D_PT_vr_info.poll`: shown only when built without OpenXR.
pub fn vr_info_poll(xr_openxr_build: bool) -> bool { !xr_openxr_build }
pub const VR_INFO_TEXT: &str = "Built without VR/OpenXR features";
pub const VR_INFO_ICON: &str = "STATUS_ERROR";

/// Template-list row counts: captures 5, landmarks 3.
pub const CAPTURE_LIST_ROWS: u32 = 5;
pub const LANDMARK_LIST_ROWS: u32 = 3;

/// Consistency: parents exist, registered classes are all defined,
/// the info panel stays unregistered, every operator reference looks
/// like an idname (contains a dot).
pub fn validate() -> Result<(), &'static str> {
    for c in CLASSES {
        if !c.bl_parent_id.is_empty() && class_def(c.bl_parent_id).is_none() {
            return Err("unknown parent panel");
        }
    }
    for name in REGISTER_CLASSES {
        if class_def(name).is_none() { return Err("registered class not defined"); }
    }
    if REGISTER_CLASSES.contains(&"VIEW3D_PT_vr_info") { return Err("info panel registered"); }
    if referenced_operators().iter().any(|id| !id.contains('.')) {
        return Err("operator reference is not an idname");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn structure_is_consistent() { assert_eq!(validate(), Ok(())); }
    #[test]
    fn panel_tree() {
        assert_eq!(child_panels("VIEW3D_PT_vr_location_scouting"),
            ["VIEW3D_PT_vr_location_scouting_captures", "VIEW3D_PT_vr_location_scouting_viewfinder"]);
        let session = class_def("VIEW3D_PT_vr_session").unwrap();
        assert_eq!(effective_space(session), ("VIEW_3D", "UI", "VR"));
        assert_eq!(REGISTER_CLASSES.len(), 13);
    }
    #[test]
    fn conditional_draw_logic() {
        assert_eq!(session_toggle(false), ("Start VR Session", "PLAY"));
        assert_eq!(session_toggle(true), ("Stop VR Session", "SNAP_FACE"));
        assert_eq!(connection_label(true, Some("SteamVR")), ("Connected: SteamVR".into(), true));
        assert_eq!(connection_label(false, None), ("Disconnected".into(), false));
        assert_eq!(capture_review_button(true), ("Exit Review", "CANCEL", true));
        assert_eq!(landmark_row_icon(1, 1), "RADIOBUT_ON");
        assert_eq!(landmark_prop_rows(Some("CUSTOM")).len(), 4);
        assert_eq!(landmark_prop_rows(Some("SCENE_CAMERA")).len(), 1);
        assert!(landmark_prop_rows(None).is_empty());
        assert!(vr_info_poll(false) && !vr_info_poll(true));
    }
    #[test]
    fn operators_referenced() {
        let ops = referenced_operators();
        assert!(ops.contains(&"wm.xr_session_toggle"));
        assert!(ops.contains(&"view3d.vr_landmark_activate"));
    }
}

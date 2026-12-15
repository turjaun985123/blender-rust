//! VR landmark / location-scouting operators and gizmos. Operator and
//! gizmo class definitions extracted in full as data; execute/poll
//! logic implemented over stand-ins. Registering with bpy, creating
//! bpy.data cameras/markers, XR session state, ray-casting and gpu
//! gizmo drawing are the named omissions.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/operators.py";
pub const ORIGINAL_LINES: u32 = 1175;
pub const STATUS: &str = "written-partial: bpy operator/gizmo registration, bpy.data creation, XR session state, ray-cast and gpu drawing (definitions are data, logic over stand-ins)";

pub const IMPORTS: &[(&str, &[&str])] = &[
    (".", &["properties"]),
    ("bpy", &[]),
    ("gpu", &[]),
    ("bpy.app.translations", &["pgettext_data as data_"]),
    ("bpy.types", &["Gizmo", "GizmoGroup", "Operator"]),
    ("math", &[]),
    ("math", &["radians"]),
    ("mathutils", &["Color", "Euler", "Matrix", "Quaternion", "Vector"]),
];

/// One operator/gizmo class: bl_* attributes, annotated bpy.props
/// (name, annotation source), and methods (name, decorators).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassDef {
    pub name: &'static str,
    pub base: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_description: &'static str,
    pub bl_options: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub props: &'static [(&'static str, &'static str)],
    pub methods: &'static [(&'static str, &'static str)],
}

/// All classes in source order, complete.
pub const CLASSES: &[ClassDef] = &[
    ClassDef { name: "VIEW3D_OT_vr_landmark_add", base: "Operator", bl_idname: "view3d.vr_landmark_add", bl_label: "Add VR Landmark",
        bl_description: "Add a new VR landmark to the list and select it", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_landmark_from_camera", base: "Operator", bl_idname: "view3d.vr_landmark_from_camera", bl_label: "Add VR Landmark from Camera",
        bl_description: "Add a new VR landmark from the active camera object to the list and select it", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_landmark_from_session", base: "Operator", bl_idname: "view3d.vr_landmark_from_session", bl_label: "Add VR Landmark from Session",
        bl_description: "Add VR landmark from the viewer pose of the running VR session to the list and select it", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_camera_landmark_from_session", base: "Operator", bl_idname: "view3d.vr_camera_landmark_from_session", bl_label: "Add Camera and VR Landmark from Session",
        bl_description: "Create a new Camera and VR Landmark from the viewer pose of the running VR session and select it", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_update_vr_landmark", base: "Operator", bl_idname: "view3d.update_vr_landmark", bl_label: "Update Custom VR Landmark",
        bl_description: "Update the selected landmark from the current viewer pose in the VR session", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_landmark_remove", base: "Operator", bl_idname: "view3d.vr_landmark_remove", bl_label: "Remove VR Landmark",
        bl_description: "Delete the selected VR landmark from the list", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("execute", "")] }, ClassDef { name: "VIEW3D_OT_cursor_to_vr_landmark", base: "Operator", bl_idname: "view3d.cursor_to_vr_landmark", bl_label: "Cursor to VR Landmark",
        bl_description: "Move the 3D Cursor to the selected VR Landmark", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_add_camera_from_vr_landmark", base: "Operator", bl_idname: "view3d.add_camera_from_vr_landmark", bl_label: "New Camera from VR Landmark",
        bl_description: "Create a new Camera from the selected VR Landmark", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("execute", "")] }, ClassDef { name: "VIEW3D_OT_camera_to_vr_landmark", base: "Operator", bl_idname: "view3d.camera_to_vr_landmark", bl_label: "Scene Camera to VR Landmark",
        bl_description: "Position the scene camera at the selected landmark", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_landmark_activate", base: "Operator", bl_idname: "view3d.vr_landmark_activate", bl_label: "Activate VR Landmark",
        bl_description: "Change to the selected VR landmark from the list", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[("index", "bpy.props.IntProperty(name='Index', options={'HIDDEN'})")], methods: &[("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_viewfinder_capture", base: "Operator", bl_idname: "view3d.vr_location_scouting_viewfinder_capture", bl_label: "Viewfinder Capture",
        bl_description: "Create a VR Capture from the Viewfinder pose and mark it as selected", bl_options: "INTERNAL,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", ""), ("invoke", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_viewfinder_apply_action", base: "Operator", bl_idname: "view3d.vr_location_scouting_viewfinder_apply_action", bl_label: "Viewfinder Apply Action",
        bl_description: "Apply the currently selected Viewfinder action (Zoom Control/Playback selection for now)", bl_options: "INTERNAL", bl_space_type: "", bl_region_type: "",
        props: &[("action_up", "bpy.props.BoolProperty(name='Is Up Action', options={'HIDDEN'})")], methods: &[("get_next_in_map", "staticmethod"), ("focus_distance_raycast", "staticmethod"), ("poll", "classmethod"), ("execute", ""), ("invoke", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_viewfinder_cycle_mode", base: "Operator", bl_idname: "view3d.vr_location_scouting_viewfinder_cycle_mode", bl_label: "Viewfinder Cycle Mode",
        bl_description: "Cycle the currently active Viewfinder mode", bl_options: "INTERNAL", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("execute", ""), ("invoke", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_viewfinder_cycle_action", base: "Operator", bl_idname: "view3d.vr_location_scouting_viewfinder_cycle_action", bl_label: "Viewfinder Cycle Action",
        bl_description: "Cycle the currently active Viewfinder action left or right", bl_options: "INTERNAL", bl_space_type: "", bl_region_type: "",
        props: &[("cycle_left", "bpy.props.BoolProperty(name='Cycle Left', default=False, options={'HIDDEN', 'SKIP_SAVE'})")], methods: &[("execute", ""), ("invoke", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_viewfinder_swap_hands", base: "Operator", bl_idname: "view3d.vr_location_scouting_viewfinder_swap_hands", bl_label: "Viewfinder Swap Hands",
        bl_description: "Swap user hand used to hold the Viewfinder", bl_options: "INTERNAL", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("execute", ""), ("invoke", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_add_camera_from_capture", base: "Operator", bl_idname: "view3d.vr_location_scouting_add_camera_from_capture", bl_label: "Add Camera from VR Capture",
        bl_description: "Create a new Camera Object from the selected VR Capture", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_add_marker_from_capture", base: "Operator", bl_idname: "view3d.vr_location_scouting_add_marker_from_capture", bl_label: "Add Camera Marker from VR Capture",
        bl_description: "Create a new Camera bound to a Marker from the selected VR Capture at the current frame", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_active_camera_to_capture", base: "Operator", bl_idname: "view3d.vr_location_scouting_active_camera_to_capture", bl_label: "Set Active Camera from VR Capture",
        bl_description: "Set the active Scene Camera settings from the selected VR Capture", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_remove_capture", base: "Operator", bl_idname: "view3d.vr_location_scouting_remove_capture", bl_label: "Remove Location Scouting Capture",
        bl_description: "Remove the selected Location Scouting Capture", bl_options: "REGISTER,UNDO", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_OT_vr_location_scouting_browse_captures", base: "Operator", bl_idname: "view3d.vr_location_scouting_browse_captures", bl_label: "Browse Location Scouting Captures",
        bl_description: "Browse Location Scouting Captures forward or backward", bl_options: "", bl_space_type: "", bl_region_type: "",
        props: &[("backward", "bpy.props.BoolProperty(name='Browse Backward', default=False, options={'HIDDEN', 'SKIP_SAVE'})")], methods: &[("poll", "classmethod"), ("execute", "")] }, ClassDef { name: "VIEW3D_GT_vr_camera_cone", base: "Gizmo", bl_idname: "VIEW_3D_GT_vr_camera_cone", bl_label: "",
        bl_description: "", bl_options: "", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("draw", "")] }, ClassDef { name: "VIEW3D_GT_vr_controller_grip", base: "Gizmo", bl_idname: "VIEW_3D_GT_vr_controller_grip", bl_label: "",
        bl_description: "", bl_options: "", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("draw", "")] }, ClassDef { name: "VIEW3D_GT_vr_controller_aim", base: "Gizmo", bl_idname: "VIEW_3D_GT_vr_controller_aim", bl_label: "",
        bl_description: "", bl_options: "", bl_space_type: "", bl_region_type: "",
        props: &[], methods: &[("draw", "")] }, ClassDef { name: "VIEW3D_GGT_vr_viewer_pose", base: "GizmoGroup", bl_idname: "VIEW3D_GGT_vr_viewer_pose", bl_label: "VR Viewer Pose Indicator",
        bl_description: "", bl_options: "3D,PERSISTENT,SCALE,VR_REDRAWS", bl_space_type: "VIEW_3D", bl_region_type: "WINDOW",
        props: &[], methods: &[("poll", "classmethod"), ("_get_viewer_pose_matrix", "staticmethod"), ("setup", ""), ("draw_prepare", "")] }, ClassDef { name: "VIEW3D_GGT_vr_controller_poses", base: "GizmoGroup", bl_idname: "VIEW3D_GGT_vr_controller_poses", bl_label: "VR Controller Poses Indicator",
        bl_description: "", bl_options: "3D,PERSISTENT,SCALE,VR_REDRAWS", bl_space_type: "VIEW_3D", bl_region_type: "WINDOW",
        props: &[], methods: &[("poll", "classmethod"), ("_get_controller_pose_matrix", "staticmethod"), ("setup", ""), ("draw_prepare", "")] }, ClassDef { name: "VIEW3D_GGT_vr_landmarks", base: "GizmoGroup", bl_idname: "VIEW3D_GGT_vr_landmarks", bl_label: "VR Landmark Indicators",
        bl_description: "", bl_options: "3D,PERSISTENT,SCALE", bl_space_type: "VIEW_3D", bl_region_type: "WINDOW",
        props: &[], methods: &[("poll", "classmethod"), ("setup", ""), ("draw_prepare", "")] }, ClassDef { name: "VIEW3D_GGT_vr_captures", base: "GizmoGroup", bl_idname: "VIEW3D_GGT_vr_captures", bl_label: "VR Location Scouting Captures Indicators",
        bl_description: "", bl_options: "3D,DEPTH_3D,PERSISTENT,SCALE", bl_space_type: "VIEW_3D", bl_region_type: "WINDOW",
        props: &[], methods: &[("compute_aspect", "staticmethod"), ("get_selection_color", "staticmethod"), ("get_transform_matrix", "staticmethod"), ("poll", "classmethod"), ("setup", ""), ("draw_prepare", "")] },
];

/// The `classes` registration tuple, in order.
pub const REGISTER_CLASSES: &[&str] = &["VIEW3D_OT_vr_landmark_add", "VIEW3D_OT_vr_landmark_remove", "VIEW3D_OT_vr_landmark_activate", "VIEW3D_OT_vr_landmark_from_session", "VIEW3D_OT_vr_camera_landmark_from_session", "VIEW3D_OT_add_camera_from_vr_landmark", "VIEW3D_OT_camera_to_vr_landmark", "VIEW3D_OT_vr_landmark_from_camera", "VIEW3D_OT_cursor_to_vr_landmark", "VIEW3D_OT_update_vr_landmark", "VIEW3D_OT_vr_location_scouting_viewfinder_capture", "VIEW3D_OT_vr_location_scouting_viewfinder_apply_action", "VIEW3D_OT_vr_location_scouting_add_camera_from_capture", "VIEW3D_OT_vr_location_scouting_add_marker_from_capture", "VIEW3D_OT_vr_location_scouting_active_camera_to_capture", "VIEW3D_OT_vr_location_scouting_remove_capture", "VIEW3D_OT_vr_location_scouting_browse_captures", "VIEW3D_OT_vr_location_scouting_viewfinder_cycle_mode", "VIEW3D_OT_vr_location_scouting_viewfinder_cycle_action", "VIEW3D_OT_vr_location_scouting_viewfinder_swap_hands", "VIEW3D_GT_vr_camera_cone", "VIEW3D_GT_vr_controller_grip", "VIEW3D_GT_vr_controller_aim", "VIEW3D_GGT_vr_viewer_pose", "VIEW3D_GGT_vr_controller_poses", "VIEW3D_GGT_vr_landmarks", "VIEW3D_GGT_vr_captures"];

// ---- Logic over stand-ins ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpResult { Finished, Cancelled }

/// Stand-in landmark (mirrors properties.VRLandmark fields used here).
#[derive(Clone, Debug, PartialEq)]
pub struct Landmark {
    pub name: String,
    pub landmark_type: &'static str, // SCENE_CAMERA / OBJECT / CUSTOM
    pub base_pose_object: Option<String>,
    pub base_pose_location: [f64; 3],
    pub base_pose_angle: f64,
}
impl Default for Landmark {
    fn default() -> Self { Landmark { name: "Landmark".into(), landmark_type: "SCENE_CAMERA",
        base_pose_object: None, base_pose_location: [0.0; 3], base_pose_angle: 0.0 } }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LandmarkList { pub items: Vec<Landmark>, pub selected: isize, pub active: isize }

/// vr_landmark_add: append and select the new landmark.
pub fn landmark_add(list: &mut LandmarkList) -> OpResult {
    list.items.push(Landmark::default());
    list.selected = list.items.len() as isize - 1;
    OpResult::Finished
}

/// vr_landmark_from_camera poll/execute.
pub fn landmark_from_camera_poll(active_object_type: Option<&str>) -> bool {
    active_object_type == Some("CAMERA")
}
pub fn landmark_from_camera(list: &mut LandmarkList, cam_name: &str) -> OpResult {
    list.items.push(Landmark { name: format!("LM_{cam_name}"), landmark_type: "OBJECT",
        base_pose_object: Some(cam_name.to_string()), ..Default::default() });
    list.selected = list.items.len() as isize - 1;
    OpResult::Finished
}

/// vr_landmark_from_session: CUSTOM landmark at the viewer pose
/// (location + Z euler angle). Poll: session running.
pub fn landmark_from_session(list: &mut LandmarkList, loc: [f64; 3], euler_z: f64) -> OpResult {
    list.items.push(Landmark { landmark_type: "CUSTOM", base_pose_location: loc,
        base_pose_angle: euler_z, ..Default::default() });
    list.selected = list.items.len() as isize - 1;
    OpResult::Finished
}

/// vr_camera_landmark_from_session: OBJECT landmark bound to a new
/// camera named "Camera_<landmark name>" at the viewer pose; returns
/// the camera name to create (bpy.data creation is the omission).
pub fn camera_landmark_from_session(list: &mut LandmarkList) -> String {
    let lm = Landmark::default();
    let cam_name = format!("Camera_{}", lm.name);
    list.items.push(Landmark { landmark_type: "OBJECT",
        base_pose_object: Some(cam_name.clone()), ..lm });
    list.selected = list.items.len() as isize - 1;
    cam_name
}

/// update_vr_landmark poll: session running and selected is CUSTOM.
/// Execute copies viewer pose (note: source assigns the whole euler
/// to base_pose_angle) and re-activates to flush + reset.
pub fn update_landmark_poll(session_running: bool, selected_type: &str) -> bool {
    session_running && selected_type == "CUSTOM"
}

/// vr_landmark_remove: only when more than one landmark; removes the
/// selected and decrements the selection index unconditionally.
pub fn landmark_remove(list: &mut LandmarkList) -> OpResult {
    if list.items.len() > 1 {
        list.items.remove(list.selected as usize);
        list.selected -= 1;
    }
    OpResult::Finished
}

/// cursor_to_vr_landmark poll + target position by landmark type.
pub fn cursor_to_landmark_poll(landmark_type: &str, has_scene_camera: bool, has_object: bool) -> bool {
    match landmark_type {
        "SCENE_CAMERA" => has_scene_camera,
        "OBJECT" => has_object,
        _ => true,
    }
}
pub fn landmark_position(landmark_type: &str, camera_loc: [f64; 3], object_loc: [f64; 3],
                         custom_loc: [f64; 3]) -> [f64; 3] {
    match landmark_type {
        "SCENE_CAMERA" => camera_loc,
        "OBJECT" => object_loc,
        _ => custom_loc,
    }
}

/// Camera created from a landmark / capture: name and euler rotation
/// (pi/2, 0, angle) for landmark cameras.
pub fn camera_from_landmark_name(landmark_name: &str) -> String {
    format!("Camera_{landmark_name}")
}
pub fn landmark_camera_euler(angle: f64) -> [f64; 3] {
    [std::f64::consts::PI / 2.0, 0.0, angle]
}
/// camera_to_vr_landmark poll: scene camera exists.
pub fn camera_to_landmark_poll(has_scene_camera: bool) -> bool { has_scene_camera }

/// vr_landmark_activate: index property if set, else the selection;
/// out-of-range index cancels.
pub fn landmark_activate(list: &mut LandmarkList, index: isize, index_is_set: bool) -> OpResult {
    if index >= list.items.len() as isize { return OpResult::Cancelled; }
    list.active = if index_is_set { index } else { list.selected };
    OpResult::Finished
}

/// Viewfinder hand matching: LEFT/RIGHT -> user path.
pub fn viewfinder_hand_user_path(hand: &str) -> Option<&'static str> {
    match hand { "LEFT" => Some("/user/hand/left"), "RIGHT" => Some("/user/hand/right"), _ => None }
}
pub fn xr_event_match_viewfinder_hand(event_user_path: &str, viewfinder_hand: &str) -> bool {
    viewfinder_hand_user_path(viewfinder_hand) == Some(event_user_path)
}

/// First available "Base_001"-style name (nested helper of the
/// viewfinder capture operator).
pub fn unique_name(existing: &[String], base: &str) -> String {
    let mut used: Vec<u32> = Vec::new();
    for name in existing {
        if name.starts_with(base) && name.len() == base.len() + 4 {
            let suffix = &name[base.len() + 1..];
            if suffix.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(v) = suffix.parse() { used.push(v); }
            }
        }
    }
    let mut idx = 1;
    while used.contains(&idx) { idx += 1; }
    format!("{base}_{idx:03}")
}

/// Viewfinder capture poll: running + enabled + LIVE mode.
pub fn viewfinder_capture_poll(running: bool, enabled: bool, active_mode: &str) -> bool {
    running && enabled && active_mode == "LIVE"
}
/// Viewfinder apply-action / swap-hands polls.
pub fn viewfinder_apply_poll(running: bool, enabled: bool) -> bool { running && enabled }

/// get_next_in_map: nearest index to current, then step up/down
/// clamped at the bounds.
pub fn get_next_in_map(current: f64, map: &[f64], up_dir: bool) -> usize {
    let mut best = 0usize;
    let mut best_diff = f64::INFINITY;
    for (i, elem) in map.iter().enumerate() {
        let d = (elem - current).abs();
        if d < best_diff { best_diff = d; best = i; }
    }
    if up_dir { (best + 1).min(map.len() - 1) } else { best.saturating_sub(1) }
}

/// Live-mode stepping tables.
pub const FOCAL_MAP: &[f64] = &[18.0, 20.0, 24.0, 28.0, 35.0, 50.0, 70.0, 85.0, 100.0, 135.0, 200.0, 300.0];
pub const FSTOP_MAP: &[f64] = &[0.1, 0.2, 0.4, 0.8, 1.0, 1.2, 1.4, 1.7, 2.0, 2.4, 2.8, 3.3,
    4.0, 4.8, 5.6, 6.7, 8.0, 9.5, 11.0, 13.0, 16.0, 19.0, 22.0, 27.0, 32.0];

/// Viewfinder modes and the apply-action state machine outcomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewfinderMode { Live, Playback, Confirm }

/// Cycle mode: LIVE <-> PLAYBACK only; CONFIRM cancels.
pub fn cycle_mode(mode: ViewfinderMode) -> Option<ViewfinderMode> {
    match mode {
        ViewfinderMode::Live => Some(ViewfinderMode::Playback),
        ViewfinderMode::Playback => Some(ViewfinderMode::Live),
        ViewfinderMode::Confirm => None,
    }
}

/// Cycle action within an enum key list. In LIVE mode with DoF
/// disabled, cycling is limited to entries up to and including "DOF"
/// (only non-DoF actions reachable).
pub fn cycle_action(keys: &[&str], current: &str, cycle_left: bool,
                    live_mode: bool, dof_enabled: bool) -> Option<&'static str> {
    let cur = keys.iter().position(|k| *k == current)?;
    let len = if live_mode && !dof_enabled {
        keys.iter().position(|k| *k == "DOF").map(|i| i + 1).unwrap_or(keys.len())
    } else { keys.len() };
    let incr: isize = if cycle_left { -1 } else { 1 };
    let next = (cur as isize + incr).rem_euclid(len as isize) as usize;
    // keys are 'static enum names in the source (RNA enum items).
    Some(known_static(keys[next]))
}
fn known_static(s: &str) -> &'static str {
    // Callers pass 'static key tables; match known keys to return
    // a 'static name without leaking.
    match s {
        "LENS" => "LENS", "DOF" => "DOF", "FOCUS" => "FOCUS", "APERTURE" => "APERTURE",
        "BROWSE" => "BROWSE", "PREVIEW" => "PREVIEW", "DELETE" => "DELETE",
        "CANCEL" => "CANCEL", "CONFIRM" => "CONFIRM", "LEFT" => "LEFT", "RIGHT" => "RIGHT",
        _ => "",
    }
}

/// Swap hands: next enum value cyclically.
pub fn swap_hands(keys: &[&str], current: &str) -> Option<&'static str> {
    cycle_action(keys, current, false, false, true)
}

/// Capture list stand-in + operators.
#[derive(Clone, Debug, PartialEq)]
pub struct Capture {
    pub name: String,
    pub location: [f64; 3],
    pub orientation: [f64; 4],
    pub lens_focal: f64,
    pub dof_enabled: bool,
    pub dof_distance: f64,
    pub dof_fstop: f64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CaptureList { pub items: Vec<Capture>, pub selected: isize }

pub fn captures_poll(count: usize) -> bool { count > 0 }

/// Browse captures: wrap-around selection step.
pub fn browse_captures(list: &mut CaptureList, backward: bool) -> OpResult {
    let incr: isize = if backward { -1 } else { 1 };
    list.selected = (list.selected + incr).rem_euclid(list.items.len() as isize);
    OpResult::Finished
}

/// Remove selected capture; selection decrements only if above zero.
pub fn remove_capture(list: &mut CaptureList) -> OpResult {
    list.items.remove(list.selected as usize);
    if list.selected > 0 { list.selected -= 1; }
    OpResult::Finished
}

/// Confirm-mode capture deletion (same removal + selection fixup).
pub fn confirm_delete_capture(list: &mut CaptureList) -> OpResult { remove_capture(list) }

pub fn capture_camera_name(capture_name: &str) -> String { format!("Camera_{capture_name}") }

/// Marker operator reuse check: existing camera matches capture pose.
pub fn cam_matches_capture(cam: Option<([f64; 3], [f64; 4])>, capture: &Capture) -> bool {
    match cam {
        None => false,
        Some((loc, quat)) => loc == capture.location && quat == capture.orientation,
    }
}

/// Active-camera-to-capture fixed settings: shift 0, sensor AUTO 36mm.
pub const ACTIVE_CAMERA_SENSOR_WIDTH: f64 = 36.0;
pub const ACTIVE_CAMERA_SENSOR_FIT: &str = "AUTO";

// ---- Gizmos ----

/// Camera-cone gizmo defaults and shape vertices (frame strip + lines
/// from origin), scaled by 1/ui_scale.
pub const CONE_DEFAULT_ASPECT: (f64, f64) = (1.0, 1.0);
pub const CONE_DEFAULT_FOCAL: f64 = 1.0;
pub const CONE_LINE_WIDTH: f64 = 2.0;
pub const CONE_SHADER: &str = "POLYLINE_UNIFORM_COLOR";
/// Aspect used by viewer-pose / landmark gizmos.
pub const GIZMO_ASPECT: (f64, f64) = (1.0 / 3.0, 1.0 / 4.0);

pub fn cone_frame_verts(aspect: (f64, f64), focal: f64, ui_scale: f64) -> [[f64; 3]; 5] {
    let ax = aspect.0 / ui_scale;
    let ay = aspect.1 / ui_scale;
    let f = focal / ui_scale;
    [[-ax, -ay, -f], [ax, -ay, -f], [ax, ay, -f], [-ax, ay, -f], [-ax, -ay, -f]]
}
pub fn cone_lines_verts(aspect: (f64, f64), focal: f64, ui_scale: f64) -> [[f64; 3]; 8] {
    let fr = cone_frame_verts(aspect, focal, ui_scale);
    let o = [0.0, 0.0, 0.0];
    [o, fr[0], o, fr[1], o, fr[2], o, fr[3]]
}

/// Controller gizmo colors: grip gray circles; aim RGB arrows.
pub const GRIP_COLOR: (f64, f64, f64) = (0.422, 0.438, 0.446);
pub const AIM_COLORS: [(f64, f64, f64); 3] =
    [(1.0, 0.2, 0.322), (0.545, 0.863, 0.0), (0.157, 0.565, 1.0)];
pub const VIEWER_POSE_COLOR: (f64, f64, f64) = (0.2, 0.6, 1.0);
pub const LANDMARK_COLOR: (f64, f64, f64) = (0.2, 1.0, 0.6);
/// Controller gizmo scales: grip 0.1, aim 0.5.
pub const GRIP_SCALE: f64 = 0.1;
pub const AIM_SCALE: f64 = 0.5;

/// Gizmo-group polls.
pub fn viewer_pose_poll(show_virtual_camera: bool, running: bool, mirror: bool) -> bool {
    show_virtual_camera && running && !mirror
}
pub fn controller_poses_poll(show_controllers: bool, running: bool, mirror: bool) -> bool {
    show_controllers && running && !mirror
}
pub fn landmarks_poll(show_landmarks: bool) -> bool { show_landmarks }
pub fn captures_gizmo_poll(show_captures: bool) -> bool { show_captures }

/// Landmark gizmo skip rule: scene-camera without camera, or object
/// landmark without object.
pub fn landmark_gizmo_skipped(landmark_type: &str, has_camera: bool, has_object: bool) -> bool {
    (landmark_type == "SCENE_CAMERA" && !has_camera)
        || (landmark_type == "OBJECT" && !has_object)
}

/// Capture gizmo aspect from render settings (auto sensor fit base 1/4).
pub fn compute_aspect(res_x: f64, res_y: f64, pixel_aspect_x: f64, pixel_aspect_y: f64) -> (f64, f64) {
    let render_x = res_x * pixel_aspect_x;
    let render_y = res_y * pixel_aspect_y;
    let aspect_x = if render_x < render_y { render_x / render_y } else { 1.0 };
    let aspect_y = if render_x > render_y { render_y / render_x } else { 1.0 };
    let base = 1.0 / 4.0;
    (aspect_x * base, aspect_y * base)
}

/// Capture gizmo focal: lens / (36*2).
pub fn capture_gizmo_focal(lens_focal: f64) -> f64 { lens_focal / (36.0 * 2.0) }

/// Selection color base (HSV-shifted for inactive captures:
/// saturation +0.2, value -0.5 — applied in HSV space by mathutils
/// Color in the source; the shift amounts are the data here).
pub const SELECTION_COLOR_RGB: (f64, f64, f64) = (0.25, 0.81, 1.0);
pub const INACTIVE_SATURATION_SHIFT: f64 = 0.2;
pub const INACTIVE_VALUE_SHIFT: f64 = -0.5;

pub fn class_def(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}
pub fn operator_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.bl_idname == idname)
}

/// Consistency: registered classes all defined, idnames unique.
pub fn validate() -> Result<(), &'static str> {
    for name in REGISTER_CLASSES {
        if class_def(name).is_none() { return Err("registered class not defined"); }
    }
    for (i, c) in CLASSES.iter().enumerate() {
        if CLASSES[..i].iter().any(|o| o.bl_idname == c.bl_idname) {
            return Err("duplicate bl_idname");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn structure_is_consistent() {
        assert_eq!(validate(), Ok(()));
        assert_eq!(CLASSES.len(), REGISTER_CLASSES.len());
        assert!(operator_by_idname("view3d.vr_landmark_add").is_some());
    }
    #[test]
    fn landmark_list_ops() {
        let mut list = LandmarkList::default();
        landmark_add(&mut list);
        landmark_from_camera(&mut list, "Cam");
        assert_eq!(list.items[1].name, "LM_Cam");
        assert_eq!(list.selected, 1);
        landmark_remove(&mut list);
        assert_eq!(list.items.len(), 1);
        assert_eq!(list.selected, 0);
        landmark_remove(&mut list); // last one is kept
        assert_eq!(list.items.len(), 1);
        assert_eq!(landmark_activate(&mut list, 5, true), OpResult::Cancelled);
        assert_eq!(landmark_activate(&mut list, 0, true), OpResult::Finished);
    }
    #[test]
    fn unique_capture_names() {
        let existing = vec!["Capture_001".to_string(), "Capture_003".to_string(),
            "CaptureX".to_string()];
        assert_eq!(unique_name(&existing, "Capture"), "Capture_002");
        assert_eq!(unique_name(&[], "Capture"), "Capture_001");
    }
    #[test]
    fn viewfinder_stepping_and_cycling() {
        assert_eq!(FOCAL_MAP[get_next_in_map(35.0, FOCAL_MAP, true)], 50.0);
        assert_eq!(FOCAL_MAP[get_next_in_map(300.0, FOCAL_MAP, true)], 300.0);
        assert_eq!(FSTOP_MAP[get_next_in_map(2.0, FSTOP_MAP, false)], 1.7);
        assert_eq!(cycle_mode(ViewfinderMode::Live), Some(ViewfinderMode::Playback));
        assert_eq!(cycle_mode(ViewfinderMode::Confirm), None);
        let live = ["LENS", "DOF", "FOCUS", "APERTURE"];
        // DoF disabled: cycling wraps within LENS..=DOF.
        assert_eq!(cycle_action(&live, "DOF", false, true, false), Some("LENS"));
        assert_eq!(cycle_action(&live, "DOF", false, true, true), Some("FOCUS"));
        assert!(xr_event_match_viewfinder_hand("/user/hand/left", "LEFT"));
        assert!(!xr_event_match_viewfinder_hand("/user/hand/left", "RIGHT"));
    }
    #[test]
    fn capture_browse_wraps_and_remove_fixup() {
        let cap = |n: &str| Capture { name: n.into(), location: [0.0; 3],
            orientation: [0.0; 4], lens_focal: 50.0, dof_enabled: false,
            dof_distance: 0.0, dof_fstop: 2.8 };
        let mut list = CaptureList { items: vec![cap("a"), cap("b")], selected: 1 };
        browse_captures(&mut list, false);
        assert_eq!(list.selected, 0);
        browse_captures(&mut list, true);
        assert_eq!(list.selected, 1);
        remove_capture(&mut list);
        assert_eq!(list.selected, 0);
        assert_eq!(list.items.len(), 1);
    }
    #[test]
    fn gizmo_math() {
        let (ax, ay) = compute_aspect(1920.0, 1080.0, 1.0, 1.0);
        assert_eq!(ax, 0.25);
        assert!((ay - (1080.0 / 1920.0) * 0.25).abs() < 1e-12);
        assert_eq!(capture_gizmo_focal(72.0), 1.0);
        let verts = cone_frame_verts((1.0, 1.0), 1.0, 2.0);
        assert_eq!(verts[0], [-0.5, -0.5, -0.5]);
        assert_eq!(verts[0], verts[4]);
        assert!(landmark_gizmo_skipped("OBJECT", true, false));
        assert!(!landmark_gizmo_skipped("CUSTOM", false, false));
    }
}

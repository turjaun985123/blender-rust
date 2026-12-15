//! VR landmark / location-scouting capture property groups and their
//! update callbacks. Property definitions extracted in full as data;
//! callback logic implemented over stand-in scene/session state.
//! Registering with bpy (`bpy.props`, `bpy.types.Scene` attachment,
//! `load_post` handler) is the named omission.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/properties.py";
pub const ORIGINAL_LINES: u32 = 287;
pub const STATUS: &str = "written-partial: bpy property registration and load_post handler (definitions are data, callbacks over stand-ins)";

pub const IMPORTS: &[(&str, &[&str])] = &[
    ("bpy", &[]),
    ("bpy.types", &["PropertyGroup"]),
    ("bpy.app.handlers", &["persistent"]),
];

/// One `bpy.props.*Property` definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub attr: &'static str,
    pub kind: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub subtype: &'static str,
    pub default_str: &'static str,
    pub default_num: Option<f64>,
    pub min: Option<f64>,
    pub size: Option<u32>,
    pub pointer_type: &'static str,
    pub update: &'static str,
}

const fn prop(attr: &'static str, kind: &'static str, name: &'static str) -> PropDef {
    PropDef { attr, kind, name, description: "", subtype: "", default_str: "",
        default_num: None, min: None, size: None, pointer_type: "", update: "" }
}

/// Enum items of `VRLandmark.type`: (identifier, label, description).
pub const LANDMARK_TYPE_ITEMS: &[(&str, &str, &str)] = &[
    ("SCENE_CAMERA", "Scene Camera",
     "Use scene's currently active camera to define the VR view base location and rotation"),
    ("OBJECT", "Custom Object",
     "Use an existing object to define the VR view base location and rotation"),
    ("CUSTOM", "Custom Pose",
     "Allow a manually defined position and rotation to be used as the VR view base pose"),
];

/// `VRLandmark` (PropertyGroup) fields, in source order, complete.
pub const VR_LANDMARK_PROPS: &[PropDef] = &[
    PropDef { default_str: "Landmark", ..prop("name", "StringProperty", "VR Landmark") },
    PropDef { default_str: "SCENE_CAMERA", update: "vr_landmark_type_update",
        ..prop("type", "EnumProperty", "Type") },
    PropDef { pointer_type: "bpy.types.Object", update: "vr_landmark_base_pose_object_update",
        ..prop("base_pose_object", "PointerProperty", "Object") },
    PropDef { subtype: "TRANSLATION", update: "vr_landmark_base_pose_location_update",
        ..prop("base_pose_location", "FloatVectorProperty", "Base Pose Location") },
    PropDef { subtype: "ANGLE", update: "vr_landmark_base_pose_angle_update",
        ..prop("base_pose_angle", "FloatProperty", "Base Pose Angle") },
    PropDef { description: "Viewer reference scale associated with this landmark",
        default_num: Some(1.0), min: Some(0.000001), update: "vr_landmark_base_scale_update",
        ..prop("base_scale", "FloatProperty", "Base Scale") },
];

/// `VRCapture` (PropertyGroup) fields, in source order, complete.
/// Kept in sync with the internal XrLocationScoutingCapture struct.
pub const VR_CAPTURE_PROPS: &[PropDef] = &[
    PropDef { default_str: "Capture", ..prop("name", "StringProperty", "VR Capture") },
    PropDef { subtype: "TRANSLATION", ..prop("location", "FloatVectorProperty", "Capture Location") },
    PropDef { subtype: "QUATERNION", size: Some(4),
        ..prop("orientation", "FloatVectorProperty", "Capture Orientation") },
    prop("lens_focal", "FloatProperty", "Capture Focal Length"),
    prop("dof_enabled", "BoolProperty", "Capture DoF Enabled"),
    prop("dof_distance", "FloatProperty", "Capture DoF Focus Distance"),
    prop("dof_fstop", "FloatProperty", "Capture DoF Aperture F-Stop"),
];

/// `classes` tuple, in registration order.
pub const CLASSES: &[&str] = &["VRLandmark", "VRCapture"];

/// Properties attached to bpy types in `register`, in order:
/// (owner type, attribute, kind, name, collection element type, update).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttachedProp {
    pub owner: &'static str,
    pub attr: &'static str,
    pub kind: &'static str,
    pub name: &'static str,
    pub element_type: &'static str,
    pub update: &'static str,
}

pub const ATTACHED_PROPS: &[AttachedProp] = &[
    AttachedProp { owner: "Scene", attr: "vr_landmarks", kind: "CollectionProperty",
        name: "Landmark", element_type: "VRLandmark", update: "" },
    AttachedProp { owner: "Scene", attr: "vr_landmarks_selected", kind: "IntProperty",
        name: "Selected Landmark", element_type: "", update: "" },
    AttachedProp { owner: "Scene", attr: "vr_landmarks_active", kind: "IntProperty",
        name: "", element_type: "", update: "vr_landmark_active_update" },
    AttachedProp { owner: "Scene", attr: "vr_captures", kind: "CollectionProperty",
        name: "Location Scouting Captures", element_type: "VRCapture", update: "" },
    AttachedProp { owner: "Scene", attr: "vr_captures_selected", kind: "IntProperty",
        name: "Selected Capture", element_type: "", update: "" },
    AttachedProp { owner: "WindowManager", attr: "vr_capture_review_running",
        kind: "BoolProperty", name: "Capture Review Modal Operator Running",
        element_type: "", update: "" },
];

/// Default of `WindowManager.vr_capture_review_running`.
pub const CAPTURE_REVIEW_RUNNING_DEFAULT: bool = false;
/// `vr_ensure_default_landmark` is appended to `bpy.app.handlers.load_post`
/// (and decorated `@persistent`); removed again on unregister.
pub const LOAD_POST_HANDLER: &str = "vr_ensure_default_landmark";

// ---- Stand-in state and callback logic ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandmarkType { SceneCamera, Object, Custom }

impl LandmarkType {
    pub fn identifier(self) -> &'static str {
        match self {
            LandmarkType::SceneCamera => "SCENE_CAMERA",
            LandmarkType::Object => "OBJECT",
            LandmarkType::Custom => "CUSTOM",
        }
    }
    pub fn from_identifier(s: &str) -> Option<Self> {
        LANDMARK_TYPE_ITEMS.iter().position(|(id, _, _)| *id == s)
            .map(|i| [LandmarkType::SceneCamera, LandmarkType::Object, LandmarkType::Custom][i])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VrLandmark {
    pub name: String,
    pub landmark_type: LandmarkType,
    /// Object name stand-in for the PointerProperty.
    pub base_pose_object: Option<String>,
    pub base_pose_location: [f64; 3],
    pub base_pose_angle: f64,
    pub base_scale: f64,
}

impl Default for VrLandmark {
    fn default() -> Self {
        VrLandmark { name: "Landmark".into(), landmark_type: LandmarkType::SceneCamera,
            base_pose_object: None, base_pose_location: [0.0; 3],
            base_pose_angle: 0.0, base_scale: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VrCapture {
    pub name: String,
    pub location: [f64; 3],
    pub orientation: [f64; 4],
    pub lens_focal: f64,
    pub dof_enabled: bool,
    pub dof_distance: f64,
    pub dof_fstop: f64,
}

impl Default for VrCapture {
    fn default() -> Self {
        VrCapture { name: "Capture".into(), location: [0.0; 3], orientation: [0.0; 4],
            lens_focal: 0.0, dof_enabled: false, dof_distance: 0.0, dof_fstop: 0.0 }
    }
}

/// Stand-in for `context.window_manager.xr_session_settings`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionSettings {
    pub base_pose_type: Option<LandmarkType>,
    pub base_pose_object: Option<String>,
    pub base_pose_location: [f64; 3],
    pub base_pose_angle: f64,
    pub base_scale: f64,
}

/// Stand-in scene: landmark/capture collections plus selected/active indices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneState {
    pub landmarks: Vec<VrLandmark>,
    pub landmarks_selected: usize,
    pub landmarks_active: usize,
    pub captures: Vec<VrCapture>,
    pub captures_selected: usize,
}

impl SceneState {
    /// `VRLandmark.get_selected_landmark`
    pub fn selected_landmark(&self) -> Option<&VrLandmark> {
        if self.landmarks.is_empty() { None } else { self.landmarks.get(self.landmarks_selected) }
    }
    /// `VRLandmark.get_active_landmark`
    pub fn active_landmark(&self) -> Option<&VrLandmark> {
        if self.landmarks.is_empty() { None } else { self.landmarks.get(self.landmarks_active) }
    }
    /// `VRCapture.get_selected_capture`
    pub fn selected_capture(&self) -> Option<&VrCapture> {
        if self.captures.is_empty() { None } else { self.captures.get(self.captures_selected) }
    }
}

/// `vr_ensure_default_landmark` (load_post): ensure a default landmark
/// (scene camera by default) exists.
pub fn ensure_default_landmark(scene: &mut SceneState) {
    if scene.landmarks.is_empty() {
        scene.landmarks.push(VrLandmark::default());
        scene.landmarks[0].landmark_type = LandmarkType::SceneCamera;
    }
}

// The five `vr_landmark_active_*_update` callbacks copy one field from
// the active landmark into the session settings.
pub fn active_type_update(scene: &SceneState, s: &mut SessionSettings) {
    if let Some(lm) = scene.active_landmark() { s.base_pose_type = Some(lm.landmark_type); }
}
pub fn active_base_pose_object_update(scene: &SceneState, s: &mut SessionSettings) {
    if let Some(lm) = scene.active_landmark() { s.base_pose_object = lm.base_pose_object.clone(); }
}
pub fn active_base_pose_location_update(scene: &SceneState, s: &mut SessionSettings) {
    if let Some(lm) = scene.active_landmark() { s.base_pose_location = lm.base_pose_location; }
}
pub fn active_base_pose_angle_update(scene: &SceneState, s: &mut SessionSettings) {
    if let Some(lm) = scene.active_landmark() { s.base_pose_angle = lm.base_pose_angle; }
}
pub fn active_base_scale_update(scene: &SceneState, s: &mut SessionSettings) {
    if let Some(lm) = scene.active_landmark() { s.base_scale = lm.base_scale; }
}

/// The selected-landmark callbacks only propagate to the session when
/// the changed (selected) landmark is the active one. Returns whether
/// propagation happened. `vr_landmark_type_update` additionally forces
/// base_scale to 1.0 for scene-camera landmarks (no non-trivial scale).
fn selected_is_active(scene: &SceneState) -> bool {
    !scene.landmarks.is_empty() && scene.landmarks_selected == scene.landmarks_active
}

pub fn landmark_type_update(scene: &mut SceneState, s: &mut SessionSettings) -> bool {
    if let Some(sel) = scene.landmarks.get_mut(scene.landmarks_selected) {
        if sel.landmark_type == LandmarkType::SceneCamera { sel.base_scale = 1.0; }
    }
    if selected_is_active(scene) { active_type_update(scene, s); true } else { false }
}
pub fn landmark_base_pose_object_update(scene: &SceneState, s: &mut SessionSettings) -> bool {
    if selected_is_active(scene) { active_base_pose_object_update(scene, s); true } else { false }
}
pub fn landmark_base_pose_location_update(scene: &SceneState, s: &mut SessionSettings) -> bool {
    if selected_is_active(scene) { active_base_pose_location_update(scene, s); true } else { false }
}
pub fn landmark_base_pose_angle_update(scene: &SceneState, s: &mut SessionSettings) -> bool {
    if selected_is_active(scene) { active_base_pose_angle_update(scene, s); true } else { false }
}
pub fn landmark_base_scale_update(scene: &SceneState, s: &mut SessionSettings) -> bool {
    if selected_is_active(scene) { active_base_scale_update(scene, s); true } else { false }
}

/// `vr_landmark_active_update`: push all five fields, then reset the
/// session to the base pose if a session is running. Returns whether
/// the reset was requested.
pub fn landmark_active_update(scene: &SceneState, s: &mut SessionSettings, session_running: bool) -> bool {
    active_type_update(scene, s);
    active_base_pose_object_update(scene, s);
    active_base_pose_location_update(scene, s);
    active_base_pose_angle_update(scene, s);
    active_base_scale_update(scene, s);
    session_running
}

/// Update-callback name -> handler dispatch table (source order).
pub const UPDATE_CALLBACKS: &[&str] = &[
    "vr_landmark_active_type_update",
    "vr_landmark_active_base_pose_object_update",
    "vr_landmark_active_base_pose_location_update",
    "vr_landmark_active_base_pose_angle_update",
    "vr_landmark_active_base_scale_update",
    "vr_landmark_type_update",
    "vr_landmark_base_pose_object_update",
    "vr_landmark_base_pose_location_update",
    "vr_landmark_base_pose_angle_update",
    "vr_landmark_base_scale_update",
    "vr_landmark_active_update",
];

#[cfg(test)]
mod tests {
    use super::*;
    fn scene_two() -> SceneState {
        let mut sc = SceneState::default();
        ensure_default_landmark(&mut sc);
        sc.landmarks.push(VrLandmark { landmark_type: LandmarkType::Custom,
            base_pose_location: [1.0, 2.0, 3.0], base_scale: 2.5, ..Default::default() });
        sc
    }
    #[test]
    fn default_landmark_ensured_once() {
        let mut sc = SceneState::default();
        ensure_default_landmark(&mut sc);
        ensure_default_landmark(&mut sc);
        assert_eq!(sc.landmarks.len(), 1);
        assert_eq!(sc.landmarks[0].landmark_type, LandmarkType::SceneCamera);
    }
    #[test]
    fn selected_not_active_does_not_propagate() {
        let mut sc = scene_two();
        sc.landmarks_selected = 1; sc.landmarks_active = 0;
        let mut s = SessionSettings::default();
        assert!(!landmark_base_scale_update(&sc, &mut s));
        assert_eq!(s.base_scale, 0.0);
        sc.landmarks_active = 1;
        assert!(landmark_base_scale_update(&sc, &mut s));
        assert_eq!(s.base_scale, 2.5);
    }
    #[test]
    fn scene_camera_forces_unit_scale() {
        let mut sc = scene_two();
        sc.landmarks[0].base_scale = 4.0;
        sc.landmarks_selected = 0; sc.landmarks_active = 0;
        let mut s = SessionSettings::default();
        assert!(landmark_type_update(&mut sc, &mut s));
        assert_eq!(sc.landmarks[0].base_scale, 1.0);
        assert_eq!(s.base_pose_type, Some(LandmarkType::SceneCamera));
    }
    #[test]
    fn active_update_pushes_all_and_resets_when_running() {
        let mut sc = scene_two();
        sc.landmarks_active = 1;
        let mut s = SessionSettings::default();
        assert!(landmark_active_update(&sc, &mut s, true));
        assert_eq!(s.base_pose_location, [1.0, 2.0, 3.0]);
        assert_eq!(s.base_pose_type, Some(LandmarkType::Custom));
        assert!(!landmark_active_update(&sc, &mut s, false));
    }
    #[test]
    fn prop_tables_complete() {
        assert_eq!(VR_LANDMARK_PROPS.len(), 6);
        assert_eq!(VR_CAPTURE_PROPS.len(), 7);
        assert_eq!(ATTACHED_PROPS.len(), 6);
        assert_eq!(LandmarkType::from_identifier("OBJECT"), Some(LandmarkType::Object));
    }
}

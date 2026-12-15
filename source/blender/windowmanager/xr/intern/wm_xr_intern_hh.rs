//! Rust equivalent of the internal XR declarations: session state,
//! viewfinder state, controllers, actions and draw data.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/xr/intern/wm_xr_intern.hh";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written";

pub const XR_SESSION_USE_POSITION_TRACKING: i32 = 1 << 0;
pub const XR_SESSION_USE_ABSOLUTE_TRACKING: i32 = 1 << 1;
pub const XR_BASE_POSE_SCENE_CAMERA: i8 = 0;
pub const XR_BASE_POSE_OBJECT: i8 = 1;
pub const XR_BASE_POSE_CUSTOM: i8 = 2;
pub const XR_CONTROLLER_DRAW_DARK: i8 = 0;
pub const XR_CONTROLLER_DRAW_LIGHT: i8 = 1;
pub const XR_CONTROLLER_DRAW_DARK_RAY: i8 = 2;
pub const XR_CONTROLLER_DRAW_LIGHT_RAY: i8 = 3;
pub const XR_BOOLEAN_INPUT: i8 = 1;
pub const XR_FLOAT_INPUT: i8 = 2;
pub const XR_VECTOR2F_INPUT: i8 = 3;
pub const XR_POSE_INPUT: i8 = 4;
pub const XR_VIBRATION_OUTPUT: i8 = 100;
pub const XR_OP_PRESS: i16 = 0;
pub const XR_OP_RELEASE: i16 = 1;
pub const XR_OP_MODAL: i16 = 2;
pub const XR_ACTION_BIMANUAL: i16 = 1 << 0;
pub const XR_HAPTIC_MATCHUSERPATHS: i16 = 1 << 0;
pub const XR_HAPTIC_PRESS: i16 = 1 << 1;
pub const XR_HAPTIC_RELEASE: i16 = 1 << 2;
pub const XR_HAPTIC_REPEAT: i16 = 1 << 3;
pub const XR_AXIS0_POS: i16 = 1 << 0;
pub const XR_AXIS0_NEG: i16 = 1 << 1;
pub const XR_AXIS1_POS: i16 = 1 << 2;
pub const XR_AXIS1_NEG: i16 = 1 << 3;
pub const XR_POSE_GRIP: i16 = 1 << 0;
pub const XR_POSE_AIM: i16 = 1 << 1;
pub const XR_VIEWFINDER_HAND_LEFT: i32 = 0;
pub const XR_VIEWFINDER_HAND_RIGHT: i32 = 1;
pub const XR_VIEWFINDER_MODE_LIVE: i32 = 0;
pub const XR_VIEWFINDER_MODE_PLAYBACK: i32 = 1;
pub const XR_VIEWFINDER_MODE_CONFIRM: i32 = 2;
pub const XR_MAX_USER_PATH_LENGTH: usize = 64;
pub const XR_MAX_COMPONENT_PATH_LENGTH: usize = 192;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrPose {
    pub position: [f32; 3],
    pub orientation_quat: [f32; 4], // w, x, y, z
}
impl Default for XrPose {
    fn default() -> Self {
        Self { position: [0.0; 3], orientation_quat: [1.0, 0.0, 0.0, 0.0] }
    }
}
impl XrPose {
    pub fn new(position: [f32; 3], orientation_quat: [f32; 4]) -> Self {
        Self { position, orientation_quat }
    }
}

#[derive(Clone, Debug)]
pub struct XrSessionSettings {
    pub base_scale: f32,
    pub base_pose_type: i8,
    pub base_pose_object: Option<u64>,
    pub base_pose_location: [f32; 3],
    pub base_pose_angle: f32,
    pub draw_flags: i8,
    pub controller_draw_style: i8,
    pub viewfinder_enabled: bool,
    pub viewfinder_crosshair_enabled: bool,
    pub viewfinder_hand: i8,
    pub viewfinder_scale: f32,
    pub viewfinder_passepartout_overscan: f32,
    pub viewfinder_passepartout_opacity: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub flag: i32,
    pub object_type_exclude_viewport: i32,
    pub object_type_exclude_select: i32,
    pub fly_speed: f32,
    pub view_scale: f32,
}
impl Default for XrSessionSettings {
    fn default() -> Self {
        Self { base_scale: 0.0, base_pose_type: XR_BASE_POSE_SCENE_CAMERA,
               base_pose_object: None, base_pose_location: [0.0; 3],
               base_pose_angle: 0.0, draw_flags: 0, controller_draw_style: 0,
               viewfinder_enabled: false, viewfinder_crosshair_enabled: false,
               viewfinder_hand: 0, viewfinder_scale: 1.0,
               viewfinder_passepartout_overscan: 0.5,
               viewfinder_passepartout_opacity: 0.5,
               clip_start: 0.0, clip_end: 0.0, flag: 0,
               object_type_exclude_viewport: 0, object_type_exclude_select: 0,
               fly_speed: 0.0, view_scale: 1.0 }
    }
}

pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

#[derive(Clone, Debug)]
pub struct WmXrViewfinderState {
    pub capture_position: [f32; 3],
    pub capture_orientation_quat: [f32; 4],
    pub has_offscreen: bool,
    pub has_viewport: bool,
    pub has_backside_logo_texture: bool,
    pub render_cam_data_id: Option<u64>,
    pub smoothing_delta_t: f64,
    pub last_flash_trigger_time: f64,
    pub last_focus_hit_time: f64,
    pub last_focus_hit_success: bool,
    pub capture_dof_enabled: bool,
    pub capture_lens_focal: f32,
    pub capture_dof_distance: f32,
    pub capture_dof_fstop: f32,
    pub playback_show_active_capture_in_space_enabled: bool,
    pub active_mode: i32,
    pub active_action_live: i32,
    pub active_action_playback: i32,
    pub active_action_confirm: i32,
}
impl WmXrViewfinderState {
    pub const VIEW_RESOLUTION: i32 = 800;
    pub const ACCENT_COLOR: [f32; 4] = [0.26, 0.26, 0.26, 0.2];
    pub const XR_UI_UNIT_FAC: f32 = 0.05;
}
impl Default for WmXrViewfinderState {
    fn default() -> Self {
        Self { capture_position: [0.0; 3],
               capture_orientation_quat: [1.0, 0.0, 0.0, 0.0],
               has_offscreen: false, has_viewport: false,
               has_backside_logo_texture: false, render_cam_data_id: None,
               smoothing_delta_t: 0.0, last_flash_trigger_time: 0.0,
               last_focus_hit_time: 0.0, last_focus_hit_success: false,
               capture_dof_enabled: false, capture_lens_focal: 50.0,
               capture_dof_distance: 0.0, capture_dof_fstop: 0.0,
               playback_show_active_capture_in_space_enabled: false,
               active_mode: XR_VIEWFINDER_MODE_LIVE,
               active_action_live: 0, active_action_playback: 0,
               active_action_confirm: 0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmXrController {
    pub subaction_path: String,
    pub grip_active: bool,
    pub grip_pose: XrPose,
    pub grip_mat: Mat4,
    pub grip_mat_base: Mat4,
    pub aim_active: bool,
    pub aim_pose: XrPose,
    pub aim_mat: Mat4,
    pub aim_mat_base: Mat4,
    pub has_model: bool,
}

#[derive(Clone, Debug)]
pub struct WmXrSessionState {
    pub is_started: bool,
    pub viewer_pose: XrPose,
    pub viewer_viewmat: Mat4,
    pub viewer_mat_base: Mat4,
    pub focal_len: f32,
    pub viewfinder: WmXrViewfinderState,
    pub prev_base_pose_type: i8,
    pub prev_base_pose_object: Option<u64>,
    pub prev_settings_flag: i32,
    pub prev_view_scale_setting: f32,
    pub prev_base_pose: XrPose,
    pub prev_base_scale: f32,
    pub prev_local_pose: XrPose,
    pub prev_eye_position_ofs: [f32; 3],
    pub force_reset_to_base_pose: bool,
    pub is_view_data_set: bool,
    pub swap_hands: bool,
    pub nav_pose: XrPose,
    pub nav_scale: f32,
    pub viewer_scale: f32,
    pub nav_pose_last_actions_sync: XrPose,
    pub viewer_scale_last_actions_sync: f32,
    pub is_navigation_dirty: bool,
    pub controllers: Vec<WmXrController>,
    pub active_action_set: Option<String>,
    pub active_action_set_next: String,
    pub vignette_aperture: f32,
    pub vignette_last_update_time: f64,
}
impl Default for WmXrSessionState {
    fn default() -> Self {
        Self { is_started: false, viewer_pose: XrPose::default(),
               viewer_viewmat: MAT4_IDENTITY, viewer_mat_base: MAT4_IDENTITY,
               focal_len: 0.0, viewfinder: WmXrViewfinderState::default(),
               prev_base_pose_type: 0, prev_base_pose_object: None,
               prev_settings_flag: 0, prev_view_scale_setting: 0.0,
               prev_base_pose: XrPose::default(), prev_base_scale: 0.0,
               prev_local_pose: XrPose::default(),
               prev_eye_position_ofs: [0.0; 3],
               force_reset_to_base_pose: false, is_view_data_set: false,
               swap_hands: false, nav_pose: XrPose::default(), nav_scale: 1.0,
               viewer_scale: 1.0, nav_pose_last_actions_sync: XrPose::default(),
               viewer_scale_last_actions_sync: 1.0, is_navigation_dirty: false,
               controllers: Vec::new(), active_action_set: None,
               active_action_set_next: String::new(), vignette_aperture: 1.0,
               vignette_last_update_time: 0.0 }
    }
}

pub type WmXrSessionExitFn = fn(&WmXrData);

#[derive(Clone, Debug, Default)]
pub struct WmXrRuntimeData {
    pub has_ghost_context: bool,
    pub has_b_context: bool,
    pub has_offscreen_area: bool,
    pub session_state: WmXrSessionState,
    pub exit_fn: Option<WmXrSessionExitFn>,
    pub actionmap_names: Vec<String>,
    pub actactionmap: i16,
    pub selactionmap: i16,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrData {
    pub runtime: Option<Box<WmXrRuntimeData>>,
    pub session_settings: XrSessionSettings,
}
impl WmXrData {
    pub fn session_state(&self) -> Option<&WmXrSessionState> {
        self.runtime.as_ref().map(|r| &r.session_state)
    }
    pub fn session_state_mut(&mut self) -> Option<&mut WmXrSessionState> {
        self.runtime.as_mut().map(|r| &mut r.session_state)
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmXrViewportPair {
    pub has_offscreen: bool,
    pub has_viewport: bool,
    pub size: [i32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct WmXrSurfaceData {
    pub viewports: Vec<WmXrViewportPair>,
    pub has_controller_art: bool,
    pub has_controller_draw_handle: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrDrawData {
    pub has_xr_data: bool,
    pub has_surface_data: bool,
    pub base_pose: XrPose,
    pub base_scale: f32,
    pub eye_position_ofs: [f32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub enum XrActionStates {
    Boolean(Vec<bool>),
    Float(Vec<f32>),
    Vector2f(Vec<[f32; 2]>),
    Pose(Vec<XrPose>),
    Vibration,
}
impl XrActionStates {
    pub fn zeroed(action_type: i8, count: usize) -> Self {
        match action_type {
            XR_BOOLEAN_INPUT => Self::Boolean(vec![false; count]),
            XR_FLOAT_INPUT => Self::Float(vec![0.0; count]),
            XR_VECTOR2F_INPUT => Self::Vector2f(vec![[0.0; 2]; count]),
            XR_POSE_INPUT => Self::Pose(vec![XrPose::default(); count]),
            _ => Self::Vibration,
        }
    }
}

#[derive(Clone, Debug)]
pub struct WmXrAction {
    pub name: String,
    pub action_type: i8,
    pub subaction_paths: Vec<String>,
    pub states: XrActionStates,
    pub states_prev: XrActionStates,
    pub float_thresholds: Vec<f32>,
    pub axis_flags: Vec<i16>,
    pub active_modal_path: Option<String>,
    pub operator_idname: Option<String>,
    pub has_op_properties: bool,
    pub haptic_name: Option<String>,
    pub haptic_duration: i64,
    pub haptic_frequency: f32,
    pub haptic_amplitude: f32,
    pub op_flag: i16,
    pub action_flag: i16,
    pub haptic_flag: i16,
}
impl WmXrAction {
    pub fn count_subaction_paths(&self) -> usize { self.subaction_paths.len() }
    pub fn is_float_action(&self) -> bool {
        matches!(self.action_type, XR_FLOAT_INPUT | XR_VECTOR2F_INPUT)
    }
    pub fn is_button_action(&self) -> bool {
        self.is_float_action() || self.action_type == XR_BOOLEAN_INPUT
    }
}

#[derive(Clone, Debug)]
pub struct WmXrHapticAction {
    pub action_name: String,
    pub subaction_path: String,
    pub time_start: i64,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrActionSet {
    pub name: String,
    pub controller_grip_action: Option<String>,
    pub controller_aim_action: Option<String>,
    pub active_modal_actions: Vec<String>,
    pub active_haptic_actions: Vec<WmXrHapticAction>,
}

/// Function signatures declared by the header, as a trait a runtime
/// implementation provides. Default bodies are inert stand-ins.
pub trait WmXrIntern {
    fn wm_xr_session_data_free(&mut self, state: &mut WmXrSessionState) {
        state.controllers.clear();
        state.viewfinder.has_offscreen = false;
        state.viewfinder.has_viewport = false;
        state.viewfinder.render_cam_data_id = None;
    }
    fn wm_xr_pose_to_mat(&self, pose: &XrPose) -> Mat4 {
        let [w, x, y, z] = pose.orientation_quat;
        let mut m = MAT4_IDENTITY;
        m[0] = [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z),
                2.0 * (x * z - w * y), 0.0];
        m[1] = [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z + w * x), 0.0];
        m[2] = [2.0 * (x * z + w * y), 2.0 * (y * z - w * x),
                1.0 - 2.0 * (x * x + y * y), 0.0];
        m[3] = [pose.position[0], pose.position[1], pose.position[2], 1.0];
        m
    }
    fn wm_xr_passthrough_enabled(&self, draw_flags: i8) -> bool {
        draw_flags & PASSTHROUGH_DRAW_FLAG != 0
    }
}

/// V3D_OFSDRAW_XR_SHOW_PASSTHROUGH stand-in bit.
pub const PASSTHROUGH_DRAW_FLAG: i8 = 1 << 6;

#[cfg(test)]
mod tests {
    use super::*;
    struct Runtime;
    impl WmXrIntern for Runtime {}
    #[test]
    fn defaults_and_constants() {
        assert_eq!(XR_VIBRATION_OUTPUT, 100);
        assert_eq!(WmXrViewfinderState::VIEW_RESOLUTION, 800);
        let state = WmXrSessionState::default();
        assert_eq!(state.nav_scale, 1.0);
        assert_eq!(state.vignette_aperture, 1.0);
        let settings = XrSessionSettings::default();
        assert_eq!(settings.view_scale, 1.0);
        assert_eq!(settings.viewfinder_scale, 1.0);
    }
    #[test]
    fn pose_matrix_and_states() {
        let runtime = Runtime;
        let m = runtime.wm_xr_pose_to_mat(&XrPose::new([1.0, 2.0, 3.0],
                                                       [1.0, 0.0, 0.0, 0.0]));
        assert_eq!(m[3], [1.0, 2.0, 3.0, 1.0]);
        assert_eq!(m[0][0], 1.0);
        assert!(matches!(XrActionStates::zeroed(XR_FLOAT_INPUT, 2),
                         XrActionStates::Float(v) if v.len() == 2));
        assert!(matches!(XrActionStates::zeroed(XR_VIBRATION_OUTPUT, 2),
                         XrActionStates::Vibration));
        assert!(runtime.wm_xr_passthrough_enabled(PASSTHROUGH_DRAW_FLAG));
        assert!(!runtime.wm_xr_passthrough_enabled(0));
    }
}

// Rust equivalent of the XR session: lifecycle, base pose, draw
// data, state queries, vignette, action interpretation/dispatch,
// controller data and the session surface.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/xr/intern/wm_xr_session.cc";
pub const ORIGINAL_LINES: u32 = 1940;
pub const STATUS: &str =
    "written-partial: GHOST/OpenXR session, GPU surface buffers and depsgraph modelled as state; action interpretation and state maths implemented";

pub const XR_SESSION_USE_POSITION_TRACKING: i32 = 1 << 0;
pub const XR_SESSION_USE_ABSOLUTE_TRACKING: i32 = 1 << 1;
pub const XR_BASE_POSE_SCENE_CAMERA: i8 = 0;
pub const XR_BASE_POSE_OBJECT: i8 = 1;
pub const XR_BASE_POSE_CUSTOM: i8 = 2;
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
pub const KM_NOTHING: i16 = 0;
pub const KM_PRESS: i16 = 1;
pub const KM_RELEASE: i16 = 2;

pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

pub fn mul_m4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn quat_to_mat4(quat: [f32; 4]) -> Mat4 {
    let [w, x, y, z] = quat;
    let mut m = MAT4_IDENTITY;
    m[0] = [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z),
            2.0 * (x * z - w * y), 0.0];
    m[1] = [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z + w * x), 0.0];
    m[2] = [2.0 * (x * z + w * y), 2.0 * (y * z - w * x),
            1.0 - 2.0 * (x * x + y * y), 0.0];
    m
}
fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
     a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
     a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
     a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0]]
}
fn axis_angle_quat(axis: u8, angle: f32) -> [f32; 4] {
    let (s, c) = (angle / 2.0).sin_cos();
    match axis {
        b'X' => [c, s, 0.0, 0.0],
        b'Y' => [c, 0.0, s, 0.0],
        _ => [c, 0.0, 0.0, s],
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrPose {
    pub position: [f32; 3],
    pub orientation_quat: [f32; 4],
    pub is_active: bool,
}
impl Default for XrPose {
    fn default() -> Self {
        Self { position: [0.0; 3], orientation_quat: [1.0, 0.0, 0.0, 0.0],
               is_active: false }
    }
}
impl XrPose {
    pub fn to_mat(&self) -> Mat4 {
        let mut m = quat_to_mat4(self.orientation_quat);
        m[3] = [self.position[0], self.position[1], self.position[2], 1.0];
        m
    }
    pub fn to_scale_mat(&self, scale: f32) -> Mat4 {
        let mut m = self.to_mat();
        for axis in 0..3 {
            for row in 0..3 { m[axis][row] *= scale; }
        }
        m
    }
    pub fn to_imat(&self) -> Mat4 {
        let q = self.orientation_quat;
        let inverse = XrPose {
            position: [0.0; 3],
            orientation_quat: [q[0], -q[1], -q[2], -q[3]],
            is_active: self.is_active };
        let mut m = inverse.to_mat();
        for row in 0..3 {
            m[3][row] = -(m[0][row] * self.position[0]
                + m[1][row] * self.position[1]
                + m[2][row] * self.position[2]);
        }
        m
    }
    pub fn to_scale_imat(&self, scale: f32) -> Mat4 {
        let mut m = self.to_imat();
        // Inverse scale applies to the basis; translation already
        // accounts for position in rotated space.
        for axis in 0..3 {
            for row in 0..3 { m[axis][row] /= scale; }
        }
        m
    }
    pub fn from_mat(m: &Mat4) -> Self {
        let trace = m[0][0] + m[1][1] + m[2][2];
        let quat = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            [s / 4.0, (m[1][2] - m[2][1]) / s,
             (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s]
        } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
            let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
            [(m[1][2] - m[2][1]) / s, s / 4.0,
             (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s]
        } else if m[1][1] > m[2][2] {
            let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
            [(m[2][0] - m[0][2]) / s, (m[1][0] + m[0][1]) / s,
             s / 4.0, (m[2][1] + m[1][2]) / s]
        } else {
            let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
            [(m[0][1] - m[1][0]) / s, (m[2][0] + m[0][2]) / s,
             (m[2][1] + m[1][2]) / s, s / 4.0]
        };
        Self { position: [m[3][0], m[3][1], m[3][2]],
               orientation_quat: quat, is_active: true }
    }
}

#[derive(Clone, Debug)]
pub struct XrSessionSettings {
    pub base_scale: f32,
    pub base_pose_type: i8,
    pub base_pose_object: Option<u64>,
    pub base_pose_object_pose: Option<XrPose>,
    pub base_pose_location: [f32; 3],
    pub base_pose_angle: f32,
    pub draw_flags: i8,
    pub controller_draw_style: i8,
    pub viewfinder_enabled: bool,
    pub clip_start: f32,
    pub clip_end: f32,
    pub flag: i32,
    pub object_type_exclude_viewport: i32,
    pub object_type_exclude_select: i32,
    pub fly_speed: f32,
    pub view_scale: f32,
    pub scene_unit_scale: f32,
    pub scene_camera_pose: Option<XrPose>,
}
impl Default for XrSessionSettings {
    fn default() -> Self {
        Self { base_scale: 0.0, base_pose_type: XR_BASE_POSE_SCENE_CAMERA,
               base_pose_object: None, base_pose_object_pose: None,
               base_pose_location: [0.0; 3], base_pose_angle: 0.0,
               draw_flags: 0, controller_draw_style: 0,
               viewfinder_enabled: false, clip_start: 0.0, clip_end: 0.0,
               flag: 0, object_type_exclude_viewport: 0,
               object_type_exclude_select: 0, fly_speed: 0.0,
               view_scale: 1.0, scene_unit_scale: 1.0,
               scene_camera_pose: None }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmXrViewfinderState {
    pub capture_position: [f32; 3],
    pub capture_orientation_quat: [f32; 4],
    pub has_offscreen: bool,
    pub has_viewport: bool,
    pub render_cam_data_id: Option<u64>,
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
    pub smoothing_delta_t: f64,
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
               focal_len: 0.0, viewfinder: WmXrViewfinderState {
                   capture_orientation_quat: [1.0, 0.0, 0.0, 0.0],
                   capture_lens_focal: 50.0, ..Default::default() },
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
    pub root_window_id: Option<u64>,
    pub session_state: WmXrSessionState,
    pub exit_fn: Option<WmXrSessionExitFn>,
    pub action_sets: Vec<WmXrActionSet>,
    pub runtime_name: String,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrData {
    pub runtime: Option<Box<WmXrRuntimeData>>,
    pub session_settings: XrSessionSettings,
}
impl WmXrData {
    pub fn state(&self) -> Option<&WmXrSessionState> {
        self.runtime.as_ref().map(|r| &r.session_state)
    }
    pub fn state_mut(&mut self) -> Option<&mut WmXrSessionState> {
        self.runtime.as_mut().map(|r| &mut r.session_state)
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmWindowManager {
    pub xr: WmXrData,
    pub window_ids: Vec<u64>,
    pub surface: Option<XrSurface>,
    pub depsgraph_evaluations: u32,
}

// --- Lifecycle ------------------------------------------------------

pub fn wm_xr_session_data_free(state: &mut WmXrSessionState) {
    state.controllers.clear();
    state.viewfinder.render_cam_data_id = None;
    state.viewfinder.has_offscreen = false;
    state.viewfinder.has_viewport = false;
}

pub fn wm_xr_session_create_cb(xr: &mut WmXrData, current_time: f64) {
    if xr.session_settings.base_scale < f32::EPSILON {
        xr.session_settings.base_scale = 1.0;
    }
    let base_scale = xr.session_settings.base_scale;
    if let Some(state) = xr.state_mut() {
        state.prev_base_scale = base_scale;
        state.vignette_aperture = 1.0;
        state.vignette_last_update_time = current_time;
    }
}

pub fn wm_xr_session_exit_cb(xr: &mut WmXrData) {
    if let Some(state) = xr.state_mut() {
        state.is_started = false;
    }
    if let Some(runtime) = &xr.runtime {
        if let Some(exit) = runtime.exit_fn {
            exit(xr);
        }
    }
}

pub fn wm_xr_session_toggle(
    wm: &mut WmWindowManager, exit_fn: Option<WmXrSessionExitFn>,
    current_time: f64,
) {
    let started = wm.xr.state().map_or(false, |s| s.is_started);
    if started {
        if let Some(state) = wm.xr.state_mut() { state.is_started = false; }
        wm.surface = None;
    } else if wm.xr.runtime.is_some() {
        wm_xr_session_create_cb(&mut wm.xr, current_time);
        if let Some(runtime) = &mut wm.xr.runtime {
            runtime.session_state.is_started = true;
            runtime.exit_fn = exit_fn;
        }
        wm.surface = Some(wm_xr_session_surface_create());
    }
}

pub fn wm_xr_session_exists(xr: &WmXrData) -> bool {
    xr.state().map_or(false, |s| s.is_started)
}
pub fn wm_xr_session_base_pose_reset(xr: &mut WmXrData) {
    if let Some(state) = xr.state_mut() {
        state.force_reset_to_base_pose = true;
    }
}
pub fn wm_xr_session_is_ready(xr: &WmXrData) -> bool {
    xr.runtime.as_ref().map_or(false, |r| {
        r.has_ghost_context && r.session_state.is_started
    })
}
pub fn wm_xr_session_runtime_name_get(xr: &WmXrData) -> String {
    if wm_xr_session_exists(xr) {
        xr.runtime.as_ref().map_or(String::new(), |r| r.runtime_name.clone())
    } else {
        String::new()
    }
}

// --- Base pose and draw data ----------------------------------------

pub fn wm_xr_session_base_pose_calc(
    settings: &XrSessionSettings) -> (XrPose, f32) {
    let pose = if settings.base_pose_type == XR_BASE_POSE_CUSTOM {
        let z = axis_angle_quat(b'Z', settings.base_pose_angle);
        let x = axis_angle_quat(b'X', std::f32::consts::FRAC_PI_2);
        XrPose { position: settings.base_pose_location,
                 orientation_quat: quat_mul(z, x), is_active: true }
    } else if settings.base_pose_type == XR_BASE_POSE_OBJECT
        && settings.base_pose_object.is_some()
        && settings.base_pose_object_pose.is_some() {
        let object_pose = settings.base_pose_object_pose.unwrap();
        let x = axis_angle_quat(b'X', std::f32::consts::FRAC_PI_2);
        XrPose { position: object_pose.position,
                 orientation_quat: quat_mul(object_pose.orientation_quat, x),
                 is_active: true }
    } else if let Some(camera) = settings.scene_camera_pose {
        camera
    } else {
        XrPose { position: [0.0; 3],
                 orientation_quat: axis_angle_quat(
                     b'X', std::f32::consts::FRAC_PI_2),
                 is_active: true }
    };
    (pose, settings.base_scale)
}

#[derive(Clone, Debug, Default)]
pub struct WmXrDrawData {
    pub base_pose: XrPose,
    pub base_scale: f32,
    pub eye_position_ofs: [f32; 3],
    pub has_surface_data: bool,
}

pub fn wm_xr_session_draw_data_populate(
    xr: &WmXrData, has_surface: bool) -> WmXrDrawData {
    let (base_pose, base_scale) =
        wm_xr_session_base_pose_calc(&xr.session_settings);
    WmXrDrawData { base_pose, base_scale,
                   eye_position_ofs: [0.0; 3], has_surface_data: has_surface }
}

pub fn wm_xr_session_root_window_or_fallback_get(
    wm: &WmWindowManager) -> Option<u64> {
    if let Some(runtime) = &wm.xr.runtime {
        if let Some(root) = runtime.root_window_id {
            if wm.window_ids.contains(&root) {
                return Some(root);
            }
        }
    }
    wm.window_ids.first().copied()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WmXrSessionStateEvent {
    None = 0,
    ResetToBasePose = 1,
    PositionTrackingToggled = 2,
}

pub fn wm_xr_session_draw_data_needs_reset_to_base_pose(
    state: &WmXrSessionState, settings: &XrSessionSettings) -> bool {
    if state.force_reset_to_base_pose { return true; }
    settings.flag & XR_SESSION_USE_POSITION_TRACKING == 0
        && (state.prev_base_pose_type != settings.base_pose_type
            || state.prev_base_pose_object != settings.base_pose_object)
}

pub fn wm_xr_session_state_to_event(
    state: &WmXrSessionState, settings: &XrSessionSettings,
) -> WmXrSessionStateEvent {
    if wm_xr_session_draw_data_needs_reset_to_base_pose(state, settings) {
        return WmXrSessionStateEvent::ResetToBasePose;
    }
    let was = state.prev_settings_flag & XR_SESSION_USE_POSITION_TRACKING != 0;
    let now = settings.flag & XR_SESSION_USE_POSITION_TRACKING != 0;
    if was != now {
        return WmXrSessionStateEvent::PositionTrackingToggled;
    }
    WmXrSessionStateEvent::None
}

#[derive(Clone, Debug, Default)]
pub struct GhostXrDrawViewInfo {
    pub view_idx: i32,
    pub width: i32,
    pub height: i32,
    pub eye_pose: XrPose,
    pub local_pose: XrPose,
    pub fov_angles: [f32; 4],
    pub swapchain_format: i32,
    pub expects_srgb_buffer: bool,
}

pub fn wm_xr_session_draw_data_update(
    state: &WmXrSessionState, settings: &XrSessionSettings,
    draw_view: &GhostXrDrawViewInfo, draw_data: &mut WmXrDrawData,
) {
    let event = wm_xr_session_state_to_event(state, settings);
    let use_position = settings.flag & XR_SESSION_USE_POSITION_TRACKING != 0;
    draw_data.eye_position_ofs = match event {
        WmXrSessionStateEvent::ResetToBasePose => draw_view.local_pose.position,
        WmXrSessionStateEvent::PositionTrackingToggled => {
            if use_position {
                [0.0; 3]
            } else {
                draw_view.local_pose.position
            }
        }
        WmXrSessionStateEvent::None => {
            if use_position {
                [0.0; 3]
            } else {
                state.prev_eye_position_ofs
            }
        }
    };
}

pub fn wm_xr_session_scale_maintain_viewer_pos(
    state: &mut WmXrSessionState, new_scale: f32, prev_scale: f32) {
    if prev_scale.abs() <= f32::EPSILON { return; }
    let viewer = state.viewer_pose.position;
    let nav = state.nav_pose.position;
    let offset = [(viewer[0] - nav[0]) / prev_scale,
                  (viewer[1] - nav[1]) / prev_scale,
                  (viewer[2] - nav[2]) / prev_scale];
    let delta = prev_scale - new_scale;
    state.nav_pose.position[0] += offset[0] * delta;
    state.nav_pose.position[1] += offset[1] * delta;
    state.nav_pose.position[2] *= new_scale / prev_scale;
}

pub fn wm_xr_session_state_viewer_scale_update(
    state: &mut WmXrSessionState, settings: &XrSessionSettings) {
    if state.prev_view_scale_setting == 0.0 {
        state.prev_view_scale_setting = settings.view_scale;
    }
    if settings.view_scale != state.prev_view_scale_setting {
        wm_xr_session_scale_maintain_viewer_pos(
            state, settings.view_scale, state.prev_view_scale_setting);
        state.prev_view_scale_setting = settings.view_scale;
    }
    let new_scale = state.nav_scale * settings.view_scale
        * settings.scene_unit_scale;
    if state.viewer_scale != new_scale {
        state.viewer_scale = new_scale;
        state.is_navigation_dirty = true;
    }
}

pub fn wm_xr_session_state_update(
    settings: &XrSessionSettings, draw_data: &WmXrDrawData,
    draw_view: &GhostXrDrawViewInfo, state: &mut WmXrSessionState,
    current_time: f64,
) {
    let mut viewer_pose = XrPose {
        position: draw_view.local_pose.position,
        orientation_quat: draw_view.local_pose.orientation_quat,
        is_active: true };
    if settings.flag & XR_SESSION_USE_POSITION_TRACKING == 0 {
        viewer_pose.position = [0.0; 3];
    }
    if settings.flag & XR_SESSION_USE_ABSOLUTE_TRACKING == 0 {
        for axis in 0..3 {
            viewer_pose.position[axis] -= draw_data.eye_position_ofs[axis];
        }
    }
    let viewer_mat_local = viewer_pose.to_mat();
    let base_mat = draw_data.base_pose.to_scale_mat(draw_data.base_scale);
    let nav_mat = state.nav_pose_last_actions_sync
        .to_scale_mat(state.viewer_scale_last_actions_sync);
    let viewer_mat = mul_m4(&mul_m4(&nav_mat, &base_mat), &viewer_mat_local);
    state.viewer_mat_base = mul_m4(&base_mat, &viewer_mat_local);
    state.viewer_pose = XrPose::from_mat(&viewer_mat);
    state.viewer_viewmat = state.viewer_pose
        .to_scale_imat(draw_data.base_scale * state.viewer_scale_last_actions_sync);
    // Focal length from the vertical field of view.
    let fov_y = draw_view.fov_angles[2] - draw_view.fov_angles[3];
    if fov_y.abs() > f32::EPSILON {
        state.focal_len = 2.0 * (0.5 / (fov_y / 2.0).tan());
    }
    state.prev_base_pose = draw_data.base_pose;
    state.prev_base_scale = draw_data.base_scale;
    state.prev_local_pose = draw_view.local_pose;
    state.prev_eye_position_ofs = draw_data.eye_position_ofs;
    state.prev_settings_flag = settings.flag;
    state.prev_base_pose_type = settings.base_pose_type;
    state.prev_base_pose_object = settings.base_pose_object;
    state.is_view_data_set = true;
    state.force_reset_to_base_pose = false;
    wm_xr_session_state_vignette_update(state, current_time);
    wm_xr_session_state_viewer_scale_update(state, settings);
}

// --- State queries ----------------------------------------------------

macro_rules! state_query {
    ($name:ident, $field:expr) => {
        pub fn $name(xr: &WmXrData) -> Option<[f32; 3]> {
            xr.state().filter(|s| s.is_view_data_set).map(|s| $field(s))
        }
    };
}
state_query!(wm_xr_session_state_viewer_pose_location_get,
             |s: &WmXrSessionState| s.viewer_pose.position);
state_query!(wm_xr_session_state_viewfinder_location_get,
             |s: &WmXrSessionState| s.viewfinder.capture_position);
state_query!(wm_xr_session_state_nav_location_get,
             |s: &WmXrSessionState| s.nav_pose.position);

pub fn wm_xr_session_state_viewer_pose_rotation_get(
    xr: &WmXrData) -> Option<[f32; 4]> {
    xr.state().filter(|s| s.is_view_data_set)
        .map(|s| s.viewer_pose.orientation_quat)
}
pub fn wm_xr_session_state_viewfinder_orientation_get(
    xr: &WmXrData) -> Option<[f32; 4]> {
    xr.state().map(|s| s.viewfinder.capture_orientation_quat)
}
pub fn wm_xr_session_state_nav_rotation_get(xr: &WmXrData) -> Option<[f32; 4]> {
    xr.state().map(|s| s.nav_pose.orientation_quat)
}
pub fn wm_xr_session_state_nav_location_set(xr: &mut WmXrData, location: [f32; 3]) {
    if let Some(state) = xr.state_mut() {
        state.nav_pose.position = location;
        state.is_navigation_dirty = true;
    }
}
pub fn wm_xr_session_state_nav_rotation_set(xr: &mut WmXrData, rotation: [f32; 4]) {
    if let Some(state) = xr.state_mut() {
        state.nav_pose.orientation_quat = rotation;
        state.is_navigation_dirty = true;
    }
}
pub fn wm_xr_session_state_nav_scale_get(xr: &WmXrData) -> Option<f32> {
    xr.state().map(|s| s.nav_scale)
}
pub fn wm_xr_session_state_nav_scale_set(xr: &mut WmXrData, scale: f32) {
    if let Some(state) = xr.state_mut() {
        state.nav_scale = scale;
        state.is_navigation_dirty = true;
    }
}
pub fn wm_xr_session_state_viewer_scale_get(xr: &WmXrData) -> Option<f32> {
    xr.state().map(|s| s.viewer_scale)
}

fn controller_pose_get(
    xr: &WmXrData, subaction_path: &str, aim: bool, rotation: bool,
) -> Option<[f32; 4]> {
    let controller = xr.state()?.controllers.iter()
        .find(|c| c.subaction_path == subaction_path)?;
    let (active, pose) = if aim {
        (controller.aim_active, controller.aim_pose)
    } else {
        (controller.grip_active, controller.grip_pose)
    };
    if !active { return None; }
    if rotation {
        Some(pose.orientation_quat)
    } else {
        Some([pose.position[0], pose.position[1], pose.position[2], 0.0])
    }
}
pub fn wm_xr_session_state_controller_grip_location_get(
    xr: &WmXrData, path: &str) -> Option<[f32; 3]> {
    controller_pose_get(xr, path, false, false)
        .map(|v| [v[0], v[1], v[2]])
}
pub fn wm_xr_session_state_controller_grip_rotation_get(
    xr: &WmXrData, path: &str) -> Option<[f32; 4]> {
    controller_pose_get(xr, path, false, true)
}
pub fn wm_xr_session_state_controller_aim_location_get(
    xr: &WmXrData, path: &str) -> Option<[f32; 3]> {
    controller_pose_get(xr, path, true, false).map(|v| [v[0], v[1], v[2]])
}
pub fn wm_xr_session_state_controller_aim_rotation_get(
    xr: &WmXrData, path: &str) -> Option<[f32; 4]> {
    controller_pose_get(xr, path, true, true)
}

// Viewfinder state accessors.
pub fn wm_xr_session_state_viewfinder_trigger_flash(
    xr: &mut WmXrData, current_time: f64) {
    if let Some(state) = xr.state_mut() {
        state.viewfinder.last_flash_trigger_time = current_time;
    }
}
pub fn wm_xr_session_state_viewfinder_trigger_focus_indicator(
    xr: &mut WmXrData, hit_success: bool, current_time: f64) {
    if let Some(state) = xr.state_mut() {
        state.viewfinder.last_focus_hit_time = current_time;
        state.viewfinder.last_focus_hit_success = hit_success;
    }
}
pub fn wm_xr_session_state_viewfinder_reset_view_smoothing(xr: &mut WmXrData) {
    if let Some(state) = xr.state_mut() {
        state.viewfinder.smoothing_delta_t = 0.0;
    }
}

macro_rules! viewfinder_accessor {
    ($get:ident, $set:ident, $field:ident, $ty:ty) => {
        pub fn $get(xr: &WmXrData) -> Option<$ty> {
            xr.state().map(|s| s.viewfinder.$field)
        }
        pub fn $set(xr: &mut WmXrData, value: $ty) {
            if let Some(state) = xr.state_mut() {
                state.viewfinder.$field = value;
            }
        }
    };
}
viewfinder_accessor!(wm_xr_session_state_viewfinder_capture_dof_enabled_get,
    wm_xr_session_state_viewfinder_capture_dof_enabled_set,
    capture_dof_enabled, bool);
viewfinder_accessor!(wm_xr_session_state_viewfinder_capture_lens_focal_get,
    wm_xr_session_state_viewfinder_capture_lens_focal_set,
    capture_lens_focal, f32);
viewfinder_accessor!(wm_xr_session_state_viewfinder_capture_dof_distance_get,
    wm_xr_session_state_viewfinder_capture_dof_distance_set,
    capture_dof_distance, f32);
viewfinder_accessor!(wm_xr_session_state_viewfinder_capture_dof_fstop_get,
    wm_xr_session_state_viewfinder_capture_dof_fstop_set,
    capture_dof_fstop, f32);
viewfinder_accessor!(
    wm_xr_session_state_viewfinder_playback_show_active_capture_in_space_enabled_get,
    wm_xr_session_state_viewfinder_playback_show_active_capture_in_space_enabled_set,
    playback_show_active_capture_in_space_enabled, bool);
viewfinder_accessor!(wm_xr_session_state_viewfinder_active_mode_get,
    wm_xr_session_state_viewfinder_active_mode_set, active_mode, i32);
viewfinder_accessor!(wm_xr_session_state_viewfinder_active_action_live_get,
    wm_xr_session_state_viewfinder_active_action_live_set, active_action_live, i32);
viewfinder_accessor!(wm_xr_session_state_viewfinder_active_action_playback_get,
    wm_xr_session_state_viewfinder_active_action_playback_set,
    active_action_playback, i32);
viewfinder_accessor!(wm_xr_session_state_viewfinder_active_action_confirm_get,
    wm_xr_session_state_viewfinder_active_action_confirm_set,
    active_action_confirm, i32);

pub fn wm_xr_session_state_navigation_reset(state: &mut WmXrSessionState) {
    state.nav_pose = XrPose::default();
    state.nav_scale = 1.0;
    state.viewer_scale = 1.0;
    state.is_navigation_dirty = true;
}
pub fn wm_xr_session_state_viewfinder_init(state: &mut WmXrSessionState) {
    state.viewfinder = WmXrViewfinderState {
        capture_orientation_quat: [1.0, 0.0, 0.0, 0.0],
        capture_lens_focal: 50.0, ..Default::default() };
}
pub fn wm_xr_session_state_viewfinder_reset(state: &mut WmXrSessionState) {
    state.viewfinder.active_mode = 0;
    state.viewfinder.active_action_live = 0;
    state.viewfinder.active_action_playback = 0;
    state.viewfinder.smoothing_delta_t = 0.0;
}

// --- Vignette ---------------------------------------------------------

pub fn wm_xr_session_state_vignette_activate(
    xr: &mut WmXrData, intensity_percent: f32) {
    if !wm_xr_session_exists(xr) { return; }
    let intensity = (intensity_percent * 0.01).clamp(0.0, 1.0);
    let min_aperture = std::f32::consts::FRAC_1_SQRT_2;
    let initial = min_aperture + intensity * (0.0 - min_aperture);
    if let Some(state) = xr.state_mut() {
        state.vignette_aperture = state.vignette_aperture.min(initial);
    }
}

pub fn wm_xr_session_state_vignette_update(
    state: &mut WmXrSessionState, current_time: f64) {
    let delta = (current_time - state.vignette_last_update_time) as f32;
    state.vignette_aperture =
        (state.vignette_aperture + delta * 0.3).clamp(0.0, 1.0);
    state.vignette_last_update_time = current_time;
}

// --- Actions ----------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum XrActionStates {
    Boolean(Vec<bool>), Float(Vec<f32>),
    Vector2f(Vec<[f32; 2]>), Pose(Vec<XrPose>), Vibration,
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
    pub operator_is_modal: bool,
    pub properties: Vec<(String, String)>,
    pub haptic_name: Option<String>,
    pub haptic_duration: i64,
    pub haptic_frequency: f32,
    pub haptic_amplitude: f32,
    pub op_flag: i16,
    pub action_flag: i16,
    pub haptic_flag: i16,
}

#[derive(Clone, Debug)]
pub struct WmXrHapticAction {
    pub action_name: String,
    pub subaction_path: Option<String>,
    pub time_start: i64,
    pub duration: i64,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrActionSet {
    pub name: String,
    pub actions: Vec<WmXrAction>,
    pub controller_grip_action: Option<String>,
    pub controller_aim_action: Option<String>,
    pub active_modal_actions: Vec<String>,
    pub active_haptic_actions: Vec<WmXrHapticAction>,
}

pub fn test_float_state(state: f32, threshold: f32, flag: i16) -> bool {
    if flag & XR_AXIS0_POS != 0 {
        state > threshold
    } else if flag & XR_AXIS0_NEG != 0 {
        state < -threshold
    } else {
        state.abs() > threshold
    }
}

pub fn test_vec2f_state(state: [f32; 2], threshold: f32, flag: i16) -> bool {
    if flag & XR_AXIS0_POS != 0 && state[0] < 0.0 { return false; }
    if flag & XR_AXIS0_NEG != 0 && state[0] > 0.0 { return false; }
    if flag & XR_AXIS1_POS != 0 && state[1] < 0.0 { return false; }
    if flag & XR_AXIS1_NEG != 0 && state[1] > 0.0 { return false; }
    (state[0] * state[0] + state[1] * state[1]).sqrt() > threshold
}

/// (allowed, already_present): duplicate modal operators (same
/// operator + properties) are rejected.
pub fn wm_xr_session_modal_action_test(
    set: &WmXrActionSet, action: &WmXrAction) -> (bool, bool) {
    for name in &set.active_modal_actions {
        if *name == action.name {
            return (true, true);
        }
        if let Some(active) = set.actions.iter().find(|a| &a.name == name) {
            if active.operator_idname == action.operator_idname
                && active.properties == action.properties {
                return (false, false);
            }
        }
    }
    (true, false)
}

pub fn wm_xr_session_haptic_timers_check(
    set: &mut WmXrActionSet, time_now_ms: i64) {
    set.active_haptic_actions
        .retain(|ha| time_now_ms - ha.time_start < ha.duration);
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XrActionInterpretation {
    pub value: i16,
    pub haptic_apply: bool,
    pub haptic_stop: bool,
}

/// Interpret one subaction state against its previous state,
/// updating modal/haptic bookkeeping. Mirrors upstream press /
/// release / modal / repeat-haptic rules.
pub fn wm_xr_session_action_states_interpret(
    set: &mut WmXrActionSet, action_name: &str, subaction_idx: usize,
    time_now_ms: i64, modal: bool, haptic_available: bool,
) -> XrActionInterpretation {
    let Some(action_index) = set.actions.iter().position(|a| a.name == action_name)
    else { return XrActionInterpretation::default(); };
    let (curr, prev) = {
        let action = &mut set.actions[action_index];
        let threshold = action.float_thresholds
            .get(subaction_idx).copied().unwrap_or(0.0);
        let axis_flag = action.axis_flags
            .get(subaction_idx).copied().unwrap_or(0);
        match (&action.states, &mut action.states_prev) {
            (XrActionStates::Boolean(states), XrActionStates::Boolean(prev)) => {
                let curr = states[subaction_idx];
                let was = prev[subaction_idx];
                prev[subaction_idx] = curr;
                (curr, was)
            }
            (XrActionStates::Float(states), XrActionStates::Float(prev)) => {
                let curr = test_float_state(states[subaction_idx], threshold, axis_flag);
                let was = test_float_state(prev[subaction_idx], threshold, axis_flag);
                prev[subaction_idx] = states[subaction_idx];
                (curr, was)
            }
            (XrActionStates::Vector2f(states), XrActionStates::Vector2f(prev)) => {
                let curr = test_vec2f_state(states[subaction_idx], threshold, axis_flag);
                let was = test_vec2f_state(prev[subaction_idx], threshold, axis_flag);
                prev[subaction_idx] = states[subaction_idx];
                (curr, was)
            }
            _ => return XrActionInterpretation::default(),
        }
    };
    let action = &set.actions[action_index];
    let op_flag = action.op_flag;
    let haptic_flag = action.haptic_flag;
    let subaction_path = action.subaction_paths[subaction_idx].clone();
    let haptic_path = if haptic_flag & XR_HAPTIC_MATCHUSERPATHS != 0 {
        Some(subaction_path.clone())
    } else {
        None
    };
    let haptic = haptic_available && action.haptic_name.is_some();
    let mut result = XrActionInterpretation::default();

    let mut apply_haptic = |set: &mut WmXrActionSet,
                            result: &mut XrActionInterpretation| {
        result.haptic_apply = true;
        let duration = set.actions[action_index].haptic_duration;
        if let Some(existing) = set.active_haptic_actions.iter_mut().find(|ha| {
            ha.action_name == action_name && ha.subaction_path == haptic_path
        }) {
            existing.time_start = time_now_ms;
        } else {
            set.active_haptic_actions.push(WmXrHapticAction {
                action_name: action_name.into(),
                subaction_path: haptic_path.clone(),
                time_start: time_now_ms, duration });
        }
    };

    if curr {
        if !prev {
            if modal || op_flag == XR_OP_PRESS {
                result.value = KM_PRESS;
            }
            if haptic && haptic_flag & (XR_HAPTIC_PRESS | XR_HAPTIC_REPEAT) != 0 {
                apply_haptic(set, &mut result);
            }
        } else if modal {
            result.value = KM_PRESS;
        }
        if modal && set.actions[action_index].active_modal_path.is_none() {
            set.actions[action_index].active_modal_path =
                Some(subaction_path.clone());
            let (allowed, found) = {
                let action_ref = &set.actions[action_index];
                wm_xr_session_modal_action_test(set, action_ref)
            };
            if allowed && !found {
                set.active_modal_actions.push(action_name.into());
            }
        }
        if haptic && haptic_flag & XR_HAPTIC_REPEAT != 0 {
            let already = set.active_haptic_actions.iter().any(|ha| {
                ha.action_name == action_name
                    && ha.subaction_path == haptic_path
            });
            if !already {
                apply_haptic(set, &mut result);
            }
        }
    } else if prev {
        if modal || op_flag == XR_OP_RELEASE {
            result.value = KM_RELEASE;
            if modal
                && set.actions[action_index].active_modal_path.as_deref()
                    == Some(subaction_path.as_str()) {
                set.actions[action_index].active_modal_path = None;
                set.active_modal_actions.retain(|n| n != action_name);
            }
        }
        if haptic {
            if haptic_flag & XR_HAPTIC_RELEASE != 0 {
                apply_haptic(set, &mut result);
            } else if haptic_flag & XR_HAPTIC_REPEAT != 0 {
                result.haptic_stop = true;
                set.active_haptic_actions
                    .retain(|ha| ha.action_name != action_name);
            }
        }
    }
    result
}

pub fn wm_xr_session_action_test_bimanual(
    action: &WmXrAction, subaction_idx: usize) -> (bool, usize) {
    if action.action_flag & XR_ACTION_BIMANUAL == 0 {
        return (false, 0);
    }
    let count = action.subaction_paths.len();
    let other = if subaction_idx == 0 {
        1.min(count.saturating_sub(1))
    } else {
        0
    };
    let threshold = action.float_thresholds.get(other).copied().unwrap_or(0.0);
    let axis_flag = action.axis_flags.get(other).copied().unwrap_or(0);
    let bimanual = match &action.states {
        XrActionStates::Boolean(v) => v[other],
        XrActionStates::Float(v) => test_float_state(v[other], threshold, axis_flag),
        XrActionStates::Vector2f(v) => test_vec2f_state(v[other], threshold, axis_flag),
        _ => false,
    };
    (bimanual, other)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmXrActionData {
    pub action_set: String,
    pub action: String,
    pub user_path: String,
    pub user_path_other: String,
    pub action_type: i8,
    pub state: [f32; 2],
    pub state_other: [f32; 2],
    pub float_threshold: f32,
    pub controller_loc: [f32; 3],
    pub controller_rot: [f32; 4],
    pub controller_loc_other: [f32; 3],
    pub controller_rot_other: [f32; 4],
    pub operator_idname: Option<String>,
    pub properties: Vec<(String, String)>,
    pub bimanual: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XrEvent {
    pub value: i16,
    pub data: WmXrActionData,
}

fn action_state_pair(action: &WmXrAction, index: usize) -> [f32; 2] {
    match &action.states {
        XrActionStates::Boolean(v) => [if v[index] { 1.0 } else { 0.0 }, 0.0],
        XrActionStates::Float(v) => [v[index], 0.0],
        XrActionStates::Vector2f(v) => v[index],
        _ => [0.0; 2],
    }
}

pub fn wm_xr_session_controller_aim_pose_find<'a>(
    state: &'a WmXrSessionState, subaction_path: &str,
) -> Option<&'a XrPose> {
    state.controllers.iter()
        .find(|c| c.subaction_path == subaction_path)
        .map(|c| &c.aim_pose)
}

/// Dispatch press/release events for one action set into a queue.
pub fn wm_xr_session_events_dispatch(
    set: &mut WmXrActionSet, state: &WmXrSessionState, time_now_ms: i64,
) -> Vec<XrEvent> {
    let mut events = Vec::new();
    if set.actions.is_empty() { return events; }
    wm_xr_session_haptic_timers_check(set, time_now_ms);
    let action_names: Vec<String> =
        set.actions.iter().map(|a| a.name.clone()).collect();
    for action_name in action_names {
        let (modal, haptic_available, subaction_count) = {
            let action = set.actions.iter()
                .find(|a| a.name == action_name).unwrap();
            if action.operator_idname.is_none() { continue; }
            let haptic = action.haptic_name.as_ref().map_or(false, |name| {
                set.actions.iter().any(|a| &a.name == name)
            });
            (action.operator_is_modal, haptic, action.subaction_paths.len())
        };
        for subaction_idx in 0..subaction_count {
            let interpretation = wm_xr_session_action_states_interpret(
                set, &action_name, subaction_idx, time_now_ms,
                modal, haptic_available);
            if interpretation.value == KM_NOTHING { continue; }
            let action = set.actions.iter()
                .find(|a| a.name == action_name).unwrap();
            let (allowed, _) = wm_xr_session_modal_action_test(set, action);
            let is_modal_subaction = action.active_modal_path.is_none()
                || action.active_modal_path.as_deref()
                    == Some(action.subaction_paths[subaction_idx].as_str());
            if modal && !(allowed && is_modal_subaction) { continue; }
            let (bimanual, other_idx) =
                wm_xr_session_action_test_bimanual(action, subaction_idx);
            let aim = wm_xr_session_controller_aim_pose_find(
                state, &action.subaction_paths[subaction_idx]);
            let aim_other = if bimanual {
                wm_xr_session_controller_aim_pose_find(
                    state, &action.subaction_paths[other_idx])
            } else {
                None
            };
            events.push(XrEvent {
                value: interpretation.value,
                data: WmXrActionData {
                    action_set: set.name.clone(),
                    action: action.name.clone(),
                    user_path: action.subaction_paths[subaction_idx].clone(),
                    user_path_other: if bimanual {
                        action.subaction_paths[other_idx].clone()
                    } else {
                        String::new()
                    },
                    action_type: action.action_type,
                    state: action_state_pair(action, subaction_idx),
                    state_other: if bimanual {
                        action_state_pair(action, other_idx)
                    } else {
                        [0.0; 2]
                    },
                    float_threshold: action.float_thresholds
                        .get(subaction_idx).copied().unwrap_or(0.0),
                    controller_loc: aim.map_or([0.0; 3], |p| p.position),
                    controller_rot: aim.map_or(
                        [1.0, 0.0, 0.0, 0.0], |p| p.orientation_quat),
                    controller_loc_other: aim_other
                        .map_or([0.0; 3], |p| p.position),
                    controller_rot_other: aim_other.map_or(
                        [1.0, 0.0, 0.0, 0.0], |p| p.orientation_quat),
                    operator_idname: action.operator_idname.clone(),
                    properties: action.properties.clone(),
                    bimanual,
                },
            });
        }
    }
    events
}

pub fn wm_xr_session_actions_init(xr: &WmXrData) -> bool {
    xr.runtime.as_ref().map_or(false, |r| r.has_ghost_context)
}

/// Sync navigation, activate any delayed action set, update
/// controllers and dispatch events. Returns dispatched events.
pub fn wm_xr_session_actions_update(
    wm: &mut WmWindowManager, synced: bool, time_now_ms: i64,
) -> Vec<XrEvent> {
    let Some(runtime) = &mut wm.xr.runtime else { return Vec::new(); };
    let state = &mut runtime.session_state;
    if state.is_navigation_dirty {
        state.nav_pose_last_actions_sync = state.nav_pose;
        state.viewer_scale_last_actions_sync = state.viewer_scale;
        state.is_navigation_dirty = false;
        let nav_mat = state.nav_pose.to_scale_mat(state.viewer_scale);
        let viewer_mat = mul_m4(&nav_mat, &state.viewer_mat_base);
        state.viewer_pose = XrPose::from_mat(&viewer_mat);
        state.viewer_viewmat = state.viewer_pose.to_scale_imat(
            wm.xr.session_settings.base_scale * state.viewer_scale);
    }
    if !state.active_action_set_next.is_empty() {
        let next = std::mem::take(&mut state.active_action_set_next);
        state.active_action_set = Some(next);
    }
    if !synced { return Vec::new(); }
    let Some(active_name) = runtime.session_state.active_action_set.clone()
    else { return Vec::new(); };
    // Controller data update needs grip/aim pose actions.
    let grip_aim = runtime.action_sets.iter()
        .find(|s| s.name == active_name)
        .and_then(|s| Some((s.controller_grip_action.clone()?,
                            s.controller_aim_action.clone()?)));
    if let Some((grip_name, aim_name)) = grip_aim {
        let settings = wm.xr.session_settings.clone();
        let (grip_states, aim_states) = {
            let set = runtime.action_sets.iter()
                .find(|s| s.name == active_name).unwrap();
            let poses = |name: &str| match &set.actions.iter()
                .find(|a| a.name == name).unwrap().states {
                XrActionStates::Pose(v) => v.clone(),
                _ => Vec::new(),
            };
            (poses(&grip_name), poses(&aim_name))
        };
        wm_xr_session_controller_data_update(
            &settings, &grip_states, &aim_states,
            &mut runtime.session_state);
    }
    let state_snapshot = runtime.session_state.clone();
    match runtime.action_sets.iter_mut().find(|s| s.name == active_name) {
        Some(set) => wm_xr_session_events_dispatch(
            set, &state_snapshot, time_now_ms),
        None => Vec::new(),
    }
}

// --- Controllers ------------------------------------------------------

pub fn wm_xr_session_controller_pose_calc(
    raw_pose: &XrPose, view_ofs: [f32; 3],
    base_mat: &Mat4, nav_mat: &Mat4,
) -> (XrPose, Mat4, Mat4) {
    let mut m = raw_pose.to_mat();
    for axis in 0..3 { m[3][axis] -= view_ofs[axis]; }
    let mat_base = mul_m4(base_mat, &m);
    let mat = mul_m4(nav_mat, &mat_base);
    (XrPose::from_mat(&mat), mat, mat_base)
}

pub fn wm_xr_session_controller_data_update(
    settings: &XrSessionSettings,
    grip_states: &[XrPose], aim_states: &[XrPose],
    state: &mut WmXrSessionState,
) {
    let mut view_ofs = if settings.flag & XR_SESSION_USE_POSITION_TRACKING == 0 {
        state.prev_local_pose.position
    } else {
        [0.0; 3]
    };
    if settings.flag & XR_SESSION_USE_ABSOLUTE_TRACKING == 0 {
        for axis in 0..3 { view_ofs[axis] += state.prev_eye_position_ofs[axis]; }
    }
    let base_mat = state.prev_base_pose.to_scale_mat(state.prev_base_scale);
    let nav_mat = state.nav_pose.to_scale_mat(state.viewer_scale);
    for (index, controller) in state.controllers.iter_mut().enumerate() {
        if let Some(raw) = grip_states.get(index) {
            controller.grip_active = raw.is_active;
            let (pose, mat, mat_base) = wm_xr_session_controller_pose_calc(
                raw, view_ofs, &base_mat, &nav_mat);
            controller.grip_pose = pose;
            controller.grip_mat = mat;
            controller.grip_mat_base = mat_base;
        }
        if let Some(raw) = aim_states.get(index) {
            controller.aim_active = raw.is_active;
            let (pose, mat, mat_base) = wm_xr_session_controller_pose_calc(
                raw, view_ofs, &base_mat, &nav_mat);
            controller.aim_pose = pose;
            controller.aim_mat = mat;
            controller.aim_mat_base = mat_base;
        }
    }
}

pub fn wm_xr_session_controller_data_populate(
    grip_paths: &[String], aim_paths: &[String],
    state: &mut WmXrSessionState, surface: Option<&mut XrSurface>,
) {
    debug_assert_eq!(grip_paths.len(), aim_paths.len());
    state.controllers.clear();
    for (grip, aim) in grip_paths.iter().zip(aim_paths.iter()) {
        debug_assert_eq!(grip, aim);
        state.controllers.push(WmXrController {
            subaction_path: grip.clone(),
            grip_mat: MAT4_IDENTITY, grip_mat_base: MAT4_IDENTITY,
            aim_mat: MAT4_IDENTITY, aim_mat_base: MAT4_IDENTITY,
            ..Default::default() });
    }
    if let Some(surface) = surface {
        if surface.has_controller_art {
            surface.controller_draw_handle_active = true;
        }
    }
}

pub fn wm_xr_session_controller_data_clear(
    state: &mut WmXrSessionState, surface: Option<&mut XrSurface>) {
    state.controllers.clear();
    if let Some(surface) = surface {
        surface.controller_draw_handle_active = false;
    }
}

// --- Surface ------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XrSwapchainFormat {
    Rgba8 = 0,
    Rgba16 = 1,
    Rgba16f = 2,
    Rgb10A2 = 3,
}
impl XrSwapchainFormat {
    pub fn texture_format_name(&self) -> &'static str {
        match self {
            Self::Rgba8 => "UNORM_8_8_8_8",
            Self::Rgba16 => "UNORM_16_16_16_16",
            Self::Rgba16f => "SFLOAT_16_16_16_16",
            Self::Rgb10A2 => "UNORM_10_10_10_2",
        }
    }
    pub fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Rgba8),
            1 => Some(Self::Rgba16),
            2 => Some(Self::Rgba16f),
            3 => Some(Self::Rgb10A2),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct XrViewportPair {
    pub has_offscreen: bool,
    pub has_viewport: bool,
    pub width: i32,
    pub height: i32,
    pub format: Option<XrSwapchainFormat>,
}

#[derive(Clone, Debug, Default)]
pub struct XrSurface {
    pub viewports: Vec<XrViewportPair>,
    pub has_controller_art: bool,
    pub controller_draw_handle_active: bool,
    pub has_system_gpu_context: bool,
    pub has_blender_gpu_context: bool,
    pub draw_callback_active: bool,
}

pub fn wm_xr_session_surface_create() -> XrSurface {
    XrSurface {
        viewports: Vec::new(),
        has_controller_art: true,
        controller_draw_handle_active: false,
        has_system_gpu_context: true,
        has_blender_gpu_context: true,
        draw_callback_active: true,
    }
}

pub fn wm_xr_session_surface_offscreen_ensure(
    surface: &mut XrSurface, draw_view: &GhostXrDrawViewInfo,
    allocation_succeeds: bool,
) -> bool {
    let index = draw_view.view_idx.max(0) as usize;
    while surface.viewports.len() <= index {
        surface.viewports.push(XrViewportPair::default());
    }
    let pair = &mut surface.viewports[index];
    let size_changed = pair.has_offscreen
        && pair.width != draw_view.width
        && pair.height != draw_view.height;
    if pair.has_offscreen && !size_changed {
        return true;
    }
    let Some(format) = XrSwapchainFormat::from_i32(draw_view.swapchain_format)
    else { return false; };
    if !allocation_succeeds {
        pair.has_offscreen = false;
        pair.has_viewport = false;
        return false;
    }
    pair.has_offscreen = true;
    pair.has_viewport = true;
    pair.width = draw_view.width;
    pair.height = draw_view.height;
    pair.format = Some(format);
    true
}

pub fn wm_xr_session_surface_draw(wm: &mut WmWindowManager) -> bool {
    if !wm_xr_session_is_ready(&wm.xr) {
        return false;
    }
    let draw_data = wm_xr_session_draw_data_populate(
        &wm.xr, wm.surface.is_some());
    let _ = draw_data;
    true
}

pub fn wm_xr_session_do_depsgraph(wm: &mut WmWindowManager) {
    if wm_xr_session_is_ready(&wm.xr) {
        wm.depsgraph_evaluations += 1;
    }
}

pub fn wm_xr_session_gpu_binding_context_create(
    wm: &mut WmWindowManager) -> bool {
    if wm.surface.is_none() {
        wm.surface = Some(wm_xr_session_surface_create());
    }
    wm.surface.as_ref().map_or(false, |s| s.has_system_gpu_context)
}

pub fn wm_xr_session_gpu_binding_context_destroy(wm: &mut WmWindowManager) {
    wm.surface = None;
}

pub fn wm_xr_surface_controller_region_type_get(
    wm: &WmWindowManager) -> bool {
    wm.surface.as_ref().map_or(false, |s| s.has_controller_art)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn runtime_wm() -> WmWindowManager {
        let mut wm = WmWindowManager::default();
        wm.window_ids = vec![1, 2];
        wm.xr.runtime = Some(Box::new(WmXrRuntimeData {
            has_ghost_context: true, has_b_context: true,
            has_offscreen_area: true, root_window_id: Some(2),
            runtime_name: "test-runtime".into(),
            ..Default::default() }));
        wm
    }
    #[test]
    fn lifecycle_and_queries() {
        let mut wm = runtime_wm();
        assert!(!wm_xr_session_exists(&wm.xr));
        wm_xr_session_toggle(&mut wm, None, 1.0);
        assert!(wm_xr_session_exists(&wm.xr));
        assert!(wm_xr_session_is_ready(&wm.xr));
        assert_eq!(wm.xr.session_settings.base_scale, 1.0);
        assert_eq!(wm_xr_session_runtime_name_get(&wm.xr), "test-runtime");
        assert_eq!(wm_xr_session_root_window_or_fallback_get(&wm), Some(2));
        assert!(wm_xr_session_surface_draw(&mut wm));
        wm_xr_session_do_depsgraph(&mut wm);
        assert_eq!(wm.depsgraph_evaluations, 1);
        wm_xr_session_toggle(&mut wm, None, 2.0);
        assert!(!wm_xr_session_exists(&wm.xr));
        assert!(wm.surface.is_none());
    }
    #[test]
    fn base_pose_and_state_update() {
        let mut settings = XrSessionSettings::default();
        settings.base_pose_type = XR_BASE_POSE_CUSTOM;
        settings.base_pose_location = [1.0, 2.0, 3.0];
        settings.base_scale = 2.0;
        let (pose, scale) = wm_xr_session_base_pose_calc(&settings);
        assert_eq!(pose.position, [1.0, 2.0, 3.0]);
        assert_eq!(scale, 2.0);

        let mut state = WmXrSessionState::default();
        state.viewer_scale_last_actions_sync = 1.0;
        let draw_data = WmXrDrawData {
            base_pose: XrPose::default(), base_scale: 1.0,
            eye_position_ofs: [0.0; 3], has_surface_data: true };
        let view = GhostXrDrawViewInfo {
            local_pose: XrPose { position: [0.0, 0.0, 1.6],
                                 orientation_quat: [1.0, 0.0, 0.0, 0.0],
                                 is_active: true },
            fov_angles: [-0.8, 0.8, 0.8, -0.8],
            ..Default::default() };
        let tracking = XrSessionSettings {
            flag: XR_SESSION_USE_POSITION_TRACKING
                | XR_SESSION_USE_ABSOLUTE_TRACKING,
            ..Default::default() };
        wm_xr_session_state_update(&tracking, &draw_data, &view, &mut state, 1.0);
        assert!(state.is_view_data_set);
        assert!((state.viewer_pose.position[2] - 1.6).abs() < 1e-5);
        assert!(state.focal_len > 0.0);
    }
    #[test]
    fn vignette_and_viewfinder_accessors() {
        let mut wm = runtime_wm();
        wm_xr_session_toggle(&mut wm, None, 0.0);
        wm_xr_session_state_vignette_activate(&mut wm.xr, 100.0);
        assert_eq!(wm.xr.state().unwrap().vignette_aperture, 0.0);
        let state = wm.xr.state_mut().unwrap();
        wm_xr_session_state_vignette_update(state, 1.0);
        assert!((state.vignette_aperture - 0.3).abs() < 1e-6);
        wm_xr_session_state_viewfinder_capture_lens_focal_set(&mut wm.xr, 35.0);
        assert_eq!(
            wm_xr_session_state_viewfinder_capture_lens_focal_get(&wm.xr),
            Some(35.0));
        wm_xr_session_state_nav_scale_set(&mut wm.xr, 2.0);
        assert_eq!(wm_xr_session_state_nav_scale_get(&wm.xr), Some(2.0));
    }
    fn button_action(name: &str, pressed: bool) -> WmXrAction {
        WmXrAction {
            name: name.into(), action_type: XR_BOOLEAN_INPUT,
            subaction_paths: vec!["/user/hand/left".into(),
                                  "/user/hand/right".into()],
            states: XrActionStates::Boolean(vec![pressed, pressed]),
            states_prev: XrActionStates::Boolean(vec![false, false]),
            float_thresholds: Vec::new(), axis_flags: vec![0, 0],
            active_modal_path: None,
            operator_idname: Some("WM_OT_x".into()),
            operator_is_modal: false, properties: Vec::new(),
            haptic_name: None, haptic_duration: 0,
            haptic_frequency: 0.0, haptic_amplitude: 0.0,
            op_flag: XR_OP_PRESS, action_flag: XR_ACTION_BIMANUAL,
            haptic_flag: 0 }
    }
    #[test]
    fn action_interpret_and_dispatch() {
        assert!(test_float_state(0.8, 0.3, XR_AXIS0_POS));
        assert!(!test_float_state(-0.8, 0.3, XR_AXIS0_POS));
        assert!(test_vec2f_state([0.5, 0.5], 0.3, XR_AXIS0_POS | XR_AXIS1_POS));
        assert!(!test_vec2f_state([-0.5, 0.5], 0.3, XR_AXIS0_POS));

        let mut set = WmXrActionSet {
            name: "nav".into(),
            actions: vec![button_action("grab", true)],
            ..Default::default() };
        let state = WmXrSessionState::default();
        let events = wm_xr_session_events_dispatch(&mut set, &state, 1000);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].value, KM_PRESS);
        assert!(events[0].data.bimanual);
        // Held button: no new press events.
        let events = wm_xr_session_events_dispatch(&mut set, &state, 1016);
        assert!(events.is_empty());
        // Release with op_flag=press produces no event upstream.
        if let XrActionStates::Boolean(v) = &mut set.actions[0].states {
            *v = vec![false, false];
        }
        let events = wm_xr_session_events_dispatch(&mut set, &state, 1032);
        assert!(events.is_empty());
    }
    #[test]
    fn controllers_and_surface() {
        let mut state = WmXrSessionState::default();
        state.prev_base_scale = 1.0;
        let mut surface = wm_xr_session_surface_create();
        let paths = vec!["/user/hand/left".to_string(),
                         "/user/hand/right".to_string()];
        wm_xr_session_controller_data_populate(
            &paths, &paths, &mut state, Some(&mut surface));
        assert_eq!(state.controllers.len(), 2);
        assert!(surface.controller_draw_handle_active);
        let grip = vec![XrPose { position: [0.2, 0.0, 1.0],
                                 orientation_quat: [1.0, 0.0, 0.0, 0.0],
                                 is_active: true },
                        XrPose::default()];
        let settings = XrSessionSettings {
            flag: XR_SESSION_USE_POSITION_TRACKING
                | XR_SESSION_USE_ABSOLUTE_TRACKING,
            ..Default::default() };
        wm_xr_session_controller_data_update(
            &settings, &grip, &grip, &mut state);
        assert!(state.controllers[0].grip_active);
        assert!((state.controllers[0].grip_pose.position[0] - 0.2).abs() < 1e-5);
        wm_xr_session_controller_data_clear(&mut state, Some(&mut surface));
        assert!(state.controllers.is_empty());
        assert!(!surface.controller_draw_handle_active);

        let view = GhostXrDrawViewInfo {
            view_idx: 1, width: 100, height: 100, swapchain_format: 2,
            ..Default::default() };
        assert!(wm_xr_session_surface_offscreen_ensure(
            &mut surface, &view, true));
        assert_eq!(surface.viewports.len(), 2);
        assert_eq!(surface.viewports[1].format,
                   Some(XrSwapchainFormat::Rgba16f));
        assert!(wm_xr_session_surface_offscreen_ensure(
            &mut surface, &view, false), "unchanged size reuses buffers");
    }
}

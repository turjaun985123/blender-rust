//! Rust equivalent of XR location scouting: capture lookup,
//! viewfinder geometry/smoothing, labels, overlays and draw commands.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/xr/intern/wm_xr_location_scouting.cc";
pub const ORIGINAL_LINES: u32 = 1136;
pub const STATUS: &str =
    "written-partial: UI widget blocks and GPU texture/overlay rasterisation recorded as draw commands; RNA capture collection modelled as scene data";

pub const XR_VIEWFINDER_HAND_LEFT: i32 = 0;
pub const XR_VIEWFINDER_HAND_RIGHT: i32 = 1;
pub const XR_VIEWFINDER_MODE_LIVE: i32 = 0;
pub const XR_VIEWFINDER_MODE_PLAYBACK: i32 = 1;
pub const XR_VIEWFINDER_MODE_CONFIRM: i32 = 2;
pub const XR_VIEWFINDER_ACTION_LIVE_LENS: i32 = 0;
pub const XR_VIEWFINDER_ACTION_LIVE_DOF: i32 = 1;
pub const XR_VIEWFINDER_ACTION_LIVE_FOCUS: i32 = 2;
pub const XR_VIEWFINDER_ACTION_LIVE_APERTURE: i32 = 3;
pub const XR_VIEWFINDER_ACTION_PB_BROWSE: i32 = 0;
pub const XR_VIEWFINDER_ACTION_PB_PREVIEW: i32 = 1;
pub const XR_VIEWFINDER_ACTION_PB_DELETE: i32 = 2;
pub const XR_VIEWFINDER_ACTION_CF_CONFIRM: i32 = 0;
pub const XR_VIEWFINDER_ACTION_CF_CANCEL: i32 = 1;
pub const EVT_DATA_XR: i32 = 5;

pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrLocationScoutingCapture {
    pub position: [f32; 3],
    pub orientation_quat: [f32; 4],
    pub lens_focal: f32,
    pub dof_enabled: bool,
    pub dof_distance: f32,
    pub dof_fstop: f32,
}
impl Default for XrLocationScoutingCapture {
    fn default() -> Self {
        Self { position: [0.0; 3], orientation_quat: [1.0, 0.0, 0.0, 0.0],
               lens_focal: 50.0, dof_enabled: false,
               dof_distance: 0.0, dof_fstop: 0.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// None when the add-on collection property is not registered.
    pub vr_captures: Option<Vec<XrLocationScoutingCapture>>,
    pub vr_captures_selected: i32,
    pub render_x: i32,
    pub render_y: i32,
    pub render_xasp: f32,
    pub render_yasp: f32,
}

pub fn wm_xr_location_scouting_is_captures_empty(scene: &Scene) -> bool {
    match &scene.vr_captures {
        None => true,
        Some(captures) => captures.is_empty(),
    }
}

pub fn wm_xr_location_scouting_get_active_capture(
    scene: &Scene) -> Option<XrLocationScoutingCapture> {
    if wm_xr_location_scouting_is_captures_empty(scene) { return None; }
    let captures = scene.vr_captures.as_ref()?;
    captures.get(scene.vr_captures_selected.max(0) as usize).copied()
}

pub fn wm_xr_location_scouting_capture_to_ghost_pose(
    capture: &XrLocationScoutingCapture) -> XrPose {
    XrPose { position: capture.position,
             orientation_quat: capture.orientation_quat, is_active: true }
}

#[derive(Clone, Debug)]
pub struct XrSessionSettings {
    pub viewfinder_enabled: bool,
    pub viewfinder_crosshair_enabled: bool,
    pub viewfinder_hand: i32,
    pub viewfinder_scale: f32,
    pub viewfinder_passepartout_overscan: f32,
    pub viewfinder_passepartout_opacity: f32,
    pub draw_flags: i32,
    pub clip_start: f32,
    pub clip_end: f32,
}
impl Default for XrSessionSettings {
    fn default() -> Self {
        Self { viewfinder_enabled: false, viewfinder_crosshair_enabled: false,
               viewfinder_hand: XR_VIEWFINDER_HAND_LEFT, viewfinder_scale: 1.0,
               viewfinder_passepartout_overscan: 0.5,
               viewfinder_passepartout_opacity: 0.5, draw_flags: 0,
               clip_start: 0.0, clip_end: 0.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmXrController {
    pub subaction_path: String,
    pub grip_active: bool,
    pub grip_mat: Mat4,
}

#[derive(Clone, Debug)]
pub struct WmXrViewfinderState {
    pub capture_position: [f32; 3],
    pub capture_orientation_quat: [f32; 4],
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
               smoothing_delta_t: 0.0, last_flash_trigger_time: 0.0,
               last_focus_hit_time: 0.0, last_focus_hit_success: false,
               capture_dof_enabled: false, capture_lens_focal: 50.0,
               capture_dof_distance: 0.0, capture_dof_fstop: 0.0,
               playback_show_active_capture_in_space_enabled: false,
               active_mode: XR_VIEWFINDER_MODE_LIVE,
               active_action_live: XR_VIEWFINDER_ACTION_LIVE_LENS,
               active_action_playback: XR_VIEWFINDER_ACTION_PB_BROWSE,
               active_action_confirm: XR_VIEWFINDER_ACTION_CF_CONFIRM }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmXrSessionState {
    pub viewfinder: WmXrViewfinderState,
    pub controllers: Vec<WmXrController>,
}

pub fn wm_xr_viewfinder_get_hand_user_path(settings: &XrSessionSettings) -> Option<&'static str> {
    match settings.viewfinder_hand {
        XR_VIEWFINDER_HAND_LEFT => Some("/user/hand/left"),
        XR_VIEWFINDER_HAND_RIGHT => Some("/user/hand/right"),
        _ => None,
    }
}

pub fn wm_xr_viewfinder_get_controller<'a>(
    settings: &XrSessionSettings, state: &'a WmXrSessionState,
) -> Option<&'a WmXrController> {
    let user_path = wm_xr_viewfinder_get_hand_user_path(settings)?;
    state.controllers.iter()
        .find(|c| c.subaction_path == user_path && c.grip_active)
}

pub fn wm_xr_viewfinder_get_active_mode_str(state: &WmXrSessionState) -> &'static str {
    match state.viewfinder.active_mode {
        XR_VIEWFINDER_MODE_LIVE => "active_action_live",
        XR_VIEWFINDER_MODE_PLAYBACK => "active_action_playback",
        XR_VIEWFINDER_MODE_CONFIRM => "active_action_confirm",
        _ => "",
    }
}

pub fn wm_xr_viewfinder_get_active_action_idx(state: &WmXrSessionState) -> i32 {
    match state.viewfinder.active_mode {
        XR_VIEWFINDER_MODE_LIVE => state.viewfinder.active_action_live,
        XR_VIEWFINDER_MODE_PLAYBACK => state.viewfinder.active_action_playback,
        XR_VIEWFINDER_MODE_CONFIRM => state.viewfinder.active_action_confirm,
        _ => 0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmEvent {
    pub custom: i32,
    pub user_path: String,
}

pub fn wm_xr_viewfinder_operator_event_match_hand(
    settings: &XrSessionSettings, event: &WmEvent) -> bool {
    if !settings.viewfinder_enabled || event.custom != EVT_DATA_XR {
        return false;
    }
    wm_xr_viewfinder_get_hand_user_path(settings)
        .map_or(false, |path| event.user_path == path)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl RectF {
    pub fn size_x(&self) -> f32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> f32 { self.ymax - self.ymin }
    pub fn pad(&self, pad_x: f32, pad_y: f32) -> Self {
        Self { xmin: self.xmin - pad_x, xmax: self.xmax + pad_x,
               ymin: self.ymin - pad_y, ymax: self.ymax + pad_y }
    }
}

/// Width grows from a 4.3-unit minimum by the user scale; height
/// follows the scene render aspect ratio.
pub fn wm_xr_viewfinder_get_rect(
    scene: &Scene, settings: &XrSessionSettings) -> RectF {
    let render_x = scene.render_x as f32 * scene.render_xasp;
    let render_y = scene.render_y as f32 * scene.render_yasp;
    let aspect = if render_x.abs() > f32::EPSILON {
        render_y / render_x
    } else { 1.0 };
    let width = 4.3 + settings.viewfinder_scale;
    let height = width * aspect;
    RectF { xmin: -width / 2.0, xmax: width / 2.0,
            ymin: -height / 2.0, ymax: height / 2.0 }
}

/// User factor 0..1 becomes an overscan factor 1..1.5.
pub fn wm_xr_viewfinder_get_pp_overscan(settings: &XrSessionSettings) -> f32 {
    settings.viewfinder_passepartout_overscan * 0.5 + 1.0
}

fn mul_m4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

fn pose_to_mat(pose: &XrPose) -> Mat4 {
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

fn mat_to_pose(m: &Mat4) -> XrPose {
    // Rotation part assumed orthonormal (grip/capture matrices are).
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
    XrPose { position: [m[3][0], m[3][1], m[3][2]],
             orientation_quat: quat, is_active: true }
}

fn invert_rigid(m: &Mat4) -> Mat4 {
    let mut out = MAT4_IDENTITY;
    for col in 0..3 {
        for row in 0..3 { out[col][row] = m[row][col]; }
    }
    for row in 0..3 {
        out[3][row] = -(out[0][row] * m[3][0]
            + out[1][row] * m[3][1] + out[2][row] * m[3][2]);
    }
    out
}

/// Capture matrix from the chosen controller grip, offset below the
/// grip and pitched to face the user.
pub fn wm_xr_viewfinder_get_capture_mat(
    settings: &XrSessionSettings, state: &WmXrSessionState,
    viewfinder_height: f32,
) -> Option<Mat4> {
    let controller = wm_xr_viewfinder_get_controller(settings, state)?;
    let base_offset = -0.1f32;
    let height_offset = (viewfinder_height / 2.0)
        * WmXrViewfinderState::XR_UI_UNIT_FAC * -1.0;
    let vertical_offset = base_offset + height_offset;
    let mut translate = MAT4_IDENTITY;
    translate[3][2] = vertical_offset;
    // Rotate about X by -90 degrees.
    let mut rotate = MAT4_IDENTITY;
    rotate[1] = [0.0, 0.0, -1.0, 0.0];
    rotate[2] = [0.0, 1.0, 0.0, 0.0];
    Some(mul_m4(&mul_m4(&controller.grip_mat, &translate), &rotate))
}

fn quat_slerp(a: [f32; 4], b: [f32; 4], factor: f32) -> [f32; 4] {
    let mut b = b;
    let mut dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    if dot < 0.0 {
        dot = -dot;
        for v in &mut b { *v = -*v; }
    }
    let mut out = [0.0; 4];
    if dot > 0.9995 {
        for i in 0..4 { out[i] = a[i] + factor * (b[i] - a[i]); }
    } else {
        let theta = dot.clamp(-1.0, 1.0).acos();
        let sin_theta = theta.sin();
        let wa = ((1.0 - factor) * theta).sin() / sin_theta;
        let wb = (factor * theta).sin() / sin_theta;
        for i in 0..4 { out[i] = wa * a[i] + wb * b[i]; }
    }
    let len = out.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len > f32::EPSILON {
        for v in &mut out { *v /= len; }
    }
    out
}

/// Exponential smoothing; resets after a 0.25 s gap (mode switch).
pub fn wm_xr_viewfinder_transform_update_smoothed(
    state: &mut WmXrSessionState, raw_capture_mat: &Mat4, current_time: f64,
) -> Mat4 {
    let raw = mat_to_pose(raw_capture_mat);
    let delta_t = current_time - state.viewfinder.smoothing_delta_t;
    if state.viewfinder.smoothing_delta_t != 0.0 && delta_t < 0.25 {
        let clamped = delta_t.min(0.1) as f32;
        let factor = 1.0 - (-clamped * 25.0).exp();
        for axis in 0..3 {
            let current = state.viewfinder.capture_position[axis];
            state.viewfinder.capture_position[axis] =
                current + factor * (raw.position[axis] - current);
        }
        state.viewfinder.capture_orientation_quat = quat_slerp(
            state.viewfinder.capture_orientation_quat,
            raw.orientation_quat, factor);
    } else {
        state.viewfinder.capture_position = raw.position;
        state.viewfinder.capture_orientation_quat = raw.orientation_quat;
    }
    state.viewfinder.smoothing_delta_t = current_time;
    pose_to_mat(&XrPose {
        position: state.viewfinder.capture_position,
        orientation_quat: state.viewfinder.capture_orientation_quat,
        is_active: true })
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewfinderRender {
    pub viewmat: Mat4,
    pub lens_focal: f32,
    pub dof_enabled: bool,
    pub dof_distance: f32,
    pub dof_fstop: f32,
    pub resolution: i32,
    pub passepartout_overscan: f32,
    pub hide_selection: bool,
    pub hide_controllers: bool,
    pub hide_custom_overlays: bool,
    pub shading_dof: bool,
}

pub fn wm_xr_viewfinder_render_view(
    scene: &Scene, settings: &XrSessionSettings,
    state: &mut WmXrSessionState, current_time: f64,
) -> Option<ViewfinderRender> {
    if !settings.viewfinder_enabled { return None; }
    let (viewmat, lens, dof, dist, fstop, overscan) =
        match state.viewfinder.active_mode {
            XR_VIEWFINDER_MODE_LIVE => {
                let rect = wm_xr_viewfinder_get_rect(scene, settings);
                let raw = wm_xr_viewfinder_get_capture_mat(
                    settings, state, rect.size_y())?;
                let smoothed = wm_xr_viewfinder_transform_update_smoothed(
                    state, &raw, current_time);
                (invert_rigid(&smoothed),
                 state.viewfinder.capture_lens_focal,
                 state.viewfinder.capture_dof_enabled,
                 state.viewfinder.capture_dof_distance,
                 state.viewfinder.capture_dof_fstop,
                 wm_xr_viewfinder_get_pp_overscan(settings))
            }
            XR_VIEWFINDER_MODE_PLAYBACK | XR_VIEWFINDER_MODE_CONFIRM => {
                let capture = wm_xr_location_scouting_get_active_capture(scene)?;
                let pose = wm_xr_location_scouting_capture_to_ghost_pose(&capture);
                (invert_rigid(&pose_to_mat(&pose)), capture.lens_focal,
                 capture.dof_enabled, capture.dof_distance,
                 capture.dof_fstop, 1.0)
            }
            _ => return None,
        };
    Some(ViewfinderRender {
        viewmat, lens_focal: lens, dof_enabled: dof,
        dof_distance: dist, dof_fstop: fstop,
        resolution: WmXrViewfinderState::VIEW_RESOLUTION,
        passepartout_overscan: overscan,
        hide_selection: true, hide_controllers: true,
        hide_custom_overlays: true, shading_dof: true,
    })
}

// --- Labels and draw commands --------------------------------------

pub fn viewfinder_settings_left_label(state: &WmXrSessionState) -> String {
    match state.viewfinder.active_mode {
        XR_VIEWFINDER_MODE_PLAYBACK => format!(
            "Show active capture in space: {}",
            if state.viewfinder.playback_show_active_capture_in_space_enabled {
                "on"
            } else { "off" }),
        XR_VIEWFINDER_MODE_CONFIRM => "Confirm: Delete this shot?".into(),
        _ => String::new(),
    }
}

pub fn viewfinder_settings_right_label(
    scene: &Scene, state: &WmXrSessionState) -> String {
    match state.viewfinder.active_mode {
        XR_VIEWFINDER_MODE_LIVE => format!(
            "{:>3.0}mm   DoF: {}   d: {:<4.1}   f {:<3.1}",
            state.viewfinder.capture_lens_focal,
            if state.viewfinder.capture_dof_enabled { "on " } else { "off" },
            state.viewfinder.capture_dof_distance,
            state.viewfinder.capture_dof_fstop),
        XR_VIEWFINDER_MODE_PLAYBACK | XR_VIEWFINDER_MODE_CONFIRM => {
            let len = scene.vr_captures.as_ref().map_or(0, |c| c.len());
            if len == 0 { return String::new(); }
            let width = if len >= 10 { 2 } else { 1 };
            let pad = if len < 10 { "     " } else { "" };
            format!("{}{:>width$} / {:>width$}", pad,
                    scene.vr_captures_selected + 1, len, width = width)
        }
        _ => String::new(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ViewfinderDrawCommand {
    Background { rect: RectF, outline_rect: RectF, tabs_rect: RectF },
    ViewTexture { rect: RectF },
    BacksideLogo { rect: RectF, color: [f32; 4] },
    Passepartout { rect: RectF, opacity: f32 },
    Crosshair { center: [f32; 2], size: f32, color: [f32; 4] },
    Flash { rect: RectF, alpha: f32 },
    Label { text: String, position: [f32; 2] },
    ModeTabs { position: [f32; 2] },
    ActionEnum { position: [f32; 2], active_action: i32 },
    CaptureCameraGizmo { color: [f32; 4] },
}

pub fn crosshair_color(
    state: &WmXrSessionState, current_time: f64) -> [f32; 4] {
    let delta = current_time - state.viewfinder.last_focus_hit_time;
    if delta < 0.15 {
        if state.viewfinder.last_focus_hit_success {
            [0.0, 1.0, 1.0, 0.8]
        } else {
            [1.0, 0.0, 0.0, 0.8]
        }
    } else {
        [1.0, 1.0, 0.0, 0.8]
    }
}

pub fn flash_alpha(state: &WmXrSessionState, current_time: f64) -> Option<f32> {
    if state.viewfinder.active_mode == XR_VIEWFINDER_MODE_PLAYBACK {
        return None;
    }
    let delta = current_time - state.viewfinder.last_flash_trigger_time;
    if delta < 0.4 {
        Some(0.3 * (1.0 - (delta / 0.4) as f32))
    } else {
        None
    }
}

pub fn wm_xr_viewfinder_draw(
    scene: &Scene, settings: &XrSessionSettings,
    state: &WmXrSessionState, current_time: f64,
) -> Vec<ViewfinderDrawCommand> {
    if !settings.viewfinder_enabled { return Vec::new(); }
    let rect = wm_xr_viewfinder_get_rect(scene, settings);
    if wm_xr_viewfinder_get_capture_mat(settings, state, rect.size_y()).is_none() {
        return Vec::new();
    }
    let background = rect.pad(0.2, 0.6);
    let mut commands = vec![
        ViewfinderDrawCommand::Background {
            rect: background,
            outline_rect: background.pad(0.08, 0.08),
            tabs_rect: RectF { xmin: background.xmin, xmax: background.xmax,
                               ymin: background.ymax - 0.3,
                               ymax: background.ymax + 0.45 },
        },
        ViewfinderDrawCommand::ViewTexture { rect },
        ViewfinderDrawCommand::Passepartout {
            rect, opacity: settings.viewfinder_passepartout_opacity },
    ];
    if settings.viewfinder_crosshair_enabled {
        commands.push(ViewfinderDrawCommand::Crosshair {
            center: [(rect.xmin + rect.xmax) / 2.0,
                     (rect.ymin + rect.ymax) / 2.0],
            size: rect.size_y() * 0.1,
            color: crosshair_color(state, current_time),
        });
    }
    if let Some(alpha) = flash_alpha(state, current_time) {
        commands.push(ViewfinderDrawCommand::Flash { rect, alpha });
    }
    commands.push(ViewfinderDrawCommand::ModeTabs {
        position: [rect.xmin - 0.15, rect.ymax + 0.45] });
    let left = viewfinder_settings_left_label(state);
    if !left.is_empty() {
        commands.push(ViewfinderDrawCommand::Label {
            text: left, position: [rect.xmin + 0.05, rect.ymax + 0.47] });
    }
    let right = viewfinder_settings_right_label(scene, state);
    if !right.is_empty() {
        let x = if state.viewfinder.active_mode == XR_VIEWFINDER_MODE_LIVE {
            rect.xmax - 1.6
        } else {
            rect.xmax - 0.8
        };
        commands.push(ViewfinderDrawCommand::Label {
            text: right, position: [x, rect.ymax + 0.47] });
    }
    commands.push(ViewfinderDrawCommand::ActionEnum {
        position: [rect.xmax - 0.8, rect.ymin - 0.15],
        active_action: wm_xr_viewfinder_get_active_action_idx(state) });
    if wm_xr_location_scouting_is_captures_empty(scene)
        && state.viewfinder.active_mode != XR_VIEWFINDER_MODE_LIVE {
        commands.push(ViewfinderDrawCommand::Label {
            text: "No shots captured yet.".into(), position: [-1.1, 0.1] });
    }
    commands.push(ViewfinderDrawCommand::BacksideLogo {
        rect, color: WmXrViewfinderState::ACCENT_COLOR });
    if state.viewfinder.playback_show_active_capture_in_space_enabled {
        commands.push(ViewfinderDrawCommand::CaptureCameraGizmo {
            color: [0.25, 0.81, 1.0, 1.0] });
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene {
        Scene { vr_captures: Some(vec![XrLocationScoutingCapture::default()]),
                vr_captures_selected: 0, render_x: 1920, render_y: 1080,
                render_xasp: 1.0, render_yasp: 1.0 }
    }
    fn settings_state() -> (XrSessionSettings, WmXrSessionState) {
        let settings = XrSessionSettings {
            viewfinder_enabled: true, viewfinder_crosshair_enabled: true,
            ..Default::default() };
        let state = WmXrSessionState {
            viewfinder: WmXrViewfinderState::default(),
            controllers: vec![WmXrController {
                subaction_path: "/user/hand/left".into(),
                grip_active: true, grip_mat: MAT4_IDENTITY }],
        };
        (settings, state)
    }
    #[test]
    fn captures_and_hand_match() {
        let scene = scene();
        assert!(!wm_xr_location_scouting_is_captures_empty(&scene));
        assert_eq!(wm_xr_location_scouting_get_active_capture(&scene)
            .unwrap().lens_focal, 50.0);
        assert!(wm_xr_location_scouting_is_captures_empty(&Scene::default()));
        let (settings, _state) = settings_state();
        let event = WmEvent { custom: EVT_DATA_XR,
                              user_path: "/user/hand/left".into() };
        assert!(wm_xr_viewfinder_operator_event_match_hand(&settings, &event));
    }
    #[test]
    fn rect_overscan_render_and_draw() {
        let scene = scene();
        let (settings, mut state) = settings_state();
        let rect = wm_xr_viewfinder_get_rect(&scene, &settings);
        assert!((rect.size_x() - 5.3).abs() < 1e-5);
        assert!((rect.size_y() - 5.3 * 1080.0 / 1920.0).abs() < 1e-4);
        assert_eq!(wm_xr_viewfinder_get_pp_overscan(&settings), 1.25);
        let render = wm_xr_viewfinder_render_view(
            &scene, &settings, &mut state, 10.0).unwrap();
        assert_eq!(render.resolution, 800);
        assert!(render.hide_selection && render.shading_dof);
        state.viewfinder.last_flash_trigger_time = 10.0;
        let commands = wm_xr_viewfinder_draw(&scene, &settings, &state, 10.1);
        assert!(commands.iter().any(|c|
            matches!(c, ViewfinderDrawCommand::Flash { .. })));
        assert!(commands.iter().any(|c|
            matches!(c, ViewfinderDrawCommand::Crosshair { .. })));
        assert!(viewfinder_settings_right_label(&scene, &state).contains("mm"));
    }
    #[test]
    fn smoothing_resets_after_gap() {
        let (_settings, mut state) = settings_state();
        let mut mat = MAT4_IDENTITY;
        mat[3][0] = 1.0;
        let _ = wm_xr_viewfinder_transform_update_smoothed(&mut state, &mat, 1.0);
        assert_eq!(state.viewfinder.capture_position[0], 1.0);
        mat[3][0] = 2.0;
        let _ = wm_xr_viewfinder_transform_update_smoothed(&mut state, &mat, 1.05);
        let smoothed = state.viewfinder.capture_position[0];
        assert!(smoothed > 1.0 && smoothed < 2.0);
        let _ = wm_xr_viewfinder_transform_update_smoothed(&mut state, &mat, 5.0);
        assert_eq!(state.viewfinder.capture_position[0], 2.0);
    }
}

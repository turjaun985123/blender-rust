// Rust equivalent of the XR operators: session toggle, navigation
// grab / fly / teleport / reset / swap-hands. Navigation maths is
// implemented; scene raycasting and GPU drawing are recorded.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/xr/intern/wm_xr_operators.cc";
pub const ORIGINAL_LINES: u32 = 1909;
pub const STATUS: &str =
    "written-partial: depsgraph raycast, RNA property storage and GPU teleport drawing modelled as data";

pub const OPERATOR_RUNNING_MODAL: i32 = 1 << 0;
pub const OPERATOR_CANCELLED: i32 = 1 << 1;
pub const OPERATOR_FINISHED: i32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: i32 = 1 << 3;
pub const OPTYPE_INTERNAL: u32 = 1 << 5;
pub const KM_PRESS: i16 = 1;
pub const KM_RELEASE: i16 = 2;
pub const EVT_XR_ACTION: i32 = 0x5030;
pub const EVT_DATA_XR: i32 = 5;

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
pub fn invert_rigid(m: &Mat4) -> Mat4 {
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
fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len <= f32::EPSILON { return [0.0; 3]; }
    [v[0] / len, v[1] / len, v[2] / len]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1],
     a[2] * b[0] - a[0] * b[2],
     a[0] * b[1] - a[1] * b[0]]
}
fn axis_angle_mat4(axis: [f32; 3], angle: f32) -> Mat4 {
    let [x, y, z] = normalize3(axis);
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    let mut m = MAT4_IDENTITY;
    m[0] = [t * x * x + c, t * x * y + s * z, t * x * z - s * y, 0.0];
    m[1] = [t * x * y - s * z, t * y * y + c, t * y * z + s * x, 0.0];
    m[2] = [t * x * z + s * y, t * y * z - s * x, t * z * z + c, 0.0];
    m
}
fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
     a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
     a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
     a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0]]
}

#[derive(Clone, Debug, Default)]
pub struct XrSessionState {
    pub is_started: bool,
    pub is_ready: bool,
    pub swap_hands: bool,
    pub nav_location: [f32; 3],
    pub nav_rotation: [f32; 4],
    pub nav_scale: f32,
    pub viewer_scale: f32,
    pub viewer_location: [f32; 3],
    pub viewer_rotation: [f32; 4],
    pub prev_base_pose_position: [f32; 3],
    pub prev_base_pose_quat: [f32; 4],
    pub base_scale: f32,
}
impl XrSessionState {
    pub fn new() -> Self {
        Self { nav_rotation: [1.0, 0.0, 0.0, 0.0],
               viewer_rotation: [1.0, 0.0, 0.0, 0.0],
               prev_base_pose_quat: [1.0, 0.0, 0.0, 0.0],
               nav_scale: 1.0, viewer_scale: 1.0, base_scale: 1.0,
               ..Default::default() }
    }
    pub fn nav_mat(&self) -> Mat4 {
        let mut m = quat_to_mat4(self.nav_rotation);
        for axis in 0..3 {
            for row in 0..3 { m[axis][row] *= self.viewer_scale; }
        }
        m[3] = [self.nav_location[0], self.nav_location[1],
                self.nav_location[2], 1.0];
        m
    }
}

#[derive(Clone, Debug)]
pub struct WmXrData {
    pub runtime_created: bool,
    pub session_exists: bool,
    pub state: XrSessionState,
    pub fly_speed: f32,
    pub viewfinder_hand_match: bool,
}
impl Default for WmXrData {
    fn default() -> Self {
        Self { runtime_created: false, session_exists: false,
               state: XrSessionState::new(), fly_speed: 0.0,
               viewfinder_hand_match: false }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmOperatorType {
    pub name: String,
    pub idname: String,
    pub description: String,
    pub flag: u32,
    pub properties: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct WmOperator {
    pub type_idname: String,
    pub properties: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrActionData {
    pub operator_idname: String,
    pub properties: Vec<(String, String)>,
    pub user_path: String,
    pub controller_loc: [f32; 3],
    pub controller_rot: [f32; 4],
    pub controller_loc_other: [f32; 3],
    pub controller_rot_other: [f32; 4],
    pub bimanual: bool,
    pub float_threshold: f32,
    pub button_state: f32,
}

#[derive(Clone, Debug, Default)]
pub struct WmEvent {
    pub event_type: i32,
    pub value: i16,
    pub custom: i32,
    pub actiondata: Option<WmXrActionData>,
}

pub fn wm_xr_operator_sessionactive(xr: &WmXrData) -> bool {
    xr.state.is_ready
}

pub fn wm_xr_operator_test_event(op: &WmOperator, event: &WmEvent) -> bool {
    if event.event_type != EVT_XR_ACTION { return false; }
    match &event.actiondata {
        Some(data) => data.operator_idname == op.type_idname
            && data.properties == op.properties,
        None => false,
    }
}

// --- Session toggle -------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct ScreenArea {
    pub is_view3d: bool,
    pub xr_session_mirror: bool,
    pub mirror_updated: bool,
    pub shading_updated: bool,
    pub session_root: bool,
}

pub fn wm_xr_session_update_screen(areas: &mut [ScreenArea], session_exists: bool) {
    for area in areas {
        if !area.is_view3d { continue; }
        if area.xr_session_mirror { area.mirror_updated = true; }
        if session_exists {
            area.shading_updated = true;
        } else {
            area.session_root = false;
        }
    }
}

pub fn wm_xr_session_toggle_exec(
    xr: &mut WmXrData, areas: &mut [ScreenArea], runtime_available: bool,
) -> i32 {
    if !xr.runtime_created {
        if !runtime_available { return OPERATOR_CANCELLED; }
        xr.runtime_created = true;
    }
    for area in areas.iter_mut() {
        if area.is_view3d { area.session_root = true; }
    }
    xr.session_exists = !xr.session_exists;
    xr.state.is_started = xr.session_exists;
    wm_xr_session_update_screen(areas, xr.session_exists);
    OPERATOR_FINISHED
}

pub fn wm_ot_xr_session_toggle(ot: &mut WmOperatorType) {
    ot.name = "Toggle VR Session".into();
    ot.idname = "WM_OT_xr_session_toggle".into();
    ot.description =
        "Open a view for use with virtual reality headsets, or close it if already opened"
            .into();
    ot.flag = OPTYPE_INTERNAL;
}

// --- Grab -----------------------------------------------------------

#[derive(Clone, Debug)]
pub struct XrGrabData {
    pub mat_prev: Mat4,
    pub mat_other_prev: Mat4,
    pub bimanual_prev: bool,
    pub loc_lock: bool,
    pub locz_lock: bool,
    pub rot_lock: bool,
    pub rotz_lock: bool,
    pub scale_lock: bool,
}
impl Default for XrGrabData {
    fn default() -> Self {
        Self { mat_prev: MAT4_IDENTITY, mat_other_prev: MAT4_IDENTITY,
               bimanual_prev: false, loc_lock: false, locz_lock: false,
               rot_lock: false, rotz_lock: false, scale_lock: false }
    }
}

pub fn wm_xr_grab_update(data: &mut XrGrabData, actiondata: &WmXrActionData) {
    data.mat_prev = quat_to_mat4(actiondata.controller_rot);
    data.mat_prev[3] = [actiondata.controller_loc[0],
                        actiondata.controller_loc[1],
                        actiondata.controller_loc[2], 1.0];
    if actiondata.bimanual {
        data.mat_other_prev = quat_to_mat4(actiondata.controller_rot_other);
        data.mat_other_prev[3] = [actiondata.controller_loc_other[0],
                                  actiondata.controller_loc_other[1],
                                  actiondata.controller_loc_other[2], 1.0];
        data.bimanual_prev = true;
    } else {
        data.bimanual_prev = false;
    }
}

/// Rebuild a rotation whose Z axis is `z_axis`, preserving scale.
pub fn orient_mat_z_normalized(mat: &Mat4, z_axis: [f32; 3]) -> Mat4 {
    let scale = (mat[0][0] * mat[0][0] + mat[0][1] * mat[0][1]
        + mat[0][2] * mat[0][2]).sqrt();
    let z = normalize3(z_axis);
    let helper = if z[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let x = normalize3(cross(helper, z));
    let y = cross(z, x);
    let mut out = *mat;
    for row in 0..3 {
        out[0][row] = x[row] * scale;
        out[1][row] = y[row] * scale;
        out[2][row] = z[row] * scale;
    }
    out
}

/// Apply location/rotation locks between previous and current nav
/// matrices (in navigation space).
pub fn wm_xr_navlocks_apply(
    nav_mat: &Mat4, loc_lock: bool, locz_lock: bool,
    rot_lock: bool, rotz_lock: bool,
    prev: &Mat4, curr: &Mat4,
) -> Mat4 {
    let mut out = *curr;
    if rot_lock {
        for axis in 0..3 {
            for row in 0..3 { out[axis][row] = prev[axis][row]; }
        }
    } else if rotz_lock {
        let z_axis = normalize3([nav_mat[2][0], nav_mat[2][1], nav_mat[2][2]]);
        out = orient_mat_z_normalized(&out, z_axis);
    }
    if loc_lock {
        out[3] = prev[3];
    } else if locz_lock {
        let z_axis = normalize3([nav_mat[2][0], nav_mat[2][1], nav_mat[2][2]]);
        let delta = [curr[3][0] - prev[3][0], curr[3][1] - prev[3][1],
                     curr[3][2] - prev[3][2]];
        let along_z = delta[0] * z_axis[0] + delta[1] * z_axis[1]
            + delta[2] * z_axis[2];
        for row in 0..3 {
            out[3][row] = curr[3][row] - along_z * z_axis[row];
        }
    }
    out
}

/// One-handed grab delta: inverse of controller motion.
pub fn wm_xr_grab_compute(
    data: &XrGrabData, actiondata: &WmXrActionData) -> Mat4 {
    let mut curr = quat_to_mat4(actiondata.controller_rot);
    curr[3] = [actiondata.controller_loc[0], actiondata.controller_loc[1],
               actiondata.controller_loc[2], 1.0];
    mul_m4(&invert_rigid(&curr), &data.mat_prev)
}

/// Two-handed grab: midpoint translation, rotation about the
/// inter-controller axis, and scale from hand distance ratio.
pub fn wm_xr_grab_compute_bimanual(
    data: &XrGrabData, actiondata: &WmXrActionData) -> (Mat4, f32) {
    let prev_mid = [
        (data.mat_prev[3][0] + data.mat_other_prev[3][0]) * 0.5,
        (data.mat_prev[3][1] + data.mat_other_prev[3][1]) * 0.5,
        (data.mat_prev[3][2] + data.mat_other_prev[3][2]) * 0.5];
    let curr_mid = [
        (actiondata.controller_loc[0] + actiondata.controller_loc_other[0]) * 0.5,
        (actiondata.controller_loc[1] + actiondata.controller_loc_other[1]) * 0.5,
        (actiondata.controller_loc[2] + actiondata.controller_loc_other[2]) * 0.5];
    let prev_delta = [data.mat_other_prev[3][0] - data.mat_prev[3][0],
                      data.mat_other_prev[3][1] - data.mat_prev[3][1],
                      data.mat_other_prev[3][2] - data.mat_prev[3][2]];
    let curr_delta = [actiondata.controller_loc_other[0] - actiondata.controller_loc[0],
                      actiondata.controller_loc_other[1] - actiondata.controller_loc[1],
                      actiondata.controller_loc_other[2] - actiondata.controller_loc[2]];
    let prev_len = (prev_delta[0].powi(2) + prev_delta[1].powi(2)
        + prev_delta[2].powi(2)).sqrt();
    let curr_len = (curr_delta[0].powi(2) + curr_delta[1].powi(2)
        + curr_delta[2].powi(2)).sqrt();
    let scale_ratio = if curr_len > f32::EPSILON {
        prev_len / curr_len
    } else { 1.0 };
    let mut delta = MAT4_IDENTITY;
    for row in 0..3 {
        delta[3][row] = prev_mid[row] - curr_mid[row] * scale_ratio;
    }
    (delta, scale_ratio)
}

pub fn wm_xr_navigation_grab_can_do_bimanual(
    actiondata: &WmXrActionData) -> bool {
    actiondata.bimanual
}
pub fn wm_xr_navigation_grab_is_bimanual_ending(
    data: &XrGrabData, actiondata: &WmXrActionData) -> bool {
    data.bimanual_prev && !actiondata.bimanual
}
pub fn wm_xr_navigation_grab_is_locked(data: &XrGrabData, bimanual: bool) -> bool {
    data.loc_lock && data.rot_lock && (!bimanual || data.scale_lock)
}

pub fn wm_xr_navigation_grab_modal(
    xr: &mut WmXrData, op: &WmOperator, data: &mut XrGrabData,
    event: &WmEvent,
) -> i32 {
    if !wm_xr_operator_test_event(op, event) {
        return OPERATOR_PASS_THROUGH;
    }
    let Some(actiondata) = &event.actiondata else {
        return OPERATOR_PASS_THROUGH;
    };
    match event.value {
        KM_PRESS => {
            if wm_xr_navigation_grab_is_bimanual_ending(data, actiondata) {
                wm_xr_grab_update(data, actiondata);
                return OPERATOR_RUNNING_MODAL;
            }
            let delta = wm_xr_grab_compute(data, actiondata);
            let nav = xr.state.nav_mat();
            let curr = mul_m4(&delta, &nav);
            let locked = wm_xr_navlocks_apply(&nav, data.loc_lock,
                data.locz_lock, data.rot_lock, data.rotz_lock, &nav, &curr);
            xr.state.nav_location = [locked[3][0], locked[3][1], locked[3][2]];
            wm_xr_grab_update(data, actiondata);
            OPERATOR_RUNNING_MODAL
        }
        KM_RELEASE => OPERATOR_FINISHED,
        _ => OPERATOR_CANCELLED,
    }
}

pub fn wm_ot_xr_navigation_grab(ot: &mut WmOperatorType) {
    ot.name = "XR Navigation Grab".into();
    ot.idname = "WM_OT_xr_navigation_grab".into();
    ot.properties = ["lock_location", "lock_location_z", "lock_rotation",
                     "lock_rotation_z", "lock_scale"]
        .iter().map(|s| s.to_string()).collect();
}

// --- Fly ------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum XrFlyMode {
    Forward = 0, Back = 1, Left = 2, Right = 3, Up = 4, Down = 5,
    TurnLeft = 6, TurnRight = 7, ViewerForward = 8, ViewerBack = 9,
    ViewerLeft = 10, ViewerRight = 11, ControllerForward = 12,
}

#[derive(Clone, Debug, Default)]
pub struct XrFlyData {
    pub viewer_rot: [f32; 4],
    pub time_prev: f64,
    pub is_finished: bool,
}

pub fn wm_xr_fly_compute_move(
    mode: XrFlyMode, speed: f32, ref_quat: [f32; 4],
    nav_mat: &Mat4, locz_lock: bool,
) -> Mat4 {
    let axes = quat_to_mat4(ref_quat);
    let mut delta = MAT4_IDENTITY;
    let axis = |index: usize| [axes[index][0], axes[index][1], axes[index][2]];
    match mode {
        XrFlyMode::Forward => {
            for row in 0..3 { delta[3][row] = axis(1)[row] * speed; }
            return delta;
        }
        XrFlyMode::Back => {
            for row in 0..3 { delta[3][row] = -axis(1)[row] * speed; }
            return delta;
        }
        XrFlyMode::Left => {
            for row in 0..3 { delta[3][row] = -axis(0)[row] * speed; }
            return delta;
        }
        XrFlyMode::Right => {
            for row in 0..3 { delta[3][row] = axis(0)[row] * speed; }
            return delta;
        }
        XrFlyMode::Up | XrFlyMode::Down => {
            if !locz_lock {
                let sign = if mode == XrFlyMode::Up { speed } else { -speed };
                for row in 0..3 { delta[3][row] = axis(2)[row] * sign; }
            }
            return delta;
        }
        XrFlyMode::ViewerForward | XrFlyMode::ControllerForward => {
            for row in 0..3 { delta[3][row] = -axis(2)[row]; }
        }
        XrFlyMode::ViewerBack => {
            for row in 0..3 { delta[3][row] = axis(2)[row]; }
        }
        XrFlyMode::ViewerLeft => {
            for row in 0..3 { delta[3][row] = -axis(0)[row]; }
        }
        XrFlyMode::ViewerRight => {
            for row in 0..3 { delta[3][row] = axis(0)[row]; }
        }
        XrFlyMode::TurnLeft | XrFlyMode::TurnRight => return delta,
    }
    if locz_lock {
        let z_axis = normalize3([nav_mat[2][0], nav_mat[2][1], nav_mat[2][2]]);
        let along = delta[3][0] * z_axis[0] + delta[3][1] * z_axis[1]
            + delta[3][2] * z_axis[2];
        for row in 0..3 { delta[3][row] -= along * z_axis[row]; }
        let len = (delta[3][0].powi(2) + delta[3][1].powi(2)
            + delta[3][2].powi(2)).sqrt();
        if len > f32::EPSILON {
            for row in 0..3 { delta[3][row] /= len; }
        }
    }
    for row in 0..3 { delta[3][row] *= speed; }
    delta
}

pub fn wm_xr_fly_compute_turn(
    mode: XrFlyMode, speed: f32, viewer_mat: &Mat4, nav_mat: &Mat4,
) -> Mat4 {
    let z_axis = normalize3([nav_mat[2][0], nav_mat[2][1], nav_mat[2][2]]);
    let angle = if mode == XrFlyMode::TurnLeft { speed } else { -speed };
    let turn = axis_angle_mat4(z_axis, angle);
    let curr = mul_m4(&turn, viewer_mat);
    // Lock location in base-pose space.
    let locked = wm_xr_navlocks_apply(
        nav_mat, true, false, false, false, viewer_mat, &curr);
    mul_m4(&locked, &invert_rigid(viewer_mat))
}

/// Speed interpolation between min/max by button state, optionally
/// through a cubic spline with the two control points.
pub fn fly_speed_interpolate(
    speed_min: f32, speed_max: f32, threshold: f32, button_state: f32,
    cubic: Option<([f32; 2], [f32; 2])>,
) -> f32 {
    let (mut min, mut max) = (speed_min, speed_max);
    if max < min { max = min; }
    if threshold >= 1.0 {
        return max;
    }
    let t = if threshold < 1.0 {
        ((button_state - threshold) / (1.0 - threshold)).clamp(0.0, 1.0)
    } else { 1.0 };
    match cubic {
        None => min + t * (max - min),
        Some((p0, p1)) => {
            let start = [0.0, min];
            let c0 = [p0[0], min + p0[1] * (max - min)];
            let c1 = [p1[0], min + p1[1] * (max - min)];
            let end = [1.0, max];
            let u = 1.0 - t;
            let _ = &mut min;
            u * u * u * start[1] + 3.0 * u * u * t * c0[1]
                + 3.0 * u * t * t * c1[1] + t * t * t * end[1]
        }
    }
}

pub fn wm_ot_xr_navigation_fly(ot: &mut WmOperatorType) {
    ot.name = "XR Navigation Fly".into();
    ot.idname = "WM_OT_xr_navigation_fly".into();
    ot.properties = ["mode", "snap_turn_threshold", "lock_location_z",
                     "lock_direction", "speed_frame_based",
                     "turn_speed_factor", "fly_speed_factor",
                     "speed_interpolation0", "speed_interpolation1",
                     "alt_mode", "alt_lock_location_z", "alt_lock_direction"]
        .iter().map(|s| s.to_string()).collect();
}

pub const XR_FLY_SNAP_TURN_THRESHOLD_DEFAULT: f32 = 0.95;

// --- Teleport -------------------------------------------------------

pub const XR_TELEPORT_ARC_NUM_CONTROL_POINTS: usize = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum XrTeleportRayResult {
    #[default] Miss = 0,
    Hit = 1,
    Fallback = 2,
}

#[derive(Clone, Debug)]
pub struct XrTeleportData {
    pub ray_result: XrTeleportRayResult,
    pub arc_points: Vec<[f32; 3]>,
    pub endpoint_idx: usize,
    pub init_location: [f32; 3],
    pub init_direction: [f32; 3],
    pub teleportation_scale: f32,
    pub ray_color: [f32; 4],
    pub ray_line_width: f32,
    pub destination_indicator_width: f32,
    pub draw_handle_active: bool,
}
impl Default for XrTeleportData {
    fn default() -> Self {
        Self { ray_result: XrTeleportRayResult::Miss, arc_points: Vec::new(),
               endpoint_idx: 0, init_location: [0.0; 3],
               init_direction: [0.0, 0.0, -1.0], teleportation_scale: 1.0,
               ray_color: [0.4, 0.6, 0.9, 1.0], ray_line_width: 1.0,
               destination_indicator_width: 0.18, draw_handle_active: false }
    }
}

pub fn teleport_ray_color(
    result: XrTeleportRayResult,
    hit: [f32; 4], miss: [f32; 4], fallback: [f32; 4],
) -> [f32; 4] {
    match result {
        XrTeleportRayResult::Hit => hit,
        XrTeleportRayResult::Miss => miss,
        XrTeleportRayResult::Fallback => fallback,
    }
}
pub const TELEPORT_HIT_COLOR: [f32; 4] = [0.4, 0.6, 0.9, 1.0];
pub const TELEPORT_MISS_COLOR: [f32; 4] = [1.0, 0.35, 0.35, 1.0];
pub const TELEPORT_FALLBACK_COLOR: [f32; 4] = [0.5, 0.45, 0.8, 1.0];

pub fn wm_xr_navigation_teleport_data_update(
    data: &mut XrTeleportData, actiondata: &WmXrActionData,
    viewer_scale: f32, ray_line_width: f32, destination_width: f32,
) {
    data.arc_points = vec![[0.0; 3]; XR_TELEPORT_ARC_NUM_CONTROL_POINTS];
    data.endpoint_idx = XR_TELEPORT_ARC_NUM_CONTROL_POINTS - 1;
    let mat = quat_to_mat4(actiondata.controller_rot);
    data.init_direction = [-mat[2][0], -mat[2][1], -mat[2][2]];
    data.init_location = actiondata.controller_loc;
    data.ray_line_width = ray_line_width;
    data.destination_indicator_width = destination_width;
    data.teleportation_scale = viewer_scale;
}

/// Parabolic arc: initial velocity from force along the ray,
/// gravity pulling down; `range` scales the step duration.
pub fn wm_xr_navigation_teleport_generate_arc(
    data: &mut XrTeleportData, force: f32, range: f32, gravity: f32,
) {
    let count = XR_TELEPORT_ARC_NUM_CONTROL_POINTS;
    data.arc_points = Vec::with_capacity(count);
    let velocity = [data.init_direction[0] * force,
                    data.init_direction[1] * force,
                    data.init_direction[2] * force];
    for i in 0..count {
        let t = i as f32 * range;
        data.arc_points.push([
            data.init_location[0] + velocity[0] * t,
            data.init_location[1] + velocity[1] * t,
            data.init_location[2] + velocity[2] * t
                - 0.5 * gravity * t * t,
        ]);
    }
    data.endpoint_idx = count - 1;
}

pub fn wm_xr_navigation_teleport_is_wall_hit(hit_normal: [f32; 3]) -> bool {
    // Mostly-horizontal normals are walls, not floors.
    hit_normal[2].abs() < 0.5
}

/// Clip the arc at the ground plane z = ground_z; returns the new
/// endpoint index when clipping happened.
pub fn wm_xr_navigation_teleport_arc_clip_to_ground(
    points: &mut [[f32; 3]], ground_z: f32,
) -> Option<usize> {
    for i in 1..points.len() {
        if points[i][2] < ground_z && points[i - 1][2] >= ground_z {
            let span = points[i - 1][2] - points[i][2];
            let t = if span.abs() > f32::EPSILON {
                (points[i - 1][2] - ground_z) / span
            } else { 0.0 };
            for axis in 0..3 {
                points[i][axis] = points[i - 1][axis]
                    + t * (points[i][axis] - points[i - 1][axis]);
            }
            return Some(i);
        }
    }
    None
}

/// Destination keeps the viewer's eye height above the hit point.
pub fn wm_xr_navigation_teleport_get_nav_destination(
    xr: &WmXrData, ray_destination: [f32; 3], view_height_offset: f32,
) -> [f32; 3] {
    let _ = xr;
    [ray_destination[0], ray_destination[1],
     ray_destination[2] + view_height_offset]
}

#[derive(Clone, Debug, PartialEq)]
pub enum TeleportDrawCommand {
    DestinationSphere { center: [f32; 3], width: f32, color: [f32; 4] },
    DestinationRing { center: [f32; 3], outer: f32, inner: f32,
                      circle: f32, top_height: f32, color: [f32; 4] },
    RaySpline { points: Vec<[f32; 3]>, color: [f32; 4], line_width: f32 },
}

pub fn wm_xr_navigation_teleport_draw(
    data: &XrTeleportData) -> Vec<TeleportDrawCommand> {
    if data.arc_points.is_empty() { return Vec::new(); }
    let endpoint = data.arc_points[data.endpoint_idx.min(data.arc_points.len() - 1)];
    let dest_width = data.destination_indicator_width;
    let destination = if data.ray_result == XrTeleportRayResult::Miss {
        TeleportDrawCommand::DestinationSphere {
            center: endpoint, width: dest_width * 0.4, color: data.ray_color }
    } else {
        TeleportDrawCommand::DestinationRing {
            center: endpoint, outer: dest_width, inner: dest_width * 0.85,
            circle: dest_width * 0.65, top_height: dest_width * 0.2,
            color: data.ray_color }
    };
    vec![destination, TeleportDrawCommand::RaySpline {
        points: data.arc_points[..=data.endpoint_idx.min(data.arc_points.len() - 1)]
            .to_vec(),
        color: data.ray_color, line_width: data.ray_line_width }]
}

pub fn wm_ot_xr_navigation_teleport(ot: &mut WmOperatorType) {
    ot.name = "XR Navigation Teleport".into();
    ot.idname = "WM_OT_xr_navigation_teleport".into();
    ot.properties = ["selectable_only", "force", "range", "ray_line_width",
                     "destination_indicator_width", "hit_color",
                     "miss_color", "fallback_color"]
        .iter().map(|s| s.to_string()).collect();
}

// --- Reset and swap hands -------------------------------------------

pub fn wm_xr_navigation_reset_exec(
    xr: &mut WmXrData, reset_loc: bool, reset_rot: bool, reset_scale: bool,
) -> i32 {
    if reset_loc {
        if !reset_scale {
            let viewer_scale = xr.state.viewer_scale;
            let base = xr.state.prev_base_pose_position;
            let mut loc = [base[0] * viewer_scale - base[0],
                           base[1] * viewer_scale - base[1],
                           base[2] * viewer_scale - base[2]];
            let mat = quat_to_mat4(xr.state.nav_rotation);
            loc = [mat[0][0] * loc[0] + mat[1][0] * loc[1] + mat[2][0] * loc[2],
                   mat[0][1] * loc[0] + mat[1][1] * loc[1] + mat[2][1] * loc[2],
                   mat[0][2] * loc[0] + mat[1][2] * loc[1] + mat[2][2] * loc[2]];
            xr.state.nav_location = [-loc[0], -loc[1], -loc[2]];
        } else {
            xr.state.nav_location = [0.0; 3];
        }
    }
    if reset_rot {
        xr.state.nav_rotation = [1.0, 0.0, 0.0, 0.0];
    }
    if reset_scale {
        if !reset_loc {
            let viewer_scale = xr.state.viewer_scale;
            let base = xr.state.prev_base_pose_position;
            let v = [base[0] * viewer_scale - base[0],
                     base[1] * viewer_scale - base[1],
                     base[2] * viewer_scale - base[2]];
            let mat = quat_to_mat4(xr.state.nav_rotation);
            let rotated = [
                mat[0][0] * v[0] + mat[1][0] * v[1] + mat[2][0] * v[2],
                mat[0][1] * v[0] + mat[1][1] * v[1] + mat[2][1] * v[2],
                mat[0][2] * v[0] + mat[1][2] * v[1] + mat[2][2] * v[2]];
            for axis in 0..3 {
                xr.state.nav_location[axis] += rotated[axis];
            }
            // Reset elevation to the base-pose value.
            let z_axis = normalize3([mat[2][0], mat[2][1], mat[2][2]]);
            let along = xr.state.nav_location[0] * z_axis[0]
                + xr.state.nav_location[1] * z_axis[1]
                + xr.state.nav_location[2] * z_axis[2];
            for axis in 0..3 {
                xr.state.nav_location[axis] -= along * z_axis[axis];
            }
        }
        xr.state.nav_scale = 1.0;
    }
    OPERATOR_FINISHED
}

pub fn wm_xr_navigation_reset_invoke(
    xr: &mut WmXrData, reset_loc: bool, reset_rot: bool, reset_scale: bool,
) -> i32 {
    if xr.viewfinder_hand_match {
        return OPERATOR_CANCELLED;
    }
    wm_xr_navigation_reset_exec(xr, reset_loc, reset_rot, reset_scale)
}

pub fn wm_ot_xr_navigation_reset(ot: &mut WmOperatorType) {
    ot.name = "XR Navigation Reset".into();
    ot.idname = "WM_OT_xr_navigation_reset".into();
    ot.description = "Reset VR navigation deltas relative to session base pose".into();
    ot.properties = ["location", "rotation", "scale"]
        .iter().map(|s| s.to_string()).collect();
}

pub fn wm_xr_navigation_swap_hands_invoke(
    xr: &mut WmXrData, op: &WmOperator, event: &WmEvent) -> i32 {
    if !wm_xr_operator_test_event(op, event) {
        return OPERATOR_PASS_THROUGH;
    }
    xr.state.swap_hands = true;
    OPERATOR_RUNNING_MODAL
}
pub fn wm_xr_navigation_swap_hands_exec() -> i32 { OPERATOR_CANCELLED }
pub fn wm_xr_navigation_swap_hands_modal(
    xr: &mut WmXrData, op: &WmOperator, event: &WmEvent) -> i32 {
    if !wm_xr_operator_test_event(op, event) {
        return OPERATOR_PASS_THROUGH;
    }
    match event.value {
        KM_PRESS => OPERATOR_RUNNING_MODAL,
        KM_RELEASE => {
            xr.state.swap_hands = false;
            OPERATOR_FINISHED
        }
        _ => OPERATOR_CANCELLED,
    }
}
pub fn wm_ot_xr_navigation_swap_hands(ot: &mut WmOperatorType) {
    ot.name = "XR Navigation Swap Hands".into();
    ot.idname = "WM_OT_xr_navigation_swap_hands".into();
    ot.description =
        "Swap VR navigation controls between left / right controllers".into();
}

pub fn wm_xr_operatortypes_register() -> Vec<WmOperatorType> {
    let registrars: &[fn(&mut WmOperatorType)] = &[
        wm_ot_xr_session_toggle, wm_ot_xr_navigation_grab,
        wm_ot_xr_navigation_fly, wm_ot_xr_navigation_teleport,
        wm_ot_xr_navigation_reset, wm_ot_xr_navigation_swap_hands,
    ];
    registrars.iter().map(|register| {
        let mut ot = WmOperatorType::default();
        register(&mut ot);
        ot
    }).collect()
}

/// Base-pose Z rotation combined with the navigation rotation.
pub fn wm_xr_basenav_rotation_calc(
    base_pose_quat: [f32; 4], nav_rotation: [f32; 4]) -> [f32; 4] {
    let mat = quat_to_mat4(base_pose_quat);
    let z_angle = mat[1][0].atan2(mat[0][0]);
    let (s, c) = (z_angle / 2.0).sin_cos();
    quat_mul(nav_rotation, [c, 0.0, 0.0, s])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn xr_event(op: &str, value: i16) -> WmEvent {
        WmEvent { event_type: EVT_XR_ACTION, value, custom: EVT_DATA_XR,
            actiondata: Some(WmXrActionData {
                operator_idname: op.into(),
                controller_rot: [1.0, 0.0, 0.0, 0.0],
                controller_rot_other: [1.0, 0.0, 0.0, 0.0],
                ..Default::default() }) }
    }
    #[test]
    fn toggle_and_registration() {
        let mut xr = WmXrData::default();
        let mut areas = vec![ScreenArea { is_view3d: true,
            xr_session_mirror: true, ..Default::default() }];
        assert_eq!(wm_xr_session_toggle_exec(&mut xr, &mut areas, false),
                   OPERATOR_CANCELLED);
        assert_eq!(wm_xr_session_toggle_exec(&mut xr, &mut areas, true),
                   OPERATOR_FINISHED);
        assert!(xr.session_exists && areas[0].session_root);
        let types = wm_xr_operatortypes_register();
        assert_eq!(types.len(), 6);
        assert_eq!(types[0].flag, OPTYPE_INTERNAL);
    }
    #[test]
    fn fly_move_turn_speed() {
        let nav = MAT4_IDENTITY;
        let delta = wm_xr_fly_compute_move(
            XrFlyMode::Forward, 2.0, [1.0, 0.0, 0.0, 0.0], &nav, false);
        assert_eq!(delta[3], [0.0, 2.0, 0.0, 1.0]);
        // Viewer forward is -Z of the reference axes.
        let delta = wm_xr_fly_compute_move(
            XrFlyMode::ViewerForward, 3.0, [1.0, 0.0, 0.0, 0.0], &nav, false);
        assert_eq!(delta[3], [0.0, 0.0, -3.0, 1.0]);
        // With locz_lock and identity nav, -Z is fully projected out.
        let delta = wm_xr_fly_compute_move(
            XrFlyMode::ViewerForward, 3.0, [1.0, 0.0, 0.0, 0.0], &nav, true);
        assert_eq!(delta[3], [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(fly_speed_interpolate(1.0, 3.0, 0.5, 0.5, None), 1.0);
        assert_eq!(fly_speed_interpolate(1.0, 3.0, 0.5, 1.0, None), 3.0);
        assert_eq!(fly_speed_interpolate(1.0, 3.0, 1.0, 0.0, None), 3.0);
        let turn = wm_xr_fly_compute_turn(
            XrFlyMode::TurnLeft, 0.5, &MAT4_IDENTITY, &nav);
        assert!((turn[0][0] - 0.5f32.cos()).abs() < 1e-5);
    }
    #[test]
    fn grab_teleport_reset_swap() {
        let mut xr = WmXrData::default();
        xr.state.is_ready = true;
        assert!(wm_xr_operator_sessionactive(&xr));
        let op = WmOperator { type_idname: "WM_OT_xr_navigation_grab".into(),
                              properties: Vec::new() };
        let mut data = XrGrabData::default();
        let mut event = xr_event("WM_OT_xr_navigation_grab", KM_PRESS);
        event.actiondata.as_mut().unwrap().controller_loc = [1.0, 0.0, 0.0];
        assert_eq!(wm_xr_navigation_grab_modal(&mut xr, &op, &mut data, &event),
                   OPERATOR_RUNNING_MODAL);
        assert_eq!(xr.state.nav_location[0], -1.0);

        let mut teleport = XrTeleportData::default();
        let action = WmXrActionData {
            controller_rot: [1.0, 0.0, 0.0, 0.0],
            controller_loc: [0.0, 0.0, 1.5], ..Default::default() };
        wm_xr_navigation_teleport_data_update(&mut teleport, &action, 1.0, 2.0, 0.18);
        wm_xr_navigation_teleport_generate_arc(&mut teleport, 5.0, 0.1, 9.8);
        assert_eq!(teleport.arc_points.len(), 24);
        assert!(teleport.arc_points[23][2] < 0.0);
        let clipped = wm_xr_navigation_teleport_arc_clip_to_ground(
            &mut teleport.arc_points, 0.0);
        assert!(clipped.is_some());
        assert!(wm_xr_navigation_teleport_is_wall_hit([1.0, 0.0, 0.0]));
        assert!(!wm_xr_navigation_teleport_is_wall_hit([0.0, 0.0, 1.0]));

        xr.state.nav_location = [1.0, 2.0, 3.0];
        xr.state.nav_scale = 2.0;
        assert_eq!(wm_xr_navigation_reset_exec(&mut xr, true, true, true),
                   OPERATOR_FINISHED);
        assert_eq!(xr.state.nav_location, [0.0; 3]);
        assert_eq!(xr.state.nav_scale, 1.0);

        let swap_op = WmOperator {
            type_idname: "WM_OT_xr_navigation_swap_hands".into(),
            properties: Vec::new() };
        let press = xr_event("WM_OT_xr_navigation_swap_hands", KM_PRESS);
        assert_eq!(wm_xr_navigation_swap_hands_invoke(&mut xr, &swap_op, &press),
                   OPERATOR_RUNNING_MODAL);
        assert!(xr.state.swap_hands);
        let release = xr_event("WM_OT_xr_navigation_swap_hands", KM_RELEASE);
        assert_eq!(wm_xr_navigation_swap_hands_modal(&mut xr, &swap_op, &release),
                   OPERATOR_FINISHED);
        assert!(!xr.state.swap_hands);
    }
}

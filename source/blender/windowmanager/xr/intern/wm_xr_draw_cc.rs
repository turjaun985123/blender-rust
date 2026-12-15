//! Rust equivalent of XR drawing: pose/matrix conversion, per-eye
//! view/projection matrices, passthrough flag, and controller
//! model/aim draw commands (recorded for a GPU backend).

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/xr/intern/wm_xr_draw.cc";
pub const ORIGINAL_LINES: u32 = 453;
pub const STATUS: &str =
    "written-partial: GPU offscreen/viewport rasterisation recorded as draw commands";

pub const XR_SESSION_USE_POSITION_TRACKING: i32 = 1 << 0;
pub const XR_SESSION_USE_ABSOLUTE_TRACKING: i32 = 1 << 1;
pub const XR_CONTROLLER_DRAW_DARK: i8 = 0;
pub const XR_CONTROLLER_DRAW_LIGHT: i8 = 1;
pub const XR_CONTROLLER_DRAW_DARK_RAY: i8 = 2;
pub const XR_CONTROLLER_DRAW_LIGHT_RAY: i8 = 3;
/// V3D_OFSDRAW_XR_SHOW_PASSTHROUGH stand-in bit.
pub const V3D_OFSDRAW_XR_SHOW_PASSTHROUGH: i8 = 1 << 6;

pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrPose { pub position: [f32; 3], pub orientation_quat: [f32; 4] }
impl Default for XrPose {
    fn default() -> Self {
        Self { position: [0.0; 3], orientation_quat: [1.0, 0.0, 0.0, 0.0] }
    }
}

fn quat_normalized(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len <= f32::EPSILON { return [1.0, 0.0, 0.0, 0.0]; }
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}

fn quat_to_mat4(quat: [f32; 4]) -> Mat4 {
    let [w, x, y, z] = quat_normalized(quat);
    let mut m = MAT4_IDENTITY;
    m[0] = [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z),
            2.0 * (x * z - w * y), 0.0];
    m[1] = [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z + w * x), 0.0];
    m[2] = [2.0 * (x * z + w * y), 2.0 * (y * z - w * x),
            1.0 - 2.0 * (x * x + y * y), 0.0];
    m
}

fn translate_m4(m: &mut Mat4, offset: [f32; 3]) {
    // Column-major convention: translation lives in m[3]; applying a
    // translation on the right rotates the offset by the basis.
    for axis in 0..3 {
        for row in 0..3 {
            m[3][row] += m[axis][row] * offset[axis];
        }
    }
}

pub fn mul_m4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn wm_xr_pose_to_mat(pose: &XrPose) -> Mat4 {
    let mut m = quat_to_mat4(pose.orientation_quat);
    m[3] = [pose.position[0], pose.position[1], pose.position[2], 1.0];
    m
}

pub fn wm_xr_pose_scale_to_mat(pose: &XrPose, scale: f32) -> Mat4 {
    debug_assert!(scale > 0.0);
    let mut m = wm_xr_pose_to_mat(pose);
    for axis in 0..3 {
        for row in 0..3 { m[axis][row] *= scale; }
    }
    m
}

pub fn wm_xr_pose_to_imat(pose: &XrPose) -> Mat4 {
    let q = quat_normalized(pose.orientation_quat);
    let inverse = [q[0], -q[1], -q[2], -q[3]];
    let mut m = quat_to_mat4(inverse);
    translate_m4(&mut m, [-pose.position[0], -pose.position[1], -pose.position[2]]);
    m
}

pub fn wm_xr_pose_scale_to_imat(pose: &XrPose, scale: f32) -> Mat4 {
    debug_assert!(scale > 0.0);
    let q = quat_normalized(pose.orientation_quat);
    let inverse = [q[0], -q[1], -q[2], -q[3]];
    let mut m = quat_to_mat4(inverse);
    let inv_scale = 1.0 / scale;
    for axis in 0..3 {
        for row in 0..3 { m[axis][row] *= inv_scale; }
    }
    translate_m4(&mut m, [-pose.position[0], -pose.position[1], -pose.position[2]]);
    m
}

#[derive(Clone, Copy, Debug, Default)]
pub struct XrFov {
    pub angle_left: f32,
    pub angle_right: f32,
    pub angle_up: f32,
    pub angle_down: f32,
}

pub fn perspective_m4_fov(fov: &XrFov, clip_start: f32, clip_end: f32) -> Mat4 {
    let tan_left = fov.angle_left.tan();
    let tan_right = fov.angle_right.tan();
    let tan_up = fov.angle_up.tan();
    let tan_down = fov.angle_down.tan();
    let width = tan_right - tan_left;
    let height = tan_up - tan_down;
    let mut m = [[0.0f32; 4]; 4];
    if width.abs() <= f32::EPSILON || height.abs() <= f32::EPSILON
        || (clip_end - clip_start).abs() <= f32::EPSILON {
        return MAT4_IDENTITY;
    }
    m[0][0] = 2.0 / width;
    m[1][1] = 2.0 / height;
    m[2][0] = (tan_right + tan_left) / width;
    m[2][1] = (tan_up + tan_down) / height;
    m[2][2] = -(clip_end + clip_start) / (clip_end - clip_start);
    m[2][3] = -1.0;
    m[3][2] = -2.0 * clip_end * clip_start / (clip_end - clip_start);
    m
}

#[derive(Clone, Debug, Default)]
pub struct XrSessionSettings {
    pub flag: i32,
    pub draw_flags: i8,
    pub controller_draw_style: i8,
    pub clip_start: f32,
    pub clip_end: f32,
}

#[derive(Clone, Debug, Default)]
pub struct WmXrDrawData {
    pub base_pose: XrPose,
    pub base_scale: f32,
    pub eye_position_ofs: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct WmXrSessionState {
    pub nav_pose_last_actions_sync: XrPose,
    pub viewer_scale_last_actions_sync: f32,
    pub controllers: Vec<WmXrController>,
    pub vignette_aperture: f32,
}

#[derive(Clone, Debug, Default)]
pub struct GhostXrDrawViewInfo {
    pub view_idx: i32,
    pub width: i32,
    pub height: i32,
    pub eye_pose: XrPose,
    pub local_pose: XrPose,
    pub fov: XrFov,
    pub expects_srgb_buffer: bool,
}

pub fn wm_xr_draw_matrices_create(
    draw_data: &WmXrDrawData, draw_view: &GhostXrDrawViewInfo,
    settings: &XrSessionSettings, state: &WmXrSessionState,
) -> (Mat4, Mat4) {
    let mut eye_pose = draw_view.eye_pose;
    if settings.flag & XR_SESSION_USE_POSITION_TRACKING == 0 {
        for axis in 0..3 {
            eye_pose.position[axis] -= draw_view.local_pose.position[axis];
        }
    }
    if settings.flag & XR_SESSION_USE_ABSOLUTE_TRACKING == 0 {
        for axis in 0..3 {
            eye_pose.position[axis] -= draw_data.eye_position_ofs[axis];
        }
    }
    let eye_inv = wm_xr_pose_to_imat(&eye_pose);
    let base_inv = wm_xr_pose_scale_to_imat(&draw_data.base_pose, draw_data.base_scale);
    let nav_inv = wm_xr_pose_scale_to_imat(
        &state.nav_pose_last_actions_sync, state.viewer_scale_last_actions_sync);
    let viewmat = mul_m4(&mul_m4(&eye_inv, &base_inv), &nav_inv);
    let projmat = perspective_m4_fov(
        &draw_view.fov, settings.clip_start, settings.clip_end);
    (viewmat, projmat)
}

#[derive(Clone, Debug, PartialEq)]
pub struct XrViewDraw {
    pub view_idx: i32,
    pub width: i32,
    pub height: i32,
    pub viewmat: Mat4,
    pub projmat: Mat4,
    pub rect: [i32; 4],
    pub upside_down: bool,
    pub expects_srgb_buffer: bool,
    pub render_viewfinder: bool,
    pub vignette_aperture: f32,
}

/// One eye draw; the viewfinder renders only on the first eye.
pub fn wm_xr_draw_view(
    draw_data: &WmXrDrawData, draw_view: &GhostXrDrawViewInfo,
    settings: &XrSessionSettings, state: &WmXrSessionState,
    needs_upside_down: bool, surface_ready: bool,
) -> Option<XrViewDraw> {
    if !surface_ready { return None; }
    let (viewmat, projmat) =
        wm_xr_draw_matrices_create(draw_data, draw_view, settings, state);
    let mut rect = [0, 0, draw_view.width - 1, draw_view.height - 1];
    if needs_upside_down {
        rect.swap(1, 3);
    }
    Some(XrViewDraw {
        view_idx: draw_view.view_idx,
        width: draw_view.width,
        height: draw_view.height,
        viewmat, projmat, rect,
        upside_down: needs_upside_down,
        expects_srgb_buffer: draw_view.expects_srgb_buffer,
        render_viewfinder: draw_view.view_idx == 0,
        vignette_aperture: state.vignette_aperture,
    })
}

pub fn wm_xr_passthrough_enabled(settings: &XrSessionSettings) -> bool {
    settings.draw_flags & V3D_OFSDRAW_XR_SHOW_PASSTHROUGH != 0
}

pub fn wm_xr_disable_passthrough(settings: &mut XrSessionSettings) -> &'static str {
    settings.draw_flags &= !V3D_OFSDRAW_XR_SHOW_PASSTHROUGH;
    "Passthrough not available"
}

#[derive(Clone, Debug, Default)]
pub struct ControllerModelComponent {
    pub transform: Mat4,
    pub index_offset: u32,
    pub index_count: u32,
    pub vertex_offset: u32,
    pub vertex_count: u32,
}

#[derive(Clone, Debug, Default)]
pub struct ControllerModelData {
    pub count_vertices: u32,
    pub count_indices: u32,
    pub components: Vec<ControllerModelComponent>,
}

/// A model batch exists only with vertices; indices form triangles
/// only when their count is a multiple of three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControllerModelBatch {
    pub vertex_count: u32,
    pub triangle_count: u32,
    pub indexed: bool,
}
pub fn wm_xr_controller_model_batch_create(
    model: &ControllerModelData) -> Option<ControllerModelBatch> {
    if model.count_vertices < 1 { return None; }
    let indexed = model.count_indices > 0 && model.count_indices % 3 == 0;
    Some(ControllerModelBatch {
        vertex_count: model.count_vertices,
        triangle_count: if indexed { model.count_indices / 3 } else { 0 },
        indexed,
    })
}

#[derive(Clone, Debug, Default)]
pub struct WmXrController {
    pub subaction_path: String,
    pub grip_active: bool,
    pub grip_mat: Mat4,
    pub aim_mat: Mat4,
    pub model: Option<ControllerModelData>,
}

pub fn controller_color(style: i8) -> [f32; 4] {
    match style {
        XR_CONTROLLER_DRAW_LIGHT | XR_CONTROLLER_DRAW_LIGHT_RAY =>
            [0.422, 0.438, 0.446, 0.4],
        _ => [0.0, 0.0, 0.0, 0.4],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ControllerDrawCommand {
    Model { subaction_path: String, color: [f32; 4],
            component_ranges: Vec<(u32, u32)> },
    FallbackSphere { subaction_path: String, color: [f32; 4], scale: f32 },
    AimRay { origin: [f32; 3], end: [f32; 3], color: [f32; 4],
             line_width: f32 },
    AimAxes { origin: [f32; 3], ends: [[f32; 3]; 3],
              colors: [[f32; 4]; 3], line_width: f32 },
}

pub fn wm_xr_controller_model_draw(
    settings: &XrSessionSettings, state: &WmXrSessionState,
) -> Vec<ControllerDrawCommand> {
    let color = controller_color(settings.controller_draw_style);
    let mut commands = Vec::new();
    for controller in &state.controllers {
        if !controller.grip_active { continue; }
        let batch = controller.model.as_ref()
            .and_then(wm_xr_controller_model_batch_create);
        match (batch, &controller.model) {
            (Some(batch), Some(model)) if !model.components.is_empty() => {
                let ranges = model.components.iter().map(|component| {
                    if batch.indexed {
                        (component.index_offset, component.index_count)
                    } else {
                        (component.vertex_offset, component.vertex_count)
                    }
                }).collect();
                commands.push(ControllerDrawCommand::Model {
                    subaction_path: controller.subaction_path.clone(),
                    color, component_ranges: ranges });
            }
            _ => commands.push(ControllerDrawCommand::FallbackSphere {
                subaction_path: controller.subaction_path.clone(),
                color, scale: 0.05 }),
        }
    }
    commands
}

pub fn wm_xr_controller_aim_draw(
    settings: &XrSessionSettings, state: &WmXrSessionState, pixelsize: f32,
) -> Vec<ControllerDrawCommand> {
    let draw_ray = matches!(settings.controller_draw_style,
        XR_CONTROLLER_DRAW_DARK_RAY | XR_CONTROLLER_DRAW_LIGHT_RAY);
    let line_width = 3.0 * pixelsize;
    let mut commands = Vec::new();
    for controller in &state.controllers {
        if !controller.grip_active { continue; }
        let mat = &controller.aim_mat;
        let origin = [mat[3][0], mat[3][1], mat[3][2]];
        if draw_ray {
            let scale = settings.clip_end;
            let end = [origin[0] - mat[2][0] * scale,
                       origin[1] - mat[2][1] * scale,
                       origin[2] - mat[2][2] * scale];
            commands.push(ControllerDrawCommand::AimRay {
                origin, end, color: [0.33, 0.33, 1.0, 0.5], line_width });
        } else {
            let scale = 0.01;
            let mut ends = [[0.0; 3]; 3];
            for axis in 0..3 {
                for row in 0..3 {
                    ends[axis][row] = origin[row] + mat[axis][row] * scale;
                }
            }
            commands.push(ControllerDrawCommand::AimAxes {
                origin, ends,
                colors: [[1.0, 51.0 / 255.0, 82.0 / 255.0, 1.0],
                         [139.0 / 255.0, 220.0 / 255.0, 0.0, 1.0],
                         [40.0 / 255.0, 144.0 / 255.0, 1.0, 1.0]],
                line_width });
        }
    }
    commands
}

/// Model + aim + viewfinder, in upstream order (viewfinder flagged).
pub fn wm_xr_draw_controllers(
    settings: &XrSessionSettings, state: &WmXrSessionState, pixelsize: f32,
) -> (Vec<ControllerDrawCommand>, bool) {
    let mut commands = wm_xr_controller_model_draw(settings, state);
    commands.extend(wm_xr_controller_aim_draw(settings, state, pixelsize));
    (commands, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn approx(a: f32, b: f32) -> bool { (a - b).abs() < 1e-5 }
    #[test]
    fn pose_inverse_roundtrip() {
        let pose = XrPose { position: [1.0, -2.0, 0.5],
            orientation_quat: [0.70710678, 0.0, 0.70710678, 0.0] };
        let product = mul_m4(&wm_xr_pose_to_mat(&pose), &wm_xr_pose_to_imat(&pose));
        for col in 0..4 {
            for row in 0..4 {
                assert!(approx(product[col][row], MAT4_IDENTITY[col][row]),
                        "{col},{row}: {}", product[col][row]);
            }
        }
        let scaled = wm_xr_pose_scale_to_mat(&XrPose::default(), 2.0);
        assert_eq!(scaled[0][0], 2.0);
        let inv_scaled = wm_xr_pose_scale_to_imat(&XrPose::default(), 2.0);
        assert_eq!(inv_scaled[0][0], 0.5);
    }
    #[test]
    fn matrices_passthrough_and_controllers() {
        let settings = XrSessionSettings {
            flag: XR_SESSION_USE_POSITION_TRACKING
                | XR_SESSION_USE_ABSOLUTE_TRACKING,
            draw_flags: V3D_OFSDRAW_XR_SHOW_PASSTHROUGH,
            controller_draw_style: XR_CONTROLLER_DRAW_DARK_RAY,
            clip_start: 0.1, clip_end: 100.0 };
        assert!(wm_xr_passthrough_enabled(&settings));
        let mut settings2 = settings.clone();
        assert_eq!(wm_xr_disable_passthrough(&mut settings2),
                   "Passthrough not available");
        assert!(!wm_xr_passthrough_enabled(&settings2));

        let draw_data = WmXrDrawData { base_pose: XrPose::default(),
            base_scale: 1.0, eye_position_ofs: [0.0; 3] };
        let view = GhostXrDrawViewInfo { view_idx: 0, width: 100, height: 50,
            fov: XrFov { angle_left: -0.8, angle_right: 0.8,
                         angle_up: 0.8, angle_down: -0.8 },
            ..Default::default() };
        let mut state = WmXrSessionState {
            viewer_scale_last_actions_sync: 1.0, vignette_aperture: 1.0,
            ..Default::default() };
        let drawn = wm_xr_draw_view(&draw_data, &view, &settings, &state,
                                    true, true).unwrap();
        assert!(drawn.render_viewfinder && drawn.upside_down);
        assert_eq!(drawn.rect, [0, 49, 99, 0]);
        assert!(wm_xr_draw_view(&draw_data, &view, &settings, &state,
                                false, false).is_none());

        state.controllers.push(WmXrController {
            subaction_path: "/user/hand/left".into(), grip_active: true,
            grip_mat: MAT4_IDENTITY, aim_mat: MAT4_IDENTITY, model: None });
        let (commands, viewfinder) =
            wm_xr_draw_controllers(&settings, &state, 1.0);
        assert!(viewfinder);
        assert_eq!(commands.len(), 2);
        assert!(matches!(commands[0],
            ControllerDrawCommand::FallbackSphere { scale, .. } if scale == 0.05));
        assert!(matches!(commands[1],
            ControllerDrawCommand::AimRay { end, .. } if end[2] == -100.0));
        assert!(wm_xr_controller_model_batch_create(
            &ControllerModelData::default()).is_none());
    }
}

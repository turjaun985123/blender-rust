//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_camera.h` (commit 7d892b4e).
//! Camera parameters, viewplane and projection matrix computation.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_camera.h";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written-partial: Camera/Object/Scene reduced to lens/sensor/clip fields; view3d params and multiview matrices simplified to shift/offset math, background images are name/opacity entries";

/// Float rectangle (DNA `rctf`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
pub const CAMERA_PARAM_ZOOM_INIT_CAMOB: f32 = 1.0;
pub const CAMERA_PARAM_ZOOM_INIT_PERSP: f32 = 2.0;
/// Sensor fit modes (DNA `CAMERA_SENSOR_FIT_*`).
pub const CAMERA_SENSOR_FIT_AUTO: i32 = 0;
pub const CAMERA_SENSOR_FIT_HORIZONTAL: i32 = 1;
pub const CAMERA_SENSOR_FIT_VERTICAL: i32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct CameraBgImage {
    pub image_name: String,
    pub alpha: f32,
    pub depth: i8,
    pub flag: i8,
}
impl Default for CameraBgImage {
    fn default() -> Self { Self { image_name: String::new(), alpha: 0.5, depth: 0, flag: 0 } }
}
#[derive(Clone, Debug)]
pub struct Camera {
    pub name: String,
    pub is_ortho: bool,
    pub lens: f32,
    pub ortho_scale: f32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub sensor_fit: i32,
    pub shiftx: f32,
    pub shifty: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub dof_focus_distance: f32,
    pub bg_images: Vec<CameraBgImage>,
}
impl Default for Camera {
    fn default() -> Self {
        Self { name: String::new(), is_ortho: false, lens: 50.0, ortho_scale: 7.314,
            sensor_x: 36.0, sensor_y: 24.0, sensor_fit: CAMERA_SENSOR_FIT_AUTO,
            shiftx: 0.0, shifty: 0.0, clip_start: 0.1, clip_end: 1000.0,
            dof_focus_distance: 10.0, bg_images: Vec::new() }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub camera: Option<Camera>,
    pub loc: [f32; 3],
    pub scale: [f32; 3],
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub cameras: Vec<Camera> }
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub render_resolution: [i32; 2],
    pub render_aspect: [f32; 2],
    pub border: Rctf,
    pub use_border: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub multiview_eye_separation: f32,
    pub multiview_convergence_distance: f32,
    pub multiview_convergence_mode: i8,
    pub is_stereo: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct View3d { pub is_camera_view: bool, pub lens: f32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct RegionView3d {
    pub is_persp: bool,
    pub view_zoom: f32,
    pub view_roll: f32,
    pub view_offset: [f32; 2],
}

pub fn bke_camera_add(bmain: &mut Main, name: &str) -> usize {
    bmain.cameras.push(Camera { name: name.to_owned(), ..Default::default() });
    bmain.cameras.len() - 1
}
pub fn bke_camera_object_dof_distance(ob: &Object) -> f32 {
    ob.camera.as_ref().map(|c| c.dof_focus_distance).unwrap_or(0.0)
}
/// Resolve AUTO sensor fit from the frame size.
pub fn bke_camera_sensor_fit(sensor_fit: i32, sizex: f32, sizey: f32) -> i32 {
    if sensor_fit == CAMERA_SENSOR_FIT_AUTO {
        if sizex >= sizey { CAMERA_SENSOR_FIT_HORIZONTAL } else { CAMERA_SENSOR_FIT_VERTICAL }
    } else { sensor_fit }
}
pub fn bke_camera_sensor_size(sensor_fit: i32, sensor_x: f32, sensor_y: f32) -> f32 {
    match sensor_fit {
        CAMERA_SENSOR_FIT_VERTICAL => sensor_y,
        _ => sensor_x,
    }
}
/// Frame size for a window and frame aspect (y/x).
pub fn bke_camera_frame_size(winx: f32, winy: f32, frame_aspect: f32) -> [f32; 2] {
    if frame_aspect <= 0.0 { return [winx, winy]; }
    if winy / winx.max(1.0) > frame_aspect {
        [winx, winx * frame_aspect]
    } else {
        [winy / frame_aspect, winy]
    }
}
/// Computed camera parameters for drawing/rendering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraParams {
    pub is_ortho: bool,
    pub is_flipped_x: bool,
    pub lens: f32,
    pub ortho_scale: f32,
    pub zoom: f32,
    pub roll: f32,
    pub shiftx: f32,
    pub shifty: f32,
    pub offsetx: f32,
    pub offsety: f32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub sensor_fit: i32,
    /// Aspect override (y-over-x) resolving sensor fit/framing in
    /// place of the view rect; only for frame-in-view drawing.
    /// Never set for rendering.
    pub use_aspect_override: bool,
    pub aspect_override: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub ycor: f32,
    pub viewdx: f32,
    pub viewdy: f32,
    pub viewplane: Rctf,
    /// Column-major projection matrix.
    pub winmat: [[f32; 4]; 4],
}
impl Default for CameraParams {
    fn default() -> Self {
        Self { is_ortho: false, is_flipped_x: false, lens: 0.0, ortho_scale: 1.0,
            zoom: 1.0, roll: 0.0, shiftx: 0.0, shifty: 0.0, offsetx: 0.0, offsety: 0.0,
            sensor_x: 0.0, sensor_y: 0.0, sensor_fit: 0,
            use_aspect_override: false, aspect_override: 0.0,
            clip_start: 0.1, clip_end: 100.0, ycor: 0.0, viewdx: 0.0, viewdy: 0.0,
            viewplane: Rctf::default(), winmat: [[0.0; 4]; 4] }
    }
}
pub fn bke_camera_params_init(params: &mut CameraParams) { *params = CameraParams::default(); }
pub fn bke_camera_params_from_object(params: &mut CameraParams, cam_ob: &Object) {
    bke_camera_params_init(params);
    if let Some(cam) = &cam_ob.camera {
        params.is_ortho = cam.is_ortho;
        params.lens = cam.lens;
        params.ortho_scale = cam.ortho_scale;
        params.sensor_x = cam.sensor_x;
        params.sensor_y = cam.sensor_y;
        params.sensor_fit = cam.sensor_fit;
        params.shiftx = cam.shiftx;
        params.shifty = cam.shifty;
        params.clip_start = cam.clip_start;
        params.clip_end = cam.clip_end;
        params.zoom = CAMERA_PARAM_ZOOM_INIT_CAMOB;
    }
    params.is_flipped_x = cam_ob.scale[0] < 0.0;
}
pub fn bke_camera_params_from_view3d(
    params: &mut CameraParams, _depsgraph: &Depsgraph, v3d: &View3d, rv3d: &RegionView3d,
) {
    bke_camera_params_init(params);
    params.is_ortho = !rv3d.is_persp;
    params.lens = if v3d.lens > 0.0 { v3d.lens } else { 50.0 };
    params.sensor_x = 36.0;
    params.sensor_y = 24.0;
    params.zoom = if v3d.is_camera_view { CAMERA_PARAM_ZOOM_INIT_CAMOB } else { CAMERA_PARAM_ZOOM_INIT_PERSP };
    params.roll = rv3d.view_roll;
    params.offsetx = rv3d.view_offset[0];
    params.offsety = rv3d.view_offset[1];
}
/// Compute the viewplane for a window size and pixel aspect.
pub fn bke_camera_params_compute_viewplane(
    params: &mut CameraParams, winx: i32, winy: i32, aspx: f32, aspy: f32,
) {
    let (winx, winy) = (winx.max(1) as f32, winy.max(1) as f32);
    let frame_aspect = if params.use_aspect_override && params.aspect_override > 0.0 {
        params.aspect_override
    } else {
        (winy * aspy) / (winx * aspx)
    };
    params.ycor = aspy / aspx;
    let sensor_fit = bke_camera_sensor_fit(params.sensor_fit, winx, winy);
    let sensor_size = bke_camera_sensor_size(sensor_fit, params.sensor_x, params.sensor_y);
    let (mut viewfac, mut sensor_aspect) = (0.0, 1.0);
    if params.is_ortho {
        viewfac = params.ortho_scale * params.zoom;
        sensor_aspect = 1.0;
    } else if params.lens > 0.0 && sensor_size > 0.0 {
        viewfac = params.lens * params.zoom / sensor_size;
        sensor_aspect = if sensor_fit == CAMERA_SENSOR_FIT_VERTICAL {
            params.sensor_x / params.sensor_y.max(1e-6)
        } else { 1.0 };
    }
    let _ = sensor_aspect;
    // Viewplane extents in camera space (z = -1 plane upstream scale).
    let half_w = if params.is_ortho { viewfac * 0.5 } else { 0.5 / viewfac.max(1e-6) };
    let half_h = half_w * frame_aspect;
    let shiftx = params.shiftx * (2.0 * half_w) + params.offsetx;
    let shifty = params.shifty * (2.0 * half_h) + params.offsety;
    params.viewplane = Rctf {
        xmin: -half_w + shiftx, xmax: half_w + shiftx,
        ymin: -half_h + shifty, ymax: half_h + shifty,
    };
    params.viewdx = params.viewplane.xmax - params.viewplane.xmin;
    params.viewdy = params.viewplane.ymax - params.viewplane.ymin;
}
pub fn bke_camera_params_crop_viewplane(viewplane: &mut Rctf, winx: i32, winy: i32, region: &Rcti) {
    let (winx, winy) = (winx.max(1) as f32, winy.max(1) as f32);
    let dx = viewplane.xmax - viewplane.xmin;
    let dy = viewplane.ymax - viewplane.ymin;
    viewplane.xmax = viewplane.xmin + dx * region.xmax as f32 / winx;
    viewplane.xmin += dx * region.xmin as f32 / winx;
    viewplane.ymax = viewplane.ymin + dy * region.ymax as f32 / winy;
    viewplane.ymin += dy * region.ymin as f32 / winy;
}
/// Rotate/flip a viewplane offset by camera roll.
pub fn bke_camera_viewplane_offset_transform(roll: f32, is_flipped_x: bool, offset: [f32; 2]) -> [f32; 2] {
    let x = if is_flipped_x { -offset[0] } else { offset[0] };
    let (sin, cos) = roll.sin_cos();
    [x * cos - offset[1] * sin, x * sin + offset[1] * cos]
}
/// Compute the projection matrix from the viewplane.
pub fn bke_camera_params_compute_matrix(params: &mut CameraParams) {
    let vp = params.viewplane;
    let (near, far) = (params.clip_start, params.clip_end);
    let mut m = [[0.0f32; 4]; 4];
    if params.is_ortho {
        m[0][0] = 2.0 / (vp.xmax - vp.xmin);
        m[1][1] = 2.0 / (vp.ymax - vp.ymin);
        m[2][2] = -2.0 / (far - near);
        m[3][0] = -(vp.xmax + vp.xmin) / (vp.xmax - vp.xmin);
        m[3][1] = -(vp.ymax + vp.ymin) / (vp.ymax - vp.ymin);
        m[3][2] = -(far + near) / (far - near);
        m[3][3] = 1.0;
    } else {
        m[0][0] = 2.0 * near / (vp.xmax - vp.xmin);
        m[1][1] = 2.0 * near / (vp.ymax - vp.ymin);
        m[2][0] = (vp.xmax + vp.xmin) / (vp.xmax - vp.xmin);
        m[2][1] = (vp.ymax + vp.ymin) / (vp.ymax - vp.ymin);
        m[2][2] = -(far + near) / (far - near);
        m[2][3] = -1.0;
        m[3][2] = -2.0 * far * near / (far - near);
    }
    if params.is_flipped_x { m[0][0] = -m[0][0]; }
    params.winmat = m;
}
/// Camera view border in normalized view coordinates.
pub fn bke_camera_view_border(
    scene: &Scene, _depsgraph: &Depsgraph, _v3d: &View3d, rv3d: &RegionView3d,
    winx: i32, winy: i32, no_shift: bool, no_zoom: bool, _no_roll: bool,
) -> Rctf {
    let aspect = (scene.render_resolution[1] as f32 * scene.render_aspect[1])
        / (scene.render_resolution[0].max(1) as f32 * scene.render_aspect[0]);
    let frame = bke_camera_frame_size(winx as f32, winy as f32, aspect);
    let zoom = if no_zoom { 1.0 } else { rv3d.view_zoom.max(1e-6) };
    let w = frame[0] / winx.max(1) as f32 * zoom;
    let h = frame[1] / winy.max(1) as f32 * zoom;
    let (ox, oy) = if no_shift { (0.0, 0.0) } else { (rv3d.view_offset[0], rv3d.view_offset[1]) };
    Rctf { xmin: 0.5 - w * 0.5 + ox, xmax: 0.5 + w * 0.5 + ox,
           ymin: 0.5 - h * 0.5 + oy, ymax: 0.5 + h * 0.5 + oy }
}
pub fn bke_camera_view_render_border(
    scene: &Scene, depsgraph: &Depsgraph, v3d: &View3d, rv3d: &RegionView3d,
    winx: i32, winy: i32,
) -> Option<(Rctf, Rctf)> {
    if !scene.use_border { return None; }
    let border = bke_camera_view_border(scene, depsgraph, v3d, rv3d, winx, winy, false, false, false);
    let dx = border.xmax - border.xmin;
    let dy = border.ymax - border.ymin;
    let cropped = Rctf {
        xmin: border.xmin + dx * scene.border.xmin,
        xmax: border.xmin + dx * scene.border.xmax,
        ymin: border.ymin + dy * scene.border.ymin,
        ymax: border.ymin + dy * scene.border.ymax,
    };
    Some((cropped, border))
}
/// Camera frame corners in camera space (drawsize-scaled).
pub fn bke_camera_view_frame_ex(
    scene: &Scene, camera: &Camera, drawsize: f32, _do_clip: bool, scale: [f32; 3],
) -> ([f32; 2], [f32; 2], f32, [[f32; 3]; 4]) {
    let aspect = (scene.render_resolution[1] as f32 * scene.render_aspect[1])
        / (scene.render_resolution[0].max(1) as f32 * scene.render_aspect[0]);
    let sensor_fit = bke_camera_sensor_fit(camera.sensor_fit,
        scene.render_resolution[0] as f32, scene.render_resolution[1] as f32);
    let sensor_size = bke_camera_sensor_size(sensor_fit, camera.sensor_x, camera.sensor_y);
    let half_w = if camera.is_ortho {
        camera.ortho_scale * 0.5
    } else {
        drawsize * sensor_size * 0.5 / camera.lens.max(1e-6)
    };
    let half_h = half_w * aspect;
    let shift = [camera.shiftx * 2.0 * half_w, camera.shifty * 2.0 * half_h];
    let z = if camera.is_ortho { 0.0 } else { -drawsize };
    let corners = [
        [-half_w + shift[0], -half_h + shift[1], z],
        [half_w + shift[0], -half_h + shift[1], z],
        [half_w + shift[0], half_h + shift[1], z],
        [-half_w + shift[0], half_h + shift[1], z],
    ].map(|c| [c[0] * scale[0], c[1] * scale[1], c[2] * scale[2]]);
    ([1.0, aspect], shift, drawsize, corners)
}
pub fn bke_camera_view_frame(scene: &Scene, camera: &Camera) -> [[f32; 3]; 4] {
    bke_camera_view_frame_ex(scene, camera, 1.0, false, [1.0; 3]).3
}
/// Fit camera frame to scene bounds: returns (location, scale,
/// clip_start, clip_end) or `None` without a camera.
pub fn bke_camera_view_frame_fit_to_scene(
    _depsgraph: &Depsgraph, _scene: &Scene, camera_ob: &Object,
    bounds_min: [f32; 3], bounds_max: [f32; 3],
) -> Option<([f32; 3], f32, f32, f32)> {
    let cam = camera_ob.camera.as_ref()?;
    let center = [0, 1, 2].map(|i| (bounds_min[i] + bounds_max[i]) * 0.5);
    let radius = (0..3).map(|i| (bounds_max[i] - bounds_min[i]) * 0.5)
        .fold(0.0f32, f32::max).max(1e-6);
    let dist = if cam.is_ortho { radius * 2.0 } else {
        radius * cam.lens / (cam.sensor_x * 0.5).max(1e-6)
    };
    Some((center, radius, (dist - radius).max(0.01), dist + radius))
}
pub fn bke_camera_view_frame_fit_to_coords(
    _depsgraph: &Depsgraph, cos: &[[f32; 3]], camera_ob: &Object,
) -> Option<([f32; 3], f32)> {
    if cos.is_empty() || camera_ob.camera.is_none() { return None; }
    let mut lo = cos[0];
    let mut hi = cos[0];
    for co in cos {
        for i in 0..3 { lo[i] = lo[i].min(co[i]); hi[i] = hi[i].max(co[i]); }
    }
    let center = [0, 1, 2].map(|i| (lo[i] + hi[i]) * 0.5);
    let scale = (0..3).map(|i| hi[i] - lo[i]).fold(0.0f32, f32::max);
    Some((center, scale))
}
/// Camera object to render `viewname` with (multiview).
pub fn bke_camera_multiview_render<'a>(
    _bmain: &Main, _scene: &Scene, camera: &'a Object, _viewname: &str,
) -> Option<&'a Object> {
    camera.camera.as_ref().map(|_| camera)
}
fn stereo_offset(rd: &RenderData, is_left: bool) -> f32 {
    let half = rd.multiview_eye_separation * 0.5;
    if is_left { -half } else { half }
}
pub fn bke_camera_multiview_view_matrix(rd: &RenderData, _camera: &Object, is_left: bool) -> [[f32; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 { m[i][i] = 1.0; }
    m[3][0] = -stereo_offset(rd, is_left);
    m
}
pub fn bke_camera_multiview_model_matrix(rd: &RenderData, camera: &Object, viewname: &str) -> [[f32; 4]; 4] {
    let is_left = viewname != "right";
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 { m[i][i] = 1.0; }
    m[3][0] = camera.loc[0] + stereo_offset(rd, is_left);
    m[3][1] = camera.loc[1];
    m[3][2] = camera.loc[2];
    m
}
pub fn bke_camera_multiview_model_matrix_scaled(rd: &RenderData, camera: &Object, viewname: &str) -> [[f32; 4]; 4] {
    let mut m = bke_camera_multiview_model_matrix(rd, camera, viewname);
    for i in 0..3 { m[i][i] = camera.scale[i]; }
    m
}
pub fn bke_camera_multiview_window_matrix(rd: &RenderData, camera: &Object, viewname: &str) -> [[f32; 4]; 4] {
    let mut params = CameraParams::default();
    bke_camera_multiview_params(rd, &mut params, camera, viewname);
    bke_camera_params_compute_viewplane(&mut params, 1920, 1080, 1.0, 1.0);
    bke_camera_params_compute_matrix(&mut params);
    params.winmat
}
pub fn bke_camera_multiview_shift_x(rd: &RenderData, camera: &Object, viewname: &str) -> f32 {
    let Some(cam) = &camera.camera else { return 0.0 };
    if cam.is_ortho || rd.multiview_convergence_distance <= 0.0 { return cam.shiftx; }
    let is_left = viewname != "right";
    cam.shiftx + stereo_offset(rd, is_left) * cam.lens
        / (rd.multiview_convergence_distance * cam.sensor_x.max(1e-6))
}
pub fn bke_camera_multiview_params(rd: &RenderData, params: &mut CameraParams, camera: &Object, viewname: &str) {
    bke_camera_params_from_object(params, camera);
    params.shiftx = bke_camera_multiview_shift_x(rd, camera, viewname);
}
pub fn bke_camera_multiview_spherical_stereo(rd: &RenderData, camera: &Object) -> bool {
    rd.is_stereo && camera.camera.as_ref().map(|c| !c.is_ortho).unwrap_or(false)
}
/// Add a background image; returns its index.
pub fn bke_camera_background_image_new(cam: &mut Camera) -> usize {
    cam.bg_images.push(CameraBgImage::default());
    cam.bg_images.len() - 1
}
pub fn bke_camera_background_image_copy(bgpic_src: &CameraBgImage, _flag: i32) -> CameraBgImage {
    bgpic_src.clone()
}
pub fn bke_camera_background_image_remove(cam: &mut Camera, index: usize) {
    if index < cam.bg_images.len() { cam.bg_images.remove(index); }
}
pub fn bke_camera_background_image_clear(cam: &mut Camera) { cam.bg_images.clear(); }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sensor_and_viewplane() {
        assert_eq!(bke_camera_sensor_fit(CAMERA_SENSOR_FIT_AUTO, 1920.0, 1080.0),
            CAMERA_SENSOR_FIT_HORIZONTAL);
        assert_eq!(bke_camera_sensor_size(CAMERA_SENSOR_FIT_VERTICAL, 36.0, 24.0), 24.0);
        let ob = Object { camera: Some(Camera::default()), scale: [1.0; 3], ..Default::default() };
        let mut params = CameraParams::default();
        bke_camera_params_from_object(&mut params, &ob);
        bke_camera_params_compute_viewplane(&mut params, 1920, 1080, 1.0, 1.0);
        assert!(params.viewdx > 0.0 && params.viewdy > 0.0);
        bke_camera_params_compute_matrix(&mut params);
        assert!(params.winmat[0][0] > 0.0);
        assert_eq!(params.winmat[2][3], -1.0);
        let scene = Scene { render_resolution: [1920, 1080], render_aspect: [1.0, 1.0],
            ..Default::default() };
        let frame = bke_camera_view_frame(&scene, &Camera::default());
        assert!(frame[1][0] > frame[0][0]);
    }
}

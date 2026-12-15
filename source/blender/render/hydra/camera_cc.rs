//! Conversion of `source/blender/render/hydra/camera.cc`: building a
//! Hydra GfCamera from Blender camera parameters — sensor fit, aperture
//! and lens-shift computation with border, roll and flip, plus DoF data.
//! CameraParams gathering from DNA is a stand-in struct; the aperture /
//! shift math follows upstream.

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/camera.cc";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str =
    "written-partial: DNA camera/view3d and pxr::GfCamera are stand-ins; aperture/shift math is real";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection { Perspective, Orthographic }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorFit { Auto, Horizontal, Vertical }

#[derive(Clone, Copy, Debug)]
pub struct GfCamera {
    pub projection: Projection,
    pub clipping_range: [f32; 2],
    pub focal_length: f32,
    pub horizontal_aperture: f32,
    pub vertical_aperture: f32,
    pub horizontal_aperture_offset: f32,
    pub vertical_aperture_offset: f32,
    pub transform: [[f64; 4]; 4],
    pub focus_distance: f32,
    pub f_stop: f32,
}

/// Stand-in for BKE CameraParams.
#[derive(Clone, Copy, Debug)]
pub struct CameraParams {
    pub is_ortho: bool,
    pub clip_start: f32,
    pub clip_end: f32,
    pub lens: f32,
    pub sensor_fit: SensorFit,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub ortho_scale: f32,
    pub zoom: f32,
    pub shiftx: f32,
    pub shifty: f32,
    pub offsetx: f32,
    pub offsety: f32,
    pub roll: f32,
    pub is_flipped_x: bool,
    pub use_aspect_override: bool,
    pub aspect_override: f32,
}
impl Default for CameraParams {
    fn default() -> Self {
        CameraParams { is_ortho: false, clip_start: 0.1, clip_end: 1000.0,
            lens: 50.0, sensor_fit: SensorFit::Auto, sensor_x: 36.0,
            sensor_y: 24.0, ortho_scale: 7.314, zoom: 1.0,
            shiftx: 0.0, shifty: 0.0, offsetx: 0.0, offsety: 0.0,
            roll: 0.0, is_flipped_x: false, use_aspect_override: false,
            aspect_override: 1.0 }
    }
}

pub fn sensor_size(fit: SensorFit, sensor_x: f32, sensor_y: f32) -> f32 {
    match fit {
        SensorFit::Vertical => sensor_y,
        _ => sensor_x,
    }
}
/// Horizontal fit when forced, or auto with a landscape frame.
pub fn sensor_fit_horizontal(fit: SensorFit, frame_aspect_y_over_x: f32) -> bool {
    match fit {
        SensorFit::Horizontal => true,
        SensorFit::Vertical => false,
        SensorFit::Auto => frame_aspect_y_over_x <= 1.0,
    }
}
/// Frame size in "sensor units": the longer side spans the sensor.
pub fn frame_size(res_x: f32, res_y: f32, frame_aspect: f32) -> [f32; 2] {
    // Mirrors BKE_camera_frame_size: fit res into aspect box.
    let aspect = if frame_aspect == 0.0 { res_y / res_x.max(1.0) } else { frame_aspect };
    if res_x * aspect >= res_y {
        [res_x, res_x * aspect]
    } else {
        [res_y / aspect.max(1e-6), res_y]
    }
}

/// Rotate/flip a pixel-space shift by camera roll and x-flip.
pub fn viewplane_offset_transform(roll: f32, flipped_x: bool, shift: [f32; 2]) -> [f32; 2] {
    let x = if flipped_x { -shift[0] } else { shift[0] };
    let (s, c) = roll.sin_cos();
    [x * c - shift[1] * s, x * s + shift[1] * c]
}

pub fn gf_matrix_from_transform(m: &[[f32; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = m[i][j] as f64;
        }
    }
    out
}

/// Invert an affine 4x4 (view matrix -> camera transform).
pub fn affine_inverse(m: &[[f64; 4]; 4]) -> [[f64; 4]; 4] {
    // Rows are basis vectors + translation in Blender/Gf convention.
    let (a, b, c) = (m[0], m[1], m[2]);
    let det = a[0] * (b[1] * c[2] - b[2] * c[1])
        - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0]);
    if det.abs() < 1e-12 {
        return [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    }
    let inv_det = 1.0 / det;
    let mut r = [[0.0; 4]; 4];
    r[0][0] = (b[1] * c[2] - b[2] * c[1]) * inv_det;
    r[0][1] = (a[2] * c[1] - a[1] * c[2]) * inv_det;
    r[0][2] = (a[1] * b[2] - a[2] * b[1]) * inv_det;
    r[1][0] = (b[2] * c[0] - b[0] * c[2]) * inv_det;
    r[1][1] = (a[0] * c[2] - a[2] * c[0]) * inv_det;
    r[1][2] = (a[2] * b[0] - a[0] * b[2]) * inv_det;
    r[2][0] = (b[0] * c[1] - b[1] * c[0]) * inv_det;
    r[2][1] = (a[1] * c[0] - a[0] * c[1]) * inv_det;
    r[2][2] = (a[0] * b[1] - a[1] * b[0]) * inv_det;
    // Transpose for row-vector convention and solve translation.
    let rt = [[r[0][0], r[1][0], r[2][0], 0.0],
              [r[0][1], r[1][1], r[2][1], 0.0],
              [r[0][2], r[1][2], r[2][2], 0.0],
              [0.0, 0.0, 0.0, 1.0]];
    let t = m[3];
    let mut out = rt;
    for j in 0..3 {
        out[3][j] = -(t[0] * rt[0][j] + t[1] * rt[1][j] + t[2] * rt[2][j]);
    }
    out
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DofData {
    pub is_camera_object: bool,
    pub enabled: bool,
    pub focus_distance: f32,
    pub aperture_fstop: f32,
}
/// Fill DoF: focus distance in world units; f-stop scaled by 100 because
/// GfCamera focal length is in tenths of a world unit.
pub fn gf_camera_fill_dof_data(dof: &DofData, camera: &mut GfCamera) {
    if !dof.is_camera_object || !dof.enabled { return; }
    camera.focus_distance = dof.focus_distance;
    camera.f_stop = dof.aperture_fstop * 100.0;
}

/// Core conversion shared by viewport and object overloads.
/// `border` is (x, y, width, height) in frame fractions.
pub fn gf_camera_from_params(params: &CameraParams, res: [i32; 2],
                             border: [f32; 4]) -> GfCamera {
    let (res_x, res_y) = (res[0].max(1) as f32, res[1].max(1) as f32);
    let b_pos = [border[0], border[1]];
    let b_size = [border[2].max(1e-6), border[3].max(1e-6)];
    let sensor = sensor_size(params.sensor_fit, params.sensor_x, params.sensor_y);
    let frame_aspect = if params.use_aspect_override {
        params.aspect_override
    } else {
        res_y / res_x
    };
    let horizontal_fit = sensor_fit_horizontal(params.sensor_fit, frame_aspect);
    let fsize = frame_size(res_x, res_y, frame_aspect);
    let frame_fit = if horizontal_fit { res_x / fsize[0] } else { res_y / fsize[1] };
    let sensor_scale = if horizontal_fit {
        [1.0, res_y / res_x]
    } else {
        [res_x / res_y, 1.0]
    };
    let base = if params.is_ortho { params.ortho_scale } else { sensor };
    let mut aperture = [base * sensor_scale[0] * b_size[0],
                        base * sensor_scale[1] * b_size[1]];
    aperture[0] *= params.zoom * frame_fit;
    aperture[1] *= params.zoom * frame_fit;
    if params.is_ortho {
        aperture[0] *= 10.0;
        aperture[1] *= 10.0;
    }
    let mut lens_shift = [params.shiftx / frame_fit / sensor_scale[0] + params.offsetx,
                          params.shifty / frame_fit / sensor_scale[1] + params.offsety];
    let shift_px = viewplane_offset_transform(
        params.roll, params.is_flipped_x,
        [lens_shift[0] * res_x, lens_shift[1] * res_y]);
    lens_shift = [shift_px[0] / res_x, shift_px[1] / res_y];
    lens_shift[0] = (lens_shift[0] + b_pos[0] + b_size[0] * 0.5 - 0.5) / b_size[0];
    lens_shift[1] = (lens_shift[1] + b_pos[1] + b_size[1] * 0.5 - 0.5) / b_size[1];
    GfCamera {
        projection: if params.is_ortho { Projection::Orthographic }
                    else { Projection::Perspective },
        clipping_range: [params.clip_start, params.clip_end],
        focal_length: params.lens,
        horizontal_aperture: aperture[0],
        vertical_aperture: aperture[1],
        horizontal_aperture_offset: lens_shift[0] * aperture[0],
        vertical_aperture_offset: lens_shift[1] * aperture[1],
        transform: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
        focus_distance: 0.0, f_stop: 0.0,
    }
}

/// Viewport overload: transform is the inverse view matrix; DoF only in
/// active camera view.
pub fn gf_camera_viewport(params: &CameraParams, region_size: [i32; 2],
                          border: [f32; 4], view_matrix: &[[f32; 4]; 4],
                          in_camera_view: bool, dof: &DofData) -> GfCamera {
    let mut camera = gf_camera_from_params(params, region_size, border);
    camera.transform = affine_inverse(&gf_matrix_from_transform(view_matrix));
    if in_camera_view {
        gf_camera_fill_dof_data(dof, &mut camera);
    }
    camera
}

/// Object overload: transform is the camera object's world matrix.
pub fn gf_camera_object(params: &CameraParams, res: [i32; 2],
                        border: [f32; 4], object_to_world: &[[f32; 4]; 4],
                        dof: &DofData) -> GfCamera {
    let mut camera = gf_camera_from_params(params, res, border);
    camera.transform = gf_matrix_from_transform(object_to_world);
    gf_camera_fill_dof_data(dof, &mut camera);
    camera
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn landscape_perspective_aperture() {
        let cam = gf_camera_from_params(&CameraParams::default(),
                                        [1920, 1080], [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(cam.projection, Projection::Perspective);
        assert!((cam.horizontal_aperture - 36.0).abs() < 0.01);
        assert!((cam.vertical_aperture - 36.0 * 1080.0 / 1920.0).abs() < 0.01);
        assert!(cam.horizontal_aperture_offset.abs() < 1e-4);
    }
    #[test]
    fn border_shrinks_aperture_and_shifts() {
        let cam = gf_camera_from_params(&CameraParams::default(),
                                        [1000, 1000], [0.0, 0.0, 0.5, 1.0]);
        assert!((cam.horizontal_aperture - 18.0).abs() < 0.01);
        // Border centre left of frame centre => negative offset.
        assert!(cam.horizontal_aperture_offset < 0.0);
    }
    #[test]
    fn ortho_aperture_in_tenths_and_dof_scale() {
        let params = CameraParams { is_ortho: true, ortho_scale: 10.0,
                                    ..Default::default() };
        let dof = DofData { is_camera_object: true, enabled: true,
                            focus_distance: 5.0, aperture_fstop: 2.8 };
        let ident = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let cam = gf_camera_object(&params, [1000, 1000], [0.0, 0.0, 1.0, 1.0],
                                   &ident, &dof);
        assert!((cam.horizontal_aperture - 100.0).abs() < 0.01);
        assert_eq!(cam.focus_distance, 5.0);
        assert!((cam.f_stop - 280.0).abs() < 0.01);
    }
    #[test]
    fn affine_inverse_roundtrip_translation() {
        let m = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                 [0.0, 0.0, 1.0, 0.0], [3.0, -2.0, 5.0, 1.0]];
        let inv = affine_inverse(&m);
        assert_eq!(inv[3], [-3.0, 2.0, -5.0, 1.0]);
    }
}

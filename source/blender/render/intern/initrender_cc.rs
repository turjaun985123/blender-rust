//! Conversion of `source/blender/render/intern/initrender.cc`: camera
//! selection and the window/view-plane matrices derived from it. The
//! projection maths (perspective with shift, orthographic, overscan
//! expansion, aspect fitting) is implemented over stand-in camera data.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/initrender.cc";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str =
    "written-partial: scene/camera lookup is a stand-in, matrix maths is real";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraType { Perspective, Orthographic, Panoramic }

#[derive(Clone, Debug)]
pub struct Camera {
    pub name: String,
    pub cam_type: CameraType,
    pub lens: f32,          // mm
    pub sensor_width: f32,  // mm
    pub sensor_height: f32,
    pub sensor_fit: SensorFit,
    pub ortho_scale: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub shift_x: f32,
    pub shift_y: f32,
    pub model_matrix: [[f32; 4]; 4], // column-major world matrix
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorFit { Horizontal, Vertical, Auto }

impl Default for Camera {
    fn default() -> Self {
        Self {
            name: "Camera".into(), cam_type: CameraType::Perspective,
            lens: 50.0, sensor_width: 36.0, sensor_height: 24.0,
            sensor_fit: SensorFit::Auto, ortho_scale: 6.0,
            clip_start: 0.1, clip_end: 100.0, shift_x: 0.0, shift_y: 0.0,
            model_matrix: identity(),
        }
    }
}

pub fn identity() -> [[f32; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 { m[i][i] = 1.0; }
    m
}

#[derive(Clone, Debug, Default)]
pub struct Render {
    pub scene_camera: Option<Camera>,
    pub camera_override: Option<Camera>,
    pub winx: i32,
    pub winy: i32,
    pub disprect: [i32; 4],
    pub viewplane: [f32; 4],
    pub winmat: [[f32; 4]; 4],
    pub clip_start: f32,
    pub clip_end: f32,
    pub pixel_aspect_x: f32,
    pub pixel_aspect_y: f32,
}

/// `RE_GetCamera`: the override wins over the scene camera.
pub fn re_get_camera(re: &Render) -> Option<&Camera> {
    re.camera_override.as_ref().or(re.scene_camera.as_ref())
}

pub fn re_set_override_camera(re: &mut Render, cam: Option<Camera>) {
    re.camera_override = cam;
}

/// `RE_SetCamera`: adopt the camera and refresh clip distances.
pub fn re_set_camera(re: &mut Render, cam: Camera) {
    re.clip_start = cam.clip_start.max(0.001);
    re.clip_end = cam.clip_end.max(re.clip_start + 0.001);
    re.scene_camera = Some(cam);
    if let Some(cam) = re_get_camera(re).cloned() {
        re.winmat = re_get_camera_window(re, &cam);
    }
}

/// Half-extents of the view plane at unit distance (perspective) or in
/// world units (ortho), honouring sensor fit and pixel aspect.
pub fn view_plane_half_extents(re: &Render, cam: &Camera) -> (f32, f32) {
    let aspect = (re.winx.max(1) as f32 * re.pixel_aspect_x.max(0.001))
        / (re.winy.max(1) as f32 * re.pixel_aspect_y.max(0.001));
    match cam.cam_type {
        CameraType::Orthographic => {
            let horizontal = matches!(cam.sensor_fit, SensorFit::Horizontal)
                || (matches!(cam.sensor_fit, SensorFit::Auto) && aspect >= 1.0);
            if horizontal {
                (cam.ortho_scale / 2.0, cam.ortho_scale / 2.0 / aspect)
            } else {
                (cam.ortho_scale / 2.0 * aspect, cam.ortho_scale / 2.0)
            }
        }
        _ => {
            // tan(half fov) from lens and the fitted sensor dimension.
            let horizontal = matches!(cam.sensor_fit, SensorFit::Horizontal)
                || (matches!(cam.sensor_fit, SensorFit::Auto) && aspect >= 1.0);
            if horizontal {
                let hx = cam.sensor_width / (2.0 * cam.lens.max(0.001));
                (hx, hx / aspect)
            } else {
                let hy = cam.sensor_height / (2.0 * cam.lens.max(0.001));
                (hy * aspect, hy)
            }
        }
    }
}

/// `RE_GetViewPlane`: view plane rect (with shift) and display rect.
pub fn re_get_view_plane(re: &Render) -> ([f32; 4], [i32; 4]) {
    let disprect = if re.disprect[2] > re.disprect[0] {
        re.disprect
    } else {
        [0, re.winx, 0, re.winy]
    };
    let Some(cam) = re_get_camera(re) else {
        return ([-1.0, 1.0, -1.0, 1.0], disprect);
    };
    let (hx, hy) = view_plane_half_extents(re, cam);
    let shift_x = cam.shift_x * 2.0 * hx;
    let shift_y = cam.shift_y * 2.0 * hy;
    // Border/crop: shrink the plane to the display rect fraction.
    let fx0 = disprect[0] as f32 / re.winx.max(1) as f32;
    let fx1 = disprect[1] as f32 / re.winx.max(1) as f32;
    let fy0 = disprect[2] as f32 / re.winy.max(1) as f32;
    let fy1 = disprect[3] as f32 / re.winy.max(1) as f32;
    let plane = [
        -hx + shift_x + fx0 * 2.0 * hx,
        -hx + shift_x + fx1 * 2.0 * hx,
        -hy + shift_y + fy0 * 2.0 * hy,
        -hy + shift_y + fy1 * 2.0 * hy,
    ];
    (plane, disprect)
}

/// Window matrix from a view plane, shared by plain and overscan paths.
pub fn window_matrix(is_ortho: bool, plane: [f32; 4], clip_start: f32, clip_end: f32)
    -> [[f32; 4]; 4]
{
    let mut m = [[0.0; 4]; 4];
    let (l, r, b, t) = (plane[0], plane[1], plane[2], plane[3]);
    let (n, f) = (clip_start.max(0.001), clip_end.max(clip_start + 0.001));
    if is_ortho {
        m[0][0] = 2.0 / (r - l);
        m[1][1] = 2.0 / (t - b);
        m[2][2] = -2.0 / (f - n);
        m[3][0] = -(r + l) / (r - l);
        m[3][1] = -(t + b) / (t - b);
        m[3][2] = -(f + n) / (f - n);
        m[3][3] = 1.0;
    } else {
        m[0][0] = 2.0 * n / (r - l);
        m[1][1] = 2.0 * n / (t - b);
        m[2][0] = (r + l) / (r - l);
        m[2][1] = (t + b) / (t - b);
        m[2][2] = -(f + n) / (f - n);
        m[2][3] = -1.0;
        m[3][2] = -2.0 * f * n / (f - n);
    }
    m
}

/// `RE_GetCameraWindow`.
pub fn re_get_camera_window(re: &Render, cam: &Camera) -> [[f32; 4]; 4] {
    let (plane, _) = re_get_view_plane(re);
    // View plane is at unit distance; scale to the near plane for persp.
    let plane = if cam.cam_type == CameraType::Orthographic {
        plane
    } else {
        let n = re.clip_start.max(0.001);
        [plane[0] * n, plane[1] * n, plane[2] * n, plane[3] * n]
    };
    window_matrix(cam.cam_type == CameraType::Orthographic, plane,
                  re.clip_start, re.clip_end)
}

/// `RE_GetWindowMatrixWithOverscan`: expand the plane by a fraction of
/// its size on every side (compositor overscan), then build the matrix.
pub fn re_get_window_matrix_with_overscan(
    is_ortho: bool, plane: [f32; 4], overscan: f32, clip_start: f32, clip_end: f32,
) -> [[f32; 4]; 4] {
    let dx = (plane[1] - plane[0]) * overscan.max(0.0);
    let dy = (plane[3] - plane[2]) * overscan.max(0.0);
    let expanded = [plane[0] - dx, plane[1] + dx, plane[2] - dy, plane[3] + dy];
    window_matrix(is_ortho, expanded, clip_start, clip_end)
}

pub fn re_get_camera_window_with_overscan(re: &Render, overscan: f32) -> [[f32; 4]; 4] {
    let Some(cam) = re_get_camera(re) else { return identity(); };
    let (plane, _) = re_get_view_plane(re);
    let plane = if cam.cam_type == CameraType::Orthographic {
        plane
    } else {
        let n = re.clip_start.max(0.001);
        [plane[0] * n, plane[1] * n, plane[2] * n, plane[3] * n]
    };
    re_get_window_matrix_with_overscan(
        cam.cam_type == CameraType::Orthographic, plane, overscan,
        re.clip_start, re.clip_end)
}

/// `RE_GetCameraModelMatrix`: camera world matrix with the Blender
/// camera convention (looking down -Z, Y up) already in the stand-in.
pub fn re_get_camera_model_matrix(cam: &Camera) -> [[f32; 4]; 4] {
    cam.model_matrix
}

/// Project a camera-space point; returns NDC or `None` behind the camera.
pub fn project_point(winmat: &[[f32; 4]; 4], p: [f32; 3]) -> Option<[f32; 3]> {
    let mut clip = [0.0; 4];
    for row in 0..4 {
        clip[row] = winmat[0][row] * p[0] + winmat[1][row] * p[1]
            + winmat[2][row] * p[2] + winmat[3][row];
    }
    if clip[3].abs() < f32::EPSILON { return None; }
    Some([clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_with(cam: Camera) -> Render {
        let mut re = Render { winx: 1920, winy: 1080,
                              pixel_aspect_x: 1.0, pixel_aspect_y: 1.0,
                              ..Default::default() };
        re_set_camera(&mut re, cam);
        re
    }

    #[test]
    fn override_wins() {
        let mut re = render_with(Camera::default());
        let mut other = Camera::default();
        other.name = "Override".into();
        re_set_override_camera(&mut re, Some(other));
        assert_eq!(re_get_camera(&re).unwrap().name, "Override");
        re_set_override_camera(&mut re, None);
        assert_eq!(re_get_camera(&re).unwrap().name, "Camera");
    }

    #[test]
    fn perspective_projects_centre_and_edges() {
        let re = render_with(Camera::default());
        let m = re.winmat;
        let centre = project_point(&m, [0.0, 0.0, -5.0]).unwrap();
        assert!(centre[0].abs() < 1e-5 && centre[1].abs() < 1e-5);
        assert!(centre[2] > -1.0 && centre[2] < 1.0);
        // Right edge at the near-scaled half width maps near x = 1.
        let (hx, _) = view_plane_half_extents(&re, re_get_camera(&re).unwrap());
        let edge = project_point(&m, [hx * 5.0, 0.0, -5.0]).unwrap();
        assert!((edge[0] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn ortho_and_overscan() {
        let mut cam = Camera::default();
        cam.cam_type = CameraType::Orthographic;
        cam.ortho_scale = 10.0;
        let re = render_with(cam);
        let p = project_point(&re.winmat, [5.0, 0.0, -5.0]).unwrap();
        assert!((p[0] - 1.0).abs() < 1e-4);
        // Overscan shrinks the projected position toward the centre.
        let over = re_get_camera_window_with_overscan(&re, 0.1);
        let p2 = project_point(&over, [5.0, 0.0, -5.0]).unwrap();
        assert!(p2[0] < p[0] && p2[0] > 0.8);
    }

    #[test]
    fn shift_moves_projection() {
        let mut cam = Camera::default();
        cam.shift_x = 0.25;
        let re = render_with(cam);
        let centre = project_point(&re.winmat, [0.0, 0.0, -5.0]).unwrap();
        assert!(centre[0] < -0.4); // plane shifted right, image moves left
    }
}

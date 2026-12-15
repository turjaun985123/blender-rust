//! Rust mirror of `engines/eevee/eevee_camera.cc`.
//! CPU-mirror: panoramic view-mask logic, camera type/overscan init,
//! sync parameter derivation, bound sphere, crop/overscan matrices.
//! Matrix inversion and render-window queries are stand-in inputs.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_camera.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 504;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: RE/BKE window-matrix queries and matrix inversion are stand-in inputs, not computed";

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4x4 = [f32; 16];
pub const IDENTITY4: Float4x4 = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum CameraType {
    Persp = 0, Ortho = 1, PanoEquirect = 2, PanoEquisolid = 3,
    PanoEquidistant = 4, PanoMirror = 5, PanoEquiangularCubemapFace = 6,
    PanoFisheyeLensPolynomial = 7, PanoCentralCylindrical = 8,
}

impl CameraType {
    pub fn is_panoramic(self) -> bool { self as u32 > CameraType::Ortho as u32 }
}

/// DNA camera type / panorama type stand-ins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnaCameraKind { Persp, Ortho, Pano }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnaPanoramaKind {
    Equirectangular, EquiangularCubemapFace, FisheyeEquidistant,
    FisheyeEquisolid, FisheyeLensPolynomial, CentralCylindrical, MirrorBall,
}

/// Cubemap faces needed by a panoramic projection (cubeface order;
/// FRONT/BACK alias NEG_Z/POS_Z).
pub mod panoramic_bits {
    pub const POS_X: u32 = 1 << 0;
    pub const NEG_X: u32 = 1 << 1;
    pub const POS_Y: u32 = 1 << 2;
    pub const NEG_Y: u32 = 1 << 3;
    pub const BACK: u32 = 1 << 4;
    pub const FRONT: u32 = 1 << 5;
    pub const ALL: u32 = (1 << 6) - 1;
    pub const SIDES: u32 = POS_X | NEG_X | POS_Y | NEG_Y;
}
use panoramic_bits as bits;

/// Fields of shared CameraData this file reads/writes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraData {
    pub camera_type: CameraType,
    pub uv_scale: Float2,
    pub uv_bias: Float2,
    pub equirect_scale: Float2,
    pub equirect_scale_inv: Float2,
    pub equirect_bias: Float2,
    pub fisheye_fov: f32,
    pub fisheye_lens: f32,
    pub fisheye_sensor: Float2,
    pub fisheye_polynomial_bias: f32,
    pub fisheye_polynomial_coefficients: [f32; 4],
    pub central_cylindrical_range: [f32; 4],
    pub panoramic_view_overscan: f32,
    pub panoramic_view_mask: u32,
    pub panoramic_front_face_extent: f32,
    pub clip_near: f32,
    pub clip_far: f32,
    pub screen_diagonal_length: f32,
    pub viewinv_location: Float3,
    pub initialized: bool,
}

impl Default for CameraData {
    fn default() -> Self {
        Self { camera_type: CameraType::Persp, uv_scale: [1.0, 1.0],
            uv_bias: [0.0, 0.0], equirect_scale: [0.0, 0.0],
            equirect_scale_inv: [0.0, 0.0], equirect_bias: [0.0, 0.0],
            fisheye_fov: 0.0, fisheye_lens: 0.0, fisheye_sensor: [0.0, 0.0],
            fisheye_polynomial_bias: 0.0,
            fisheye_polynomial_coefficients: [0.0; 4],
            central_cylindrical_range: [0.0; 4],
            panoramic_view_overscan: 1.0, panoramic_view_mask: bits::FRONT,
            panoramic_front_face_extent: 1.0, clip_near: 0.0, clip_far: 0.0,
            screen_diagonal_length: 0.0, viewinv_location: [0.0; 3],
            initialized: false }
    }
}

pub fn panoramic_fisheye_view_mask(cam: &CameraData) -> u32 {
    let angle_epsilon = 1.0e-4f32;
    let half_fov = cam.fisheye_fov * 0.5;
    let mut mask = bits::FRONT;
    if half_fov >= FRAC_PI_4 - angle_epsilon { mask |= bits::SIDES; }
    if half_fov >= PI - SQRT_2.atan() - angle_epsilon { mask |= bits::BACK; }
    mask
}

/// True if tan(theta) >= 1 somewhere in [lo, hi].
pub fn tan_range_reaches_one(theta_lo: f32, theta_hi: f32) -> bool {
    debug_assert!(theta_lo <= theta_hi);
    let inv_period = 1.0 / (2.0 * FRAC_PI_2);
    let min_k = ((theta_lo - FRAC_PI_2) * inv_period).ceil();
    let max_k = ((theta_hi - FRAC_PI_4) * inv_period).floor();
    min_k <= max_k
}

pub fn tan_range_reaches_minus_one(theta_lo: f32, theta_hi: f32) -> bool {
    tan_range_reaches_one(-theta_hi, -theta_lo)
}

pub fn panoramic_equiangular_cubemap_face_view_mask(cam: &CameraData) -> u32 {
    let lo = [cam.uv_bias[0].min(cam.uv_bias[0] + cam.uv_scale[0]),
              cam.uv_bias[1].min(cam.uv_bias[1] + cam.uv_scale[1])];
    let hi = [cam.uv_bias[0].max(cam.uv_bias[0] + cam.uv_scale[0]),
              cam.uv_bias[1].max(cam.uv_bias[1] + cam.uv_scale[1])];
    let alpha_lo = (0.5 - hi[0]) * FRAC_PI_2;
    let alpha_hi = (0.5 - lo[0]) * FRAC_PI_2;
    let beta_lo = (lo[1] - 0.5) * FRAC_PI_2;
    let beta_hi = (hi[1] - 0.5) * FRAC_PI_2;
    let mut mask = bits::FRONT;
    if tan_range_reaches_one(alpha_lo, alpha_hi) { mask |= bits::NEG_X; }
    if tan_range_reaches_minus_one(alpha_lo, alpha_hi) { mask |= bits::POS_X; }
    if tan_range_reaches_one(beta_lo, beta_hi) { mask |= bits::POS_Y; }
    if tan_range_reaches_minus_one(beta_lo, beta_hi) { mask |= bits::NEG_Y; }
    mask
}

pub fn panoramic_view_mask(cam: &CameraData) -> u32 {
    match cam.camera_type {
        CameraType::PanoEquiangularCubemapFace =>
            panoramic_equiangular_cubemap_face_view_mask(cam),
        CameraType::PanoEquidistant | CameraType::PanoEquisolid
        | CameraType::PanoFisheyeLensPolynomial =>
            panoramic_fisheye_view_mask(cam),
        CameraType::PanoEquirect | CameraType::PanoCentralCylindrical
        | CameraType::PanoMirror => bits::ALL,
        _ => bits::FRONT,
    }
}

/// Panoramic camera space of Cycles (columns of the returned matrix).
pub fn panoramic_camera_from_view(camera_type: CameraType) -> Float4x4 {
    let mut m = IDENTITY4;
    let cols: [[f32; 3]; 3] = if camera_type == CameraType::PanoMirror {
        // X right, Y backward, Z up.
        [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]]
    } else {
        // X forward, Y left, Z up.
        [[0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
    };
    for c in 0..3 { for r in 0..3 { m[c * 4 + r] = cols[c][r]; } }
    m
}

pub fn panoramic_front_face_extent(cam: &CameraData) -> f32 {
    match cam.camera_type {
        CameraType::PanoEquidistant | CameraType::PanoEquisolid
        | CameraType::PanoFisheyeLensPolynomial => {
            let half_fov = cam.fisheye_fov * 0.5;
            if half_fov < FRAC_PI_4 { half_fov.tan() } else { 1.0 }
        }
        _ => 1.0,
    }
}

/// Inputs to `Camera::init`.
#[derive(Debug, Clone, Copy)]
pub struct InitInputs {
    pub camera_object: Option<(DnaCameraKind, DnaPanoramaKind)>,
    /// Viewport view present and perspective?
    pub drw_view_is_persp: Option<bool>,
    pub overscan_enabled: bool,
    pub overscan_percent: f32,
    pub has_view_or_render: bool,
    pub camera_orig_object: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct Camera {
    pub data: CameraData,
    pub bound_center: Float3,
    pub bound_radius: f32,
    pub overscan: f32,
    pub overscan_changed: bool,
    pub is_camera_object: bool,
    last_camera_object: Option<u64>,
    pub camera_changed: bool,
}

impl Camera {
    pub fn new() -> Self { Self { overscan: -1.0, ..Self::default() } }
    pub fn is_panoramic(&self) -> bool { self.data.camera_type.is_panoramic() }
    pub fn is_orthographic(&self) -> bool {
        self.data.camera_type == CameraType::Ortho
    }
    pub fn is_perspective(&self) -> bool {
        self.data.camera_type == CameraType::Persp
    }

    pub fn init(&mut self, input: &InitInputs) {
        self.data.camera_type = match input.camera_object {
            Some((DnaCameraKind::Ortho, _)) => CameraType::Ortho,
            Some((DnaCameraKind::Pano, pano)) => match pano {
                DnaPanoramaKind::EquiangularCubemapFace =>
                    CameraType::PanoEquiangularCubemapFace,
                DnaPanoramaKind::FisheyeEquidistant => CameraType::PanoEquidistant,
                DnaPanoramaKind::FisheyeEquisolid => CameraType::PanoEquisolid,
                DnaPanoramaKind::FisheyeLensPolynomial =>
                    CameraType::PanoFisheyeLensPolynomial,
                DnaPanoramaKind::CentralCylindrical =>
                    CameraType::PanoCentralCylindrical,
                DnaPanoramaKind::MirrorBall => CameraType::PanoMirror,
                DnaPanoramaKind::Equirectangular => CameraType::PanoEquirect,
            },
            Some((DnaCameraKind::Persp, _)) => CameraType::Persp,
            None => match input.drw_view_is_persp {
                Some(true) => CameraType::Persp,
                Some(false) => CameraType::Ortho,
                None => CameraType::Persp, // light-probe baking
            },
        };
        let overscan = if input.overscan_enabled && input.has_view_or_render {
            input.overscan_percent / 100.0
        } else { 0.0 };
        self.overscan_changed = self.overscan != overscan;
        self.overscan = overscan;
        self.camera_changed = self.last_camera_object != input.camera_orig_object;
        self.last_camera_object = input.camera_orig_object;
    }

    /// UV scale/bias derivation at the start of `sync`.
    pub fn sync_uv(&mut self, display_extent: [i32; 2], film_extent: [i32; 2],
        film_offset: [i32; 2], film_overscan_px: i32,
        viewcamtexcofac: Option<[f32; 4]>) {
        let mut uv_min = [0.0f32, 0.0];
        let mut uv_size = [display_extent[0] as f32, display_extent[1] as f32];
        if let Some(fac) = viewcamtexcofac {
            let scale = [fac[0], fac[1]];
            let bias = [fac[2], fac[3]];
            uv_min = [-bias[0] * display_extent[0] as f32 / scale[0],
                      -bias[1] * display_extent[1] as f32 / scale[1]];
            uv_size = [display_extent[0] as f32 / scale[0],
                       display_extent[1] as f32 / scale[1]];
        }
        self.data.uv_scale = [
            (film_extent[0] + film_overscan_px * 2) as f32 / uv_size[0],
            (film_extent[1] + film_overscan_px * 2) as f32 / uv_size[1],
        ];
        self.data.uv_bias = [
            ((film_offset[0] - film_overscan_px) as f32 - uv_min[0]) / uv_size[0],
            ((film_offset[1] - film_overscan_px) as f32 - uv_min[1]) / uv_size[1],
        ];
    }

    /// Non-camera-object / baking defaults for panoramic fields.
    pub fn sync_no_camera_object(&mut self, clip_near: f32, clip_far: f32) {
        self.data.clip_near = clip_near;
        self.data.clip_far = clip_far;
        self.data.fisheye_fov = -1.0;
        self.data.fisheye_lens = -1.0;
        self.data.fisheye_sensor = [1.0, 1.0];
        self.data.fisheye_polynomial_bias = 0.0;
        self.data.fisheye_polynomial_coefficients = [0.0; 4];
        self.data.central_cylindrical_range = [0.0; 4];
        self.data.equirect_bias = [0.0, 0.0];
        self.data.equirect_scale = [0.0, 0.0];
        self.data.equirect_scale_inv = [0.0, 0.0];
        self.is_camera_object = false;
    }

    /// Equirect parameters combined with uv scale/bias.
    pub fn sync_equirect(&mut self, longitude: [f32; 2], latitude: [f32; 2]) {
        self.data.equirect_bias = [
            -longitude[0] + FRAC_PI_2, -latitude[0] + FRAC_PI_2];
        self.data.equirect_scale = [
            longitude[0] - longitude[1], latitude[0] - latitude[1]];
        for i in 0..2 {
            self.data.equirect_bias[i] +=
                self.data.uv_bias[i] * self.data.equirect_scale[i];
            self.data.equirect_scale[i] *= self.data.uv_scale[i];
            self.data.equirect_scale_inv[i] = 1.0 / self.data.equirect_scale[i];
        }
    }

    /// Fisheye sensor size from sensor fit.
    pub fn sync_fisheye_sensor(&mut self, sensor_size: f32, fit_horizontal: bool,
        fit_xratio: f32, fit_yratio: f32) {
        if fit_horizontal {
            self.data.fisheye_sensor =
                [sensor_size, sensor_size * fit_yratio / fit_xratio];
        } else {
            self.data.fisheye_sensor =
                [sensor_size * fit_xratio / fit_yratio, sensor_size];
        }
    }

    /// Final sync steps: panoramic overscan/mask/extent, initialized, bounds.
    pub fn sync_finish(&mut self, proj: ProjDimensions) {
        self.data.panoramic_view_overscan =
            if self.is_panoramic() { 1.05 + self.overscan } else { 1.0 };
        self.data.panoramic_view_mask = if self.is_panoramic() {
            panoramic_view_mask(&self.data)
        } else { bits::FRONT };
        self.data.panoramic_front_face_extent =
            panoramic_front_face_extent(&self.data);
        self.data.initialized = true;
        self.update_bounds(proj);
    }

    pub fn update_bounds(&mut self, proj: ProjDimensions) {
        if self.is_panoramic() {
            self.bound_center = self.data.viewinv_location;
            self.bound_radius = self.data.clip_far;
            self.data.screen_diagonal_length = 2.0 * SQRT_2;
            return;
        }
        let (mut left, mut right, mut bottom, mut top) =
            (proj.left, proj.right, proj.bottom, proj.top);
        let near = proj.near;
        let far = proj.far;
        let near_corners = [
            [left, bottom, -near], [right, bottom, -near],
            [right, top, -near], [left, top, -near],
        ];
        if !self.is_orthographic() {
            let sca_far = far / near;
            left *= sca_far; right *= sca_far;
            bottom *= sca_far; top *= sca_far;
        }
        let far_corners = [
            [left, bottom, -far], [right, bottom, -far],
            [right, top, -far], [left, top, -far],
        ];
        let corners: [Float3; 8] = [
            near_corners[0], far_corners[0], far_corners[3], near_corners[3],
            near_corners[1], far_corners[1], far_corners[2], near_corners[2],
        ];
        let mut center = [0.0f32; 3];
        for c in &corners { for i in 0..3 { center[i] += c[i]; } }
        for i in 0..3 { center[i] /= 8.0; }
        let mut radius_sqr = 0.0f32;
        for c in &corners {
            let d2: f32 = (0..3).map(|i| (c[i] - center[i]).powi(2)).sum();
            radius_sqr = radius_sqr.max(d2);
        }
        // World transform of the center is a stand-in translation here.
        self.bound_center = [
            center[0] + self.data.viewinv_location[0],
            center[1] + self.data.viewinv_location[1],
            center[2] + self.data.viewinv_location[2],
        ];
        self.bound_radius = radius_sqr.sqrt();
        let div0 = if self.is_perspective() { corners[0][2] } else { 1.0 };
        let div7 = if self.is_perspective() { corners[7][2] } else { 1.0 };
        let p0 = [corners[0][0] / div0, corners[0][1] / div0];
        let p1 = [corners[7][0] / div7, corners[7][1] / div7];
        self.data.screen_diagonal_length =
            ((p1[0] - p0[0]).powi(2) + (p1[1] - p0[1]).powi(2)).sqrt();
    }
}

/// `projmat_dimensions` output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjDimensions {
    pub left: f32, pub right: f32, pub bottom: f32, pub top: f32,
    pub near: f32, pub far: f32,
}

pub fn projection_crop_matrix(film_offset: [i32; 2], film_extent: [i32; 2],
    display_extent: [i32; 2]) -> Float4x4 {
    let uv_min = [film_offset[0] as f32 / display_extent[0] as f32,
                  film_offset[1] as f32 / display_extent[1] as f32];
    let uv_max = [(film_offset[0] + film_extent[0]) as f32 / display_extent[0] as f32,
                  (film_offset[1] + film_extent[1]) as f32 / display_extent[1] as f32];
    let ndc_min = [uv_min[0] * 2.0 - 1.0, uv_min[1] * 2.0 - 1.0];
    let ndc_max = [uv_max[0] * 2.0 - 1.0, uv_max[1] * 2.0 - 1.0];
    let ndc_size = [ndc_max[0] - ndc_min[0], ndc_max[1] - ndc_min[1]];
    let ndc_center = [(ndc_min[0] + ndc_max[0]) * 0.5,
                      (ndc_min[1] + ndc_max[1]) * 0.5];
    let scale = [2.0 / ndc_size[0], 2.0 / ndc_size[1]];
    let offset = [-ndc_center[0] * scale[0], -ndc_center[1] * scale[1]];
    let mut m = IDENTITY4;
    m[0] = scale[0];
    m[5] = scale[1];
    m[12] = offset[0];
    m[13] = offset[1];
    m
}

pub fn projection_overscan_matrix(film_extent: [i32; 2],
    film_overscan: [i32; 2]) -> Float4x4 {
    let mut m = IDENTITY4;
    m[0] = film_extent[0] as f32 / (film_extent[0] + film_overscan[0] * 2) as f32;
    m[5] = film_extent[1] as f32 / (film_extent[1] + film_overscan[1] * 2) as f32;
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fisheye_mask_grows_with_fov() {
        let mut data = CameraData::default();
        data.camera_type = CameraType::PanoEquidistant;
        data.fisheye_fov = 0.5;
        assert_eq!(panoramic_view_mask(&data), bits::FRONT);
        data.fisheye_fov = PI;
        assert_eq!(panoramic_view_mask(&data), bits::FRONT | bits::SIDES);
        data.fisheye_fov = 2.0 * PI;
        assert_eq!(panoramic_view_mask(&data), bits::ALL);
    }
    #[test]
    fn crop_and_overscan() {
        let full = projection_crop_matrix([0, 0], [800, 600], [800, 600]);
        assert_eq!(full, IDENTITY4);
        let over = projection_overscan_matrix([100, 100], [10, 10]);
        assert!((over[0] - 100.0 / 120.0).abs() < 1e-6);
    }
    #[test]
    fn init_and_bounds() {
        let mut cam = Camera::new();
        cam.init(&InitInputs { camera_object: None,
            drw_view_is_persp: Some(true), overscan_enabled: true,
            overscan_percent: 5.0, has_view_or_render: true,
            camera_orig_object: Some(7) });
        assert!(cam.is_perspective() && cam.camera_changed);
        assert!((cam.overscan - 0.05).abs() < 1e-6);
        cam.sync_finish(ProjDimensions { left: -1.0, right: 1.0,
            bottom: -1.0, top: 1.0, near: 1.0, far: 10.0 });
        assert!(cam.data.initialized);
        assert!(cam.bound_radius > 0.0);
        assert_eq!(cam.data.panoramic_view_mask, bits::FRONT);
    }
}

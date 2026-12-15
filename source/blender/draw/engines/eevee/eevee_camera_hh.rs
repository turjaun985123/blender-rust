//! Rust mirror of `engines/eevee/eevee_camera.hh`.
//! CPU-mirror: cubeface matrices, CameraData comparison, Camera state
//! and getters over stand-in data. Matrices column-major [f32; 16].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_camera.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 191;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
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

pub fn is_panoramic_type(t: CameraType) -> bool {
    t as u32 > CameraType::Ortho as u32
}

/// Subset of shared `CameraData` needed by this header's logic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraData {
    pub persmat: Float4x4,
    pub viewinv: Float4x4,
    pub uv_scale: Float2,
    pub uv_bias: Float2,
    pub equirect_scale: Float2,
    pub equirect_bias: Float2,
    pub fisheye_fov: f32,
    pub fisheye_lens: f32,
    pub fisheye_sensor: Float2,
    pub fisheye_polynomial_bias: f32,
    pub fisheye_polynomial_coefficients: Float4,
    pub central_cylindrical_range: Float4,
    pub panoramic_view_mask: u32,
    pub camera_type: CameraType,
    pub initialized: bool,
}

impl Default for CameraData {
    fn default() -> Self {
        Self { persmat: IDENTITY4, viewinv: IDENTITY4,
            uv_scale: [1.0, 1.0], uv_bias: [0.0, 0.0],
            equirect_scale: [0.0, 0.0], equirect_bias: [0.0, 0.0],
            fisheye_fov: 0.0, fisheye_lens: 0.0, fisheye_sensor: [0.0, 0.0],
            fisheye_polynomial_bias: 0.0,
            fisheye_polynomial_coefficients: [0.0; 4],
            central_cylindrical_range: [0.0; 4], panoramic_view_mask: 0,
            camera_type: CameraType::Persp, initialized: false }
    }
}

/// `cubeface_mat(face)`: view matrix per cubemap face, default = +X.
/// Rows in the original become columns here (column-major storage).
pub fn cubeface_mat(face: i32) -> Float4x4 {
    // Each entry lists the three basis columns.
    let cols: [[f32; 3]; 3] = match face {
        1 => [[0.0, 0.0, 1.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]],   // Neg X
        2 => [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]],   // Pos Y
        3 => [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],   // Neg Y
        4 => [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]],  // Pos Z
        5 => [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]],  // Neg Z
        _ => [[0.0, 0.0, -1.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]], // Pos X
    };
    let mut m = IDENTITY4;
    for c in 0..3 {
        for r in 0..3 { m[c * 4 + r] = cols[c][r]; }
    }
    m
}

/// `cubeface_winmat_get`: simple 90-degree FOV perspective projection
/// (`perspective_m4(-near, near, -near, near, near, far)`).
pub fn cubeface_winmat(near: f32, far: f32) -> Float4x4 {
    let mut m = [0.0f32; 16];
    m[0] = 1.0;
    m[5] = 1.0;
    m[10] = -(far + near) / (far - near);
    m[11] = -1.0;
    m[14] = -2.0 * far * near / (far - near);
    m
}

/// `operator==(CameraData, CameraData)`: persmat within FLT_MIN plus the
/// panoramic/uv fields listed in the original.
pub fn camera_data_eq(a: &CameraData, b: &CameraData) -> bool {
    let persmat_eq = a.persmat.iter().zip(b.persmat.iter())
        .all(|(x, y)| (x - y).abs() <= f32::MIN_POSITIVE);
    persmat_eq
        && a.uv_scale == b.uv_scale
        && a.uv_bias == b.uv_bias
        && a.equirect_scale == b.equirect_scale
        && a.equirect_bias == b.equirect_bias
        && a.fisheye_fov == b.fisheye_fov
        && a.fisheye_lens == b.fisheye_lens
        && a.fisheye_sensor == b.fisheye_sensor
        && a.fisheye_polynomial_bias == b.fisheye_polynomial_bias
        && a.fisheye_polynomial_coefficients == b.fisheye_polynomial_coefficients
        && a.central_cylindrical_range == b.central_cylindrical_range
        && a.panoramic_view_mask == b.panoramic_view_mask
        && a.camera_type == b.camera_type
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BoundSphere { pub center: Float3, pub radius: f32 }

/// `Camera`: point of view from viewport or camera object.
#[derive(Debug, Clone)]
pub struct Camera {
    pub data: CameraData,
    pub bound_sphere: BoundSphere,
    overscan: f32,
    overscan_changed: bool,
    is_camera_object: bool,
    last_camera_object: Option<u64>,
    camera_changed: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self { data: CameraData::default(), bound_sphere: BoundSphere::default(),
            overscan: -1.0, overscan_changed: false, is_camera_object: false,
            last_camera_object: None, camera_changed: false }
    }
}

impl Camera {
    pub fn new(data: CameraData) -> Self {
        Self { data, ..Self::default() }
    }
    /// Panics in debug if data is uninitialized, mirroring the assert.
    pub fn data_get(&self) -> &CameraData {
        debug_assert!(self.data.initialized);
        &self.data
    }
    pub fn is_panoramic(&self) -> bool { is_panoramic_type(self.data.camera_type) }
    pub fn is_orthographic(&self) -> bool {
        self.data.camera_type == CameraType::Ortho
    }
    pub fn is_perspective(&self) -> bool {
        self.data.camera_type == CameraType::Persp
    }
    pub fn is_camera_object(&self) -> bool { self.is_camera_object }
    pub fn position(&self) -> Float3 {
        [self.data.viewinv[12], self.data.viewinv[13], self.data.viewinv[14]]
    }
    pub fn forward(&self) -> Float3 {
        [self.data.viewinv[8], self.data.viewinv[9], self.data.viewinv[10]]
    }
    pub fn bound_center(&self) -> Float3 { self.bound_sphere.center }
    pub fn bound_radius(&self) -> f32 { self.bound_sphere.radius }
    pub fn overscan(&self) -> f32 { self.overscan }
    pub fn overscan_changed(&self) -> bool { self.overscan_changed }
    pub fn camera_changed(&self) -> bool { self.camera_changed }

    /// Tracking updates performed by init (assign-if-different).
    pub fn track_overscan(&mut self, overscan: f32) {
        self.overscan_changed = self.overscan != overscan;
        self.overscan = overscan;
    }
    pub fn track_camera_object(&mut self, object: Option<u64>) {
        self.camera_changed = self.last_camera_object != object;
        self.last_camera_object = object;
        self.is_camera_object = object.is_some();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cubeface_and_winmat() {
        assert_eq!(cubeface_mat(0), cubeface_mat(99)); // default = Pos X
        assert_ne!(cubeface_mat(0), cubeface_mat(1));
        let w = cubeface_winmat(0.1, 100.0);
        assert_eq!(w[0], 1.0);
        assert_eq!(w[11], -1.0);
    }
    #[test]
    fn camera_getters() {
        let mut cam = Camera::default();
        cam.data.initialized = true;
        assert!(cam.is_perspective());
        cam.track_overscan(0.1);
        assert!(cam.overscan_changed());
        cam.track_overscan(0.1);
        assert!(!cam.overscan_changed());
        assert!(camera_data_eq(&cam.data, &cam.data.clone()));
    }
}

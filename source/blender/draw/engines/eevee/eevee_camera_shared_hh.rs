//! Rust mirror of `engines/eevee/eevee_camera_shared.hh`.
//! Host/shader-shared camera types. CPU-mirror: same fields and values;
//! matrices are column-major [f32; 16] stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_camera_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 93;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type Float2 = [f32; 2];
pub type Float4 = [f32; 4];
pub type Float4x4 = [f32; 16];

pub const IDENTITY4: Float4x4 = [
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
];

/// `eCameraType` (uint32-backed, shared with shaders).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum CameraType {
    Persp = 0,
    Ortho = 1,
    PanoEquirect = 2,
    PanoEquisolid = 3,
    PanoEquidistant = 4,
    PanoMirror = 5,
    PanoEquiangularCubemapFace = 6,
    PanoFisheyeLensPolynomial = 7,
    PanoCentralCylindrical = 8,
}

impl CameraType {
    pub const ALL: [CameraType; 9] = [
        CameraType::Persp, CameraType::Ortho, CameraType::PanoEquirect,
        CameraType::PanoEquisolid, CameraType::PanoEquidistant,
        CameraType::PanoMirror, CameraType::PanoEquiangularCubemapFace,
        CameraType::PanoFisheyeLensPolynomial, CameraType::PanoCentralCylindrical,
    ];
    pub fn from_u32(v: u32) -> Option<Self> {
        Self::ALL.iter().copied().find(|t| *t as u32 == v)
    }
}

/// `is_panoramic(type)`: anything past ortho.
pub fn is_panoramic(camera_type: CameraType) -> bool {
    camera_type as u32 > CameraType::Ortho as u32
}

/// Panoramic cubemap face index (`ePanoramicFace`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum PanoramicFace {
    PosX = 0, NegX = 1, PosY = 2, NegY = 3, PosZ = 4, NegZ = 5,
}

impl PanoramicFace {
    pub const ALL: [PanoramicFace; 6] = [
        PanoramicFace::PosX, PanoramicFace::NegX, PanoramicFace::PosY,
        PanoramicFace::NegY, PanoramicFace::PosZ, PanoramicFace::NegZ,
    ];
}

/// `CameraData`: uniform-buffer layout shared with shaders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraData {
    pub persmat: Float4x4,
    pub persinv: Float4x4,
    pub viewmat: Float4x4,
    pub viewinv: Float4x4,
    pub winmat: Float4x4,
    pub wininv: Float4x4,
    /// Shading-node camera space (Cycles panoramic axes).
    pub shading_viewmat: Float4x4,
    pub shading_viewinv: Float4x4,
    pub uv_scale: Float2,
    pub uv_bias: Float2,
    pub equirect_scale: Float2,
    pub equirect_scale_inv: Float2,
    pub equirect_bias: Float2,
    pub fisheye_fov: f32,
    pub fisheye_lens: f32,
    pub fisheye_polynomial_coefficients: Float4,
    pub central_cylindrical_range: Float4,
    pub fisheye_sensor: Float2,
    pub fisheye_polynomial_bias: f32,
    pub panoramic_view_overscan: f32,
    pub panoramic_front_face_extent: f32,
    /// Enabled cubemap-face bitmask for panoramic rendering.
    pub panoramic_view_mask: u32,
    pub clip_near: f32,
    pub clip_far: f32,
    pub camera_type: CameraType,
    /// World-space distance between view corners at unit distance.
    pub screen_diagonal_length: f32,
    pub pad1: f32,
    /// Small constructor flag to detect new buffers (`bool32_t`).
    pub initialized: bool,
}

impl Default for CameraData {
    fn default() -> Self {
        Self {
            persmat: IDENTITY4, persinv: IDENTITY4,
            viewmat: IDENTITY4, viewinv: IDENTITY4,
            winmat: IDENTITY4, wininv: IDENTITY4,
            shading_viewmat: IDENTITY4, shading_viewinv: IDENTITY4,
            uv_scale: [1.0, 1.0], uv_bias: [0.0, 0.0],
            equirect_scale: [0.0, 0.0], equirect_scale_inv: [0.0, 0.0],
            equirect_bias: [0.0, 0.0],
            fisheye_fov: 0.0, fisheye_lens: 0.0,
            fisheye_polynomial_coefficients: [0.0; 4],
            central_cylindrical_range: [0.0; 4],
            fisheye_sensor: [0.0, 0.0], fisheye_polynomial_bias: 0.0,
            panoramic_view_overscan: 0.0, panoramic_front_face_extent: 1.0,
            panoramic_view_mask: 0, clip_near: 0.0, clip_far: 0.0,
            camera_type: CameraType::Persp, screen_diagonal_length: 0.0,
            pad1: 0.0, initialized: false,
        }
    }
}

impl CameraData {
    pub fn new() -> Self { Self::default() }
    pub fn is_panoramic(&self) -> bool { is_panoramic(self.camera_type) }
    /// Camera world position: translation column of `viewinv`.
    pub fn position(&self) -> [f32; 3] {
        [self.viewinv[12], self.viewinv[13], self.viewinv[14]]
    }
    /// Forward axis: Z column of `viewinv`.
    pub fn forward(&self) -> [f32; 3] {
        [self.viewinv[8], self.viewinv[9], self.viewinv[10]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn types_and_defaults() {
        assert!(!is_panoramic(CameraType::Persp));
        assert!(!is_panoramic(CameraType::Ortho));
        assert!(is_panoramic(CameraType::PanoMirror));
        assert_eq!(CameraType::from_u32(6),
            Some(CameraType::PanoEquiangularCubemapFace));
        let data = CameraData::new();
        assert!(!data.initialized);
        assert_eq!(data.position(), [0.0, 0.0, 0.0]);
        assert_eq!(PanoramicFace::NegZ as u32, 5);
    }
}

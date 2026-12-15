//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/BLI_colorspace.hh` (upstream commit 7d892b4e):
//! declarations of the `blender::colorspace` globals — luma coefficients
//! and the scene-linear conversion matrices, which color management
//! fills in from the OpenColorIO config at startup.
//!
//! Upstream these are mutable `extern` globals; here they are grouped
//! into the [`Colorspace`] struct, whose storage (with the upstream
//! default values) lives in the companion `intern/BLI_colorspace.cc`
//! conversion. `float3` / `float3x3` (from `BLI_math_vector_types.hh`
//! / `BLI_math_matrix_types.hh`, sibling conversion units) are local
//! array aliases until the tree is wired into modules; matrices are
//! stored as three column vectors, matching `float3x3` layout.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_colorspace.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `float3`.
pub type Float3 = [f32; 3];

/// Upstream `float3x3`: three column vectors.
pub type Float3x3 = [Float3; 3];

/// The identity matrix (`float3x3::identity()` upstream).
pub const FLOAT3X3_IDENTITY: Float3x3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The zero matrix (`float3x3::zero()` upstream).
pub const FLOAT3X3_ZERO: Float3x3 = [[0.0; 3]; 3];

/// The `blender::colorspace` globals, one field per upstream `extern`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colorspace {
    /// Coefficients to compute luma from RGB
    /// (`colorspace::luma_coefficients`).
    pub luma_coefficients: Float3,
    /// `colorspace::scene_linear_to_xyz`.
    pub scene_linear_to_xyz: Float3x3,
    /// `colorspace::xyz_to_scene_linear`.
    pub xyz_to_scene_linear: Float3x3,
    /// `colorspace::scene_linear_to_aces`.
    pub scene_linear_to_aces: Float3x3,
    /// `colorspace::aces_to_scene_linear`.
    pub aces_to_scene_linear: Float3x3,
    /// `colorspace::scene_linear_to_acescg`.
    pub scene_linear_to_acescg: Float3x3,
    /// `colorspace::acescg_to_scene_linear`.
    pub acescg_to_scene_linear: Float3x3,
    /// `colorspace::scene_linear_to_rec709`.
    pub scene_linear_to_rec709: Float3x3,
    /// `colorspace::rec709_to_scene_linear`.
    pub rec709_to_scene_linear: Float3x3,
    /// `colorspace::scene_linear_to_rec2020`.
    pub scene_linear_to_rec2020: Float3x3,
    /// `colorspace::rec2020_to_scene_linear`.
    pub rec2020_to_scene_linear: Float3x3,
    /// For the fast path when converting to/from sRGB
    /// (`colorspace::scene_linear_is_rec709`).
    pub scene_linear_is_rec709: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_constants() {
        assert_eq!(FLOAT3X3_IDENTITY[0], [1.0, 0.0, 0.0]);
        assert_eq!(FLOAT3X3_IDENTITY[1], [0.0, 1.0, 0.0]);
        assert_eq!(FLOAT3X3_IDENTITY[2], [0.0, 0.0, 1.0]);
        assert_eq!(FLOAT3X3_ZERO, [[0.0; 3]; 3]);
    }
}

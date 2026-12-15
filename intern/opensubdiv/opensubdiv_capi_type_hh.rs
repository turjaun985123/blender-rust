//! Rust port of upstream Blender file `intern/opensubdiv/opensubdiv_capi_type.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/opensubdiv_capi_type.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

//! Shared C-API types. Discriminant values verified against the original
//! enum order (all implicitly numbered from 0, evaluator explicit).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivEvaluator { Cpu = 0, Gpu = 1 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivSchemeType { Bilinear = 0, Catmark = 1, Loop = 2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivVtxBoundaryInterpolation {
    /// Do not interpolate boundaries.
    None = 0,
    /// Sharpen edges.
    EdgeOnly = 1,
    /// Sharpen edges and corners.
    EdgeAndCorner = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivFVarLinearInterpolation {
    None = 0, CornersOnly = 1, CornersPlus1 = 2, CornersPlus2 = 3,
    Boundaries = 4, All = 5,
}

impl OpenSubdivEvaluator {
    pub fn from_raw(v: i32) -> Option<Self> {
        match v { 0 => Some(Self::Cpu), 1 => Some(Self::Gpu), _ => None }
    }
    pub fn is_gpu(self) -> bool { self == Self::Gpu }
}

/// Parametric location on a ptex patch face.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OpenSubdivPatchCoord {
    pub ptex_face: i32,
    pub u: f32,
    pub v: f32,
}
impl OpenSubdivPatchCoord {
    pub fn new(ptex_face: i32, u: f32, v: f32) -> Self { Self { ptex_face, u, v } }
    /// Evaluation asserts u,v in [0,1] upstream.
    pub fn is_in_unit_square(&self) -> bool {
        (0.0..=1.0).contains(&self.u) && (0.0..=1.0).contains(&self.v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discriminants() {
        assert_eq!(OpenSubdivEvaluator::Gpu as i32, 1);
        assert_eq!(OpenSubdivSchemeType::Loop as i32, 2);
        assert_eq!(OpenSubdivFVarLinearInterpolation::All as i32, 5);
        assert!(OpenSubdivPatchCoord::new(0, 0.5, 1.0).is_in_unit_square());
        assert!(!OpenSubdivPatchCoord::new(0, 1.5, 0.0).is_in_unit_square());
    }
}

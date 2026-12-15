//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_scope.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_scope.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub struct ScopeGraticule { pub value: f32, pub label: String }
impl Default for ScopeGraticule {
    fn default() -> Self { Self { value: 0.0, label: String::new() } } }
impl ScopeGraticule {
    pub fn new(value: f32, label: String) -> Self {
        // Upstream label buffer holds 16 bytes including the terminator.
        let mut label = label;
        label.truncate(15);
        Self { value, label }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ScopeInfo {
    pub graticules: Vec<ScopeGraticule>,
    pub sdr_white_level: f32,
    pub view_transform_max_nits: i32,
    pub view_transform_max_nits_value: f32,
    pub is_hdr: bool,
    pub scope_gamut_to_rec709: [[f32; 3]; 3],
    pub luma_coefficients: [f32; 3],
    pub yuv_matrix: [[f32; 3]; 3],
}
impl Default for ScopeInfo {
    fn default() -> Self { Self {
        graticules: Vec::new(), sdr_white_level: 1.0, view_transform_max_nits: 0,
        view_transform_max_nits_value: 1.0, is_hdr: false,
        scope_gamut_to_rec709: [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
        luma_coefficients: [0.2126, 0.7152, 0.0722],
        yuv_matrix: [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
    } }
}
impl ScopeInfo {
    pub fn luma(&self, rgb: [f32; 3]) -> f32 {
        self.luma_coefficients[0] * rgb[0]
            + self.luma_coefficients[1] * rgb[1]
            + self.luma_coefficients[2] * rgb[2]
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults() {
        let s = ScopeInfo::default();
        assert!((s.luma([1.0, 1.0, 1.0]) - 1.0).abs() < 1e-6);
        assert_eq!(ScopeGraticule::new(0.5, "x".repeat(30)).label.len(), 15);
    }
}

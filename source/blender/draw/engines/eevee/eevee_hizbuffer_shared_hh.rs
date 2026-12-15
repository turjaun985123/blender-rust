//! Rust mirror of `source/blender/draw/engines/eevee/eevee_hizbuffer_shared.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_hizbuffer_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Shared HiZ uniform data: scale removing HiZ buffer padding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HiZData {
    pub uv_scale: [f32; 2],
    pub _pad0: [f32; 2],
}
impl Default for HiZData {
    fn default() -> Self { Self { uv_scale: [1.0, 1.0], _pad0: [0.0, 0.0] } }
}
impl HiZData {
    /// `extent` is the used region, `padded` the allocated texture size.
    pub fn from_extents(extent: [u32; 2], padded: [u32; 2]) -> Self {
        let mut uv_scale = [1.0f32; 2];
        for i in 0..2 {
            if padded[i] > 0 { uv_scale[i] = extent[i] as f32 / padded[i] as f32; }
        }
        Self { uv_scale, _pad0: [0.0, 0.0] }
    }
    /// Map a [0,1] view UV into the padded texture UV.
    pub fn apply(&self, uv: [f32; 2]) -> [f32; 2] {
        [uv[0] * self.uv_scale[0], uv[1] * self.uv_scale[1]]
    }
    pub fn is_unpadded(&self) -> bool { self.uv_scale == [1.0, 1.0] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn padding_scale() {
        let d = HiZData::from_extents([100, 50], [128, 64]);
        assert!((d.uv_scale[0] - 100.0 / 128.0).abs() < 1e-6);
        assert_eq!(d.apply([1.0, 1.0]), d.uv_scale);
        assert!(HiZData::default().is_unpadded());
    }
}

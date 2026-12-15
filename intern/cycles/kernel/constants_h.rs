//! Rust port of upstream Blender file `intern/cycles/kernel/constants.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/constants.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

pub const GGX_E_RES_ROUGH: usize = 32;
pub const GGX_E_RES_MU: usize = 32;
pub const GGX_GLASS_E_RES_ROUGH: usize = 32;
pub const GGX_GLASS_E_RES_MU: usize = 32;
pub const GGX_GLASS_E_RES_IOR: usize = 32;
pub const GGX_GEN_SCHLICK_S_RES_ROUGH: usize = 32;
pub const GGX_GEN_SCHLICK_S_RES_MU: usize = 32;
pub const GGX_GEN_SCHLICK_S_RES_IOR: usize = 32;
pub const GGX_GEN_SCHLICK_IOR_S_RES_ROUGH: usize = 32;
pub const GGX_GEN_SCHLICK_IOR_S_RES_MU: usize = 32;
pub const GGX_GEN_SCHLICK_IOR_S_RES_IOR: usize = 32;
pub const SHEEN_RES_ROUGH: usize = 32;
pub const SHEEN_RES_MU: usize = 32;
/// Cutoff for IORs, Abbe numbers etc. to prevent numerical issues.
pub const CLOSURE_EPS: f32 = 1e-5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LutKind { GgxE, GgxGlassE, GgxGenSchlickS, GgxGenSchlickIorS, Sheen }
impl LutKind {
    pub fn dims(self) -> (usize, usize, usize) {
        match self {
            Self::GgxE => (GGX_E_RES_ROUGH, GGX_E_RES_MU, 1),
            Self::GgxGlassE => (GGX_GLASS_E_RES_ROUGH, GGX_GLASS_E_RES_MU, GGX_GLASS_E_RES_IOR),
            Self::GgxGenSchlickS => (GGX_GEN_SCHLICK_S_RES_ROUGH, GGX_GEN_SCHLICK_S_RES_MU,
                                     GGX_GEN_SCHLICK_S_RES_IOR),
            Self::GgxGenSchlickIorS => (GGX_GEN_SCHLICK_IOR_S_RES_ROUGH,
                                        GGX_GEN_SCHLICK_IOR_S_RES_MU,
                                        GGX_GEN_SCHLICK_IOR_S_RES_IOR),
            Self::Sheen => (SHEEN_RES_ROUGH, SHEEN_RES_MU, 1),
        }
    }
    pub fn texel_count(self) -> usize { let (a, b, c) = self.dims(); a * b * c }
    /// Row-major texel index with clamped coordinates, as LUT fetch does.
    pub fn index(self, rough: usize, mu: usize, ior: usize) -> usize {
        let (r, m, i) = self.dims();
        let rough = rough.min(r - 1); let mu = mu.min(m - 1); let ior = ior.min(i - 1);
        (ior * m + mu) * r + rough
    }
    /// Normalized coordinate to nearest texel along one axis.
    pub fn coord_to_texel(coord: f32, res: usize) -> usize {
        ((coord.clamp(0.0, 1.0) * res as f32) as usize).min(res - 1)
    }
}
pub fn clamp_ior(ior: f32) -> f32 { if ior.abs() < CLOSURE_EPS { CLOSURE_EPS } else { ior } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lut_sizes() {
        assert_eq!(LutKind::GgxE.texel_count(), 1024);
        assert_eq!(LutKind::GgxGlassE.texel_count(), 32768);
        assert_eq!(LutKind::Sheen.index(99, 99, 99), 1023);
        assert_eq!(LutKind::coord_to_texel(1.0, 32), 31);
    }
}

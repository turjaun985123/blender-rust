//! Declarations of the precomputed EEVEE look-up tables (LTC, BRDF/BSDF split sums, blue noise, SSS profiles, sheen).
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lut.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 48;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Edge length of the sheen LTC table (UTIL_SHEEN_TEX_SIZE upstream).
pub const UTIL_SHEEN_TEX_SIZE: usize = 32;
/// Edge length shared by most 2-D tables.
pub const LUT_SIZE: usize = 64;
/// Number of IOR slices in the glass BSDF/BTDF tables.
pub const BSDF_IOR_SLICES: usize = 16;
/// Samples in each Cycles reference SSS profile (fitting only upstream).
pub const CYCLES_REFERENCE_PROFILE_LEN: usize = 256;

/// Static description of one table: name, dimension extents (outermost
/// first, channel count last) and what it encodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LutDescriptor {
    pub name: &'static str,
    pub shape: &'static [usize],
    pub purpose: &'static str,
}
impl LutDescriptor {
    pub const fn element_count(&self) -> usize {
        let mut n = 1usize;
        let mut i = 0;
        while i < self.shape.len() { n *= self.shape[i]; i += 1; }
        n
    }
    pub const fn byte_len(&self) -> usize { self.element_count() * 4 }
}

/// Every table declared by the original header, in declaration order.
pub const LUT_DESCRIPTORS: &[LutDescriptor] = &[
    LutDescriptor { name: "ltc_mat_ggx", shape: &[64, 64, 4], purpose: "LTC matrix components, isotropic GGX" },
    LutDescriptor { name: "ltc_mag_ggx", shape: &[64, 64, 2], purpose: "LTC magnitude components, isotropic GGX" },
    LutDescriptor { name: "ltc_disk_integral", shape: &[64, 64, 1], purpose: "disk integral over elevation / solid angle" },
    LutDescriptor { name: "brdf_ggx", shape: &[64, 64, 3], purpose: "integrated split Fresnel term of GGX BRDF" },
    LutDescriptor { name: "bsdf_ggx", shape: &[16, 64, 64, 3], purpose: "Schlick reflectance/transmittance, glass IOR < 1" },
    LutDescriptor { name: "btdf_ggx", shape: &[16, 64, 64, 1], purpose: "Schlick transmittance, glass IOR > 1" },
    LutDescriptor { name: "blue_noise", shape: &[64, 64, 4], purpose: "four blue-noise channels" },
    LutDescriptor { name: "burley_sss_profile", shape: &[64, 1], purpose: "Burley SSS slab translucency profile" },
    LutDescriptor { name: "random_walk_sss_profile", shape: &[64, 1], purpose: "random-walk SSS slab translucency profile" },
    LutDescriptor { name: "oren_nayar", shape: &[64, 64, 2], purpose: "Oren-Nayar split-sum table" },
    LutDescriptor { name: "ltc_mat_oren_nayar", shape: &[64, 64, 4], purpose: "LTC matrix components, Oren-Nayar" },
    LutDescriptor { name: "ltc_sheen", shape: &[32, 32, 3], purpose: "LTC matrix components, sheen BSDF" },
    LutDescriptor { name: "cycles_burley_reference_sss_profile", shape: &[256, 3], purpose: "Cycles Burley reference profile (fitting)" },
    LutDescriptor { name: "cycles_random_walk_reference_sss_profile", shape: &[256, 3], purpose: "Cycles random-walk reference profile (fitting)" },
];

pub fn descriptor(name: &str) -> Option<&'static LutDescriptor> {
    LUT_DESCRIPTORS.iter().find(|d| d.name == name)
}

/// Row-major flat index for a coordinate tuple, `None` out of range.
pub fn flat_index(shape: &[usize], coords: &[usize]) -> Option<usize> {
    if shape.len() != coords.len() { return None; }
    let mut idx = 0usize;
    for (dim, coord) in shape.iter().zip(coords.iter()) {
        if coord >= dim { return None; }
        idx = idx * dim + coord;
    }
    Some(idx)
}

/// Clamp a normalised lookup coordinate to a texel index (nearest).
pub fn texel_index(u: f32, size: usize) -> usize {
    if size == 0 { return 0; }
    let t = (u.clamp(0.0, 1.0) * size as f32) as usize;
    t.min(size - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shapes_and_counts() {
        assert_eq!(LUT_DESCRIPTORS.len(), 14);
        assert_eq!(descriptor("bsdf_ggx").unwrap().element_count(), 16 * 64 * 64 * 3);
        assert_eq!(descriptor("ltc_sheen").unwrap().element_count(), 32 * 32 * 3);
        assert_eq!(flat_index(&[64, 64, 4], &[1, 2, 3]), Some((64 + 2) * 4 + 3));
        assert_eq!(flat_index(&[64], &[64]), None);
        assert_eq!(texel_index(1.0, 64), 63);
        assert_eq!(texel_index(-1.0, 64), 0);
    }
}

//! Kinds of look-up table the GPU precompute pass can generate.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_precompute_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// LUT generation selector, passed as a push constant to the compute shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum PrecomputeType {
    GgxBrdfSplitSum = 0,
    GgxBtdfIorGtOne = 1,
    GgxBsdfSplitSum = 2,
    BurleySssProfile = 3,
    RandomWalkSssProfile = 4,
    OrenNayarSplitSum = 5,
    OrenNayarLtc = 6,
}
impl PrecomputeType {
    pub const ALL: [Self; 7] = [
        Self::GgxBrdfSplitSum, Self::GgxBtdfIorGtOne, Self::GgxBsdfSplitSum,
        Self::BurleySssProfile, Self::RandomWalkSssProfile,
        Self::OrenNayarSplitSum, Self::OrenNayarLtc,
    ];
    pub fn from_u32(v: u32) -> Option<Self> { Self::ALL.get(v as usize).copied() }
    /// Table in the LUT data file this generator produces, if baked there.
    pub fn baked_table_name(self) -> &'static str {
        match self {
            Self::GgxBrdfSplitSum => "brdf_ggx",
            Self::GgxBtdfIorGtOne => "btdf_ggx",
            Self::GgxBsdfSplitSum => "bsdf_ggx",
            Self::BurleySssProfile => "burley_sss_profile",
            Self::RandomWalkSssProfile => "random_walk_sss_profile",
            Self::OrenNayarSplitSum => "oren_nayar",
            Self::OrenNayarLtc => "ltc_mat_oren_nayar",
        }
    }
    /// Channels actually used out of the RGBA compute image.
    pub fn used_channels(self) -> usize {
        match self {
            Self::GgxBrdfSplitSum | Self::GgxBsdfSplitSum => 3,
            Self::OrenNayarSplitSum => 2,
            Self::OrenNayarLtc => 4,
            Self::GgxBtdfIorGtOne | Self::BurleySssProfile
            | Self::RandomWalkSssProfile => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selectors() {
        assert_eq!(PrecomputeType::ALL.len(), 7);
        assert_eq!(PrecomputeType::from_u32(6), Some(PrecomputeType::OrenNayarLtc));
        assert_eq!(PrecomputeType::from_u32(7), None);
        assert_eq!(PrecomputeType::GgxBsdfSplitSum.baked_table_name(), "bsdf_ggx");
    }
}

//! Rust mirror of `engines/eevee/eevee_debug_shared.hh`.
//! Host/shader-shared debug modes for `G.debug_value` (reserved 1-30).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_debug_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `eDebugMode` (uint32-backed). Note the original numbering: shadow
/// atomic cost is 17, after the gbuffer/dof modes 14-16; 9 is unused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum DebugMode {
    None = 0,
    /// Gradient showing light evaluation hot-spots.
    LightCulling = 1,
    /// Incorrectly down-sampled tiles in red.
    HizValidation = 2,
    IrradianceCacheSurfelsNormal = 3,
    IrradianceCacheSurfelsIrradiance = 4,
    IrradianceCacheSurfelsVisibility = 5,
    IrradianceCacheSurfelsCluster = 6,
    /// Irradiance cache virtual offset.
    IrradianceCacheVirtualOffset = 7,
    IrradianceCacheValidity = 8,
    /// Tiles by status.
    ShadowTilemaps = 10,
    /// Shadow map content (projection check).
    ShadowValues = 11,
    /// Random color per tile (allocation/LOD check).
    ShadowTileRandomColor = 12,
    /// Random color per tilemap (distribution/LOD transitions).
    ShadowTilemapRandomColor = 13,
    /// Storage cost of each gbuffer pixel.
    GbufferStorage = 14,
    /// Evaluation cost of each pixel.
    GbufferEvaluation = 15,
    /// Color different DoF buffers.
    DofPlanes = 16,
    /// Random color per tile (distribution/LOD transitions).
    ShadowAtomicCost = 17,
}

impl DebugMode {
    pub const ALL: [DebugMode; 17] = [
        DebugMode::None, DebugMode::LightCulling, DebugMode::HizValidation,
        DebugMode::IrradianceCacheSurfelsNormal,
        DebugMode::IrradianceCacheSurfelsIrradiance,
        DebugMode::IrradianceCacheSurfelsVisibility,
        DebugMode::IrradianceCacheSurfelsCluster,
        DebugMode::IrradianceCacheVirtualOffset,
        DebugMode::IrradianceCacheValidity, DebugMode::ShadowTilemaps,
        DebugMode::ShadowValues, DebugMode::ShadowTileRandomColor,
        DebugMode::ShadowTilemapRandomColor, DebugMode::GbufferStorage,
        DebugMode::GbufferEvaluation, DebugMode::DofPlanes,
        DebugMode::ShadowAtomicCost,
    ];

    pub fn from_debug_value(value: u32) -> Option<Self> {
        Self::ALL.iter().copied().find(|m| *m as u32 == value)
    }

    pub fn name(self) -> &'static str {
        match self {
            DebugMode::None => "DEBUG_NONE",
            DebugMode::LightCulling => "DEBUG_LIGHT_CULLING",
            DebugMode::HizValidation => "DEBUG_HIZ_VALIDATION",
            DebugMode::IrradianceCacheSurfelsNormal =>
                "DEBUG_IRRADIANCE_CACHE_SURFELS_NORMAL",
            DebugMode::IrradianceCacheSurfelsIrradiance =>
                "DEBUG_IRRADIANCE_CACHE_SURFELS_IRRADIANCE",
            DebugMode::IrradianceCacheSurfelsVisibility =>
                "DEBUG_IRRADIANCE_CACHE_SURFELS_VISIBILITY",
            DebugMode::IrradianceCacheSurfelsCluster =>
                "DEBUG_IRRADIANCE_CACHE_SURFELS_CLUSTER",
            DebugMode::IrradianceCacheVirtualOffset =>
                "DEBUG_IRRADIANCE_CACHE_VIRTUAL_OFFSET",
            DebugMode::IrradianceCacheValidity =>
                "DEBUG_IRRADIANCE_CACHE_VALIDITY",
            DebugMode::ShadowTilemaps => "DEBUG_SHADOW_TILEMAPS",
            DebugMode::ShadowValues => "DEBUG_SHADOW_VALUES",
            DebugMode::ShadowTileRandomColor => "DEBUG_SHADOW_TILE_RANDOM_COLOR",
            DebugMode::ShadowTilemapRandomColor =>
                "DEBUG_SHADOW_TILEMAP_RANDOM_COLOR",
            DebugMode::GbufferStorage => "DEBUG_GBUFFER_STORAGE",
            DebugMode::GbufferEvaluation => "DEBUG_GBUFFER_EVALUATION",
            DebugMode::DofPlanes => "DEBUG_DOF_PLANES",
            DebugMode::ShadowAtomicCost => "DEBUG_SHADOW_ATOMIC_COST",
        }
    }

    pub fn is_shadow_mode(self) -> bool {
        matches!(self, DebugMode::ShadowTilemaps | DebugMode::ShadowValues
            | DebugMode::ShadowTileRandomColor
            | DebugMode::ShadowTilemapRandomColor
            | DebugMode::ShadowAtomicCost)
    }

    pub fn is_irradiance_cache_mode(self) -> bool {
        matches!(self, DebugMode::IrradianceCacheSurfelsNormal
            | DebugMode::IrradianceCacheSurfelsIrradiance
            | DebugMode::IrradianceCacheSurfelsVisibility
            | DebugMode::IrradianceCacheSurfelsCluster
            | DebugMode::IrradianceCacheVirtualOffset
            | DebugMode::IrradianceCacheValidity)
    }
}

/// Reserved debug-value range for Eevee modes.
pub const DEBUG_VALUE_RESERVED: (u32, u32) = (1, 30);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values_match_original() {
        assert_eq!(DebugMode::None as u32, 0);
        assert_eq!(DebugMode::ShadowTilemaps as u32, 10);
        assert_eq!(DebugMode::DofPlanes as u32, 16);
        assert_eq!(DebugMode::ShadowAtomicCost as u32, 17);
        assert_eq!(DebugMode::from_debug_value(9), None);
        assert_eq!(DebugMode::from_debug_value(14),
            Some(DebugMode::GbufferStorage));
        assert!(DebugMode::ShadowValues.is_shadow_mode());
    }
}

//! Material pipeline and geometry kinds shared between host and shader code; they select shader variants and attribute fetching.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_material_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Rendering pass / shading strategy a material shader is built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MaterialPipeline {
    /// G-buffer pass; lighting runs separately.
    Deferred = 0,
    /// Lighting evaluated per pixel during geometry submission.
    Forward = 1,
    PrepassDeferred = 2,
    PrepassDeferredVelocity = 3,
    /// Depth-only prepass for the forward pipeline (opaque only).
    PrepassForward = 4,
    PrepassForwardVelocity = 5,
    /// Per-object prepass for the transparency-overlap option.
    PrepassOverlap = 6,
    /// Depth prepass for planar reflection probes.
    PrepassPlanar = 7,
    /// Baking mesh volume occupancy into the froxel grid.
    VolumeOccupancy = 8,
    /// Baking volume material properties into the froxel grid.
    VolumeMaterial = 9,
    Shadow = 10,
    /// Surfel capture.
    Capture = 11,
}
impl MaterialPipeline {
    pub const ALL: [Self; 12] = [
        Self::Deferred, Self::Forward, Self::PrepassDeferred, Self::PrepassDeferredVelocity,
        Self::PrepassForward, Self::PrepassForwardVelocity, Self::PrepassOverlap,
        Self::PrepassPlanar, Self::VolumeOccupancy, Self::VolumeMaterial, Self::Shadow,
        Self::Capture,
    ];
    pub fn from_u32(v: u32) -> Option<Self> { Self::ALL.get(v as usize).copied() }
    pub fn is_prepass(self) -> bool {
        matches!(self, Self::PrepassDeferred | Self::PrepassDeferredVelocity
            | Self::PrepassForward | Self::PrepassForwardVelocity
            | Self::PrepassOverlap | Self::PrepassPlanar)
    }
    pub fn writes_velocity(self) -> bool {
        matches!(self, Self::PrepassDeferredVelocity | Self::PrepassForwardVelocity)
    }
    pub fn is_volume(self) -> bool {
        matches!(self, Self::VolumeOccupancy | Self::VolumeMaterial)
    }
    /// Forward-family pipelines (opaque shading + its prepasses/overlap).
    pub fn is_forward_family(self) -> bool {
        matches!(self, Self::Forward | Self::PrepassForward
            | Self::PrepassForwardVelocity | Self::PrepassOverlap)
    }
}

/// Geometric primitive kind a shader runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MaterialGeometry {
    Mesh = 0,
    Pointcloud = 1,
    Curves = 2,
    /// Gaussian splats: a point-cloud sub-kind with its own shader.
    Gsplat = 3,
    /// Positioned after the surface kinds for `has_surface`.
    Volume = 4,
    /// World background / HDRI environment shader.
    World = 5,
}
impl MaterialGeometry {
    pub const ALL: [Self; 6] = [
        Self::Mesh, Self::Pointcloud, Self::Curves, Self::Gsplat, Self::Volume, Self::World,
    ];
    pub fn from_u32(v: u32) -> Option<Self> { Self::ALL.get(v as usize).copied() }
    /// Surface geometries sort before `Volume`.
    pub fn has_surface(self) -> bool { (self as u32) < (Self::Volume as u32) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discriminants_and_groups() {
        assert_eq!(MaterialPipeline::Capture as u32, 11);
        assert_eq!(MaterialPipeline::from_u32(12), None);
        assert!(MaterialPipeline::PrepassDeferredVelocity.writes_velocity());
        assert!(MaterialPipeline::VolumeMaterial.is_volume());
        assert!(MaterialGeometry::Gsplat.has_surface());
        assert!(!MaterialGeometry::Volume.has_surface());
        assert!(!MaterialGeometry::World.has_surface());
    }
}

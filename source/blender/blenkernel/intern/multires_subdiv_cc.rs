//! Translation of multires modifier settings into subdivision settings.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_subdiv.cc";
pub const ORIGINAL_LINES: usize = 43;
pub const STATUS: &str = "written";

// MultiresModifierFlag values (DNA_modifier_types.h).
pub const FLAG_CONTROL_EDGES: i16 = 1 << 0;
pub const FLAG_PLAIN_UV_DEPRECATED: i16 = 1 << 1;
pub const FLAG_USE_CREASE: i16 = 1 << 2;
pub const FLAG_USE_CUSTOM_NORMALS: i16 = 1 << 3;
pub const FLAG_USE_SCULPT_BASE_MESH: i16 = 1 << 4;
// Subsurf smoothing enums (DNA_modifier_types.h).
pub const UV_SMOOTH_NONE: i16 = 0;
pub const UV_SMOOTH_PRESERVE_CORNERS: i16 = 1;
pub const UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS: i16 = 2;
pub const UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE: i16 = 3;
pub const UV_SMOOTH_PRESERVE_BOUNDARIES: i16 = 4;
pub const UV_SMOOTH_ALL: i16 = 5;
pub const BOUNDARY_SMOOTH_ALL: i16 = 0;
pub const BOUNDARY_SMOOTH_PRESERVE_CORNERS: i16 = 1;

/// Multires modifier fields read here; defaults mirror the DNA struct.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiresModifierData {
    pub lvl: i8,
    pub sculptlvl: i8,
    pub renderlvl: i8,
    pub totlvl: i8,
    pub flags: i16,
    pub quality: i16,
    pub uv_smooth: i16,
    pub boundary_smooth: i16,
}
impl Default for MultiresModifierData {
    fn default() -> Self {
        Self {
            lvl: 0,
            sculptlvl: 0,
            renderlvl: 0,
            totlvl: 0,
            flags: FLAG_USE_CREASE | FLAG_CONTROL_EDGES,
            quality: 4,
            uv_smooth: UV_SMOOTH_PRESERVE_BOUNDARIES,
            boundary_smooth: BOUNDARY_SMOOTH_ALL,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VtxBoundaryInterpolation {
    None,
    EdgesAndCorners,
    EdgesOnly,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FvarLinearInterpolation {
    None,
    CornersOnly,
    CornersPlus1,
    CornersPlus2,
    Boundaries,
    All,
}

pub fn vtx_boundary_interpolation_from_subsurf(v: i16) -> VtxBoundaryInterpolation {
    match v {
        BOUNDARY_SMOOTH_PRESERVE_CORNERS => VtxBoundaryInterpolation::EdgesAndCorners,
        _ => VtxBoundaryInterpolation::EdgesOnly,
    }
}
pub fn fvar_interpolation_from_uv_smooth(v: i16) -> FvarLinearInterpolation {
    match v {
        UV_SMOOTH_NONE => FvarLinearInterpolation::None,
        UV_SMOOTH_PRESERVE_CORNERS => FvarLinearInterpolation::CornersOnly,
        UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS => FvarLinearInterpolation::CornersPlus1,
        UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE => FvarLinearInterpolation::CornersPlus2,
        UV_SMOOTH_ALL => FvarLinearInterpolation::All,
        _ => FvarLinearInterpolation::Boundaries,
    }
}

/// Multires is always Catmull-Clark and adaptive; evaluator level is the
/// modifier quality rather than the display level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubdivSettings {
    pub is_simple: bool,
    pub is_adaptive: bool,
    pub level: i32,
    pub use_creases: bool,
    pub vtx_boundary_interpolation: VtxBoundaryInterpolation,
    pub fvar_linear_interpolation: FvarLinearInterpolation,
}
pub fn subdiv_settings_init(mmd: &MultiresModifierData) -> SubdivSettings {
    SubdivSettings {
        is_simple: false,
        is_adaptive: true,
        level: i32::from(mmd.quality),
        use_creases: mmd.flags & FLAG_USE_CREASE != 0,
        vtx_boundary_interpolation: vtx_boundary_interpolation_from_subsurf(mmd.boundary_smooth),
        fvar_linear_interpolation: fvar_interpolation_from_uv_smooth(mmd.uv_smooth),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubdivToMeshSettings {
    pub resolution: i32,
    pub use_optimal_display: bool,
}
/// `level` is the display level already resolved by the caller (render /
/// sculpt / simplify selection), as upstream resolves it before this fill.
pub fn subdiv_mesh_settings_init(
    mmd: &MultiresModifierData,
    level: i32,
    ignore_control_edges: bool,
) -> SubdivToMeshSettings {
    SubdivToMeshSettings {
        resolution: (1 << level) + 1,
        use_optimal_display: mmd.flags & FLAG_CONTROL_EDGES != 0 && !ignore_control_edges,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_from_defaults() {
        let mmd = MultiresModifierData::default();
        let s = subdiv_settings_init(&mmd);
        assert!(!s.is_simple && s.is_adaptive && s.use_creases);
        assert_eq!(s.level, 4);
        assert_eq!(subdiv_mesh_settings_init(&mmd, 3, false).resolution, 9);
        assert!(subdiv_mesh_settings_init(&mmd, 3, false).use_optimal_display);
        assert!(!subdiv_mesh_settings_init(&mmd, 3, true).use_optimal_display);
    }
}

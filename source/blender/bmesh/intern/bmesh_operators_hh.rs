//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_operators.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Slot-value enumerations for specific operators (values are part of
//! the operator ABI and preserved exactly), plus declarations of the
//! shared operator helper functions. Original behaviour reimplemented
//! idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_operators.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 298;
/// Conversion status of this file.
pub const STATUS: &str = "written";

macro_rules! slot_enum {
    ($name:ident { $($variant:ident = $value:expr),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(i32)]
        pub enum $name { $($variant = $value),+ }
        impl $name {
            pub fn from_i32(v: i32) -> Option<Self> {
                match v { $($value => Some(Self::$variant),)+ _ => None }
            }
            pub fn as_i32(self) -> i32 { self as i32 }
        }
    };
}

// Quad `innervert` values (subdivide).
slot_enum!(SubdCorner {
    InnerVert = 0, Path = 1, Fan = 2, StraightCut = 3
});
// Smooth falloff, aligned with PROP_SMOOTH and friends.
slot_enum!(SubdFalloff {
    Smooth = 0, Sphere = 1, Root = 2, Sharp = 3, Lin = 4, InvSquare = 7
});
slot_enum!(SubdivSelect {
    None = 0, Orig = 1, Inner = 2, LoopCut = 3
});
// subdivide_edgering interpolation.
slot_enum!(SubdRingInterp {
    Linear = 0, Path = 1, Surf = 2
});
// Similar-face selection slot values.
slot_enum!(SimFace {
    Material = 201, Area = 202, Sides = 203, Perimeter = 204,
    Normal = 205, Coplanar = 206, Smooth = 207, Freestyle = 208
});
// Similar-edge selection slot values.
slot_enum!(SimEdge {
    Length = 101, Dir = 102, Face = 103, FaceAngle = 104,
    Crease = 105, Bevel = 106, Seam = 107, Sharp = 108, Freestyle = 109
});
// Similar-vertex selection slot values.
slot_enum!(SimVert {
    Normal = 0, Face = 1, VGroup = 2, Edge = 3, Crease = 4
});
// Poke face center calculation.
slot_enum!(BmopPoke {
    MedianWeighted = 0, Median = 1, Bounds = 2
});
// Bevel offset_type slot values.
slot_enum!(BevelAmount {
    Offset = 0, Width = 1, Depth = 2, Percent = 3, Absolute = 4
});
slot_enum!(BevelProfileType {
    SuperEllipse = 0, Custom = 1
});
// Matches the face-strength mode enum in DNA modifier types.
slot_enum!(BevelFaceStrengthMode {
    None = 0, New = 1, Affected = 2, All = 3
});
slot_enum!(BevelMiter {
    Sharp = 0, Patch = 1, Arc = 2
});
slot_enum!(BevelVMesh {
    Adj = 0, Cutoff = 1
});
slot_enum!(BevelAffect {
    Vertices = 0, Edges = 1
});
// Normal face-strength values (stored per face, not just slot values).
slot_enum!(FaceStrength {
    Weak = -16384, Medium = 0, Strong = 16384
});
slot_enum!(SpaceInterpolationMethod {
    Cubic = 0, Linear = 1
});
slot_enum!(RelaxInterpolationMethod {
    Cubic = 0, Linear = 1
});
slot_enum!(FlattenMethod {
    BestFit = 0, Normal = 1, View = 2
});
slot_enum!(CurveInterpolation {
    Cubic = 0, Linear = 1
});
slot_enum!(CurveClampElevation {
    None = 0, Raise = 1, Lower = 2
});
slot_enum!(ToAnnotationMethod {
    Spread = 0, SpreadEvenly = 1, Project = 2
});
/// Cube-to-sphere mapping for the quad-sphere primitive. Even-area gives
/// a more even shape; even-angle makes axis vertices a perfect circle.
slot_enum!(QuadSphereMethod {
    EquiAngularEvenArea = 0, EquiAngular = 1
});

/// Parameters of `BM_mesh_esubdivide` (shared subdivide-edges helper).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BmEsubdivideParams {
    pub edge_hflag: u8,
    pub smooth: f32,
    pub smooth_falloff: i16,
    pub use_smooth_even: bool,
    pub fractal: f32,
    pub along_normal: f32,
    pub numcuts: i32,
    pub seltype: i32,
    pub cornertype: i32,
    pub use_single_edge: i16,
    pub use_grid_fill: i16,
    pub use_only_quads: i16,
    pub seed: i32,
}

/// Shared operator helpers declared by this header. `Bm` is the mesh
/// type of the consuming port; bodies live with the operator sources.
/// UV helpers fill the first available UV map for faces with `oflag`.
pub trait BmOperatorHelpers {
    fn bm_mesh_esubdivide(&mut self, params: &BmEsubdivideParams);
    fn bm_mesh_calc_uvs_grid(&mut self, x_segments: u32, y_segments: u32, oflag: i16, cd_loop_uv_offset: i32);
    fn bm_mesh_calc_uvs_sphere(&mut self, oflag: i16, cd_loop_uv_offset: i32);
    fn bm_mesh_calc_uvs_circle(&mut self, mat: &[[f32; 4]; 4], radius: f32, oflag: i16, cd_loop_uv_offset: i32);
    fn bm_mesh_calc_uvs_cone(
        &mut self,
        mat: &[[f32; 4]; 4],
        radius_top: f32,
        radius_bottom: f32,
        segments: i32,
        cap_ends: bool,
        oflag: i16,
        cd_loop_uv_offset: i32,
    );
    /// Expects tagged faces to be six quads, ordered by the caller.
    fn bm_mesh_calc_uvs_cube(&mut self, oflag: i16);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn abi_values() {
        assert_eq!(SubdFalloff::InvSquare.as_i32(), 7);
        assert_eq!(SimFace::Material.as_i32(), 201);
        assert_eq!(SimEdge::Freestyle.as_i32(), 109);
        assert_eq!(FaceStrength::Weak.as_i32(), -16384);
        assert_eq!(FaceStrength::from_i32(16384), Some(FaceStrength::Strong));
        assert_eq!(FaceStrength::from_i32(1), None);
        assert_eq!(QuadSphereMethod::from_i32(1), Some(QuadSphereMethod::EquiAngular));
        assert_eq!(BevelAffect::Edges.as_i32(), 1);
    }
}

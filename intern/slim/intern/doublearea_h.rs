//! Declarations of `doublearea`: twice the area of each input
//! triangle, either from a mesh `(V, F)` or from intrinsic edge
//! lengths. Definitions are included from `doublearea.cpp`
//! (see `doublearea_cpp.rs`).

pub const ORIGINAL_PATH: &str = "intern/slim/intern/doublearea.h";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";

/// Mesh overload: `v` is #V×dim vertex positions, `f` is #F×3
/// triangle indices; returns #F double areas. The result is signed
/// only for 2D input; for 3D input it is the (unsigned) magnitude.
/// Upstream known bug, kept as a note: for dim == 3 the Eigen version
/// is O(#V + #F), not just O(#F).
pub trait DoubleAreaMesh {
    fn doublearea_2d(v: &[[f64; 2]], f: &[[usize; 3]]) -> Vec<f64>;
    fn doublearea_3d(v: &[[f64; 3]], f: &[[usize; 3]]) -> Vec<f64>;
}

/// Edge-length overload: `l` is #F×3 edge lengths whose columns
/// correspond to edges [1,2], [2,0], [0,1] of each triangle (the
/// header spells them 23, 31, 12 in 1-based indexing); returns #F
/// (unsigned) double areas via Kahan's stable Heron formula.
pub trait DoubleAreaLengths {
    fn doublearea_from_lengths(l: &[[f64; 3]]) -> Vec<f64>;
}

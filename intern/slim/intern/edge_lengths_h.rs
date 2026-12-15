//! Declarations of `edge_lengths` / `squared_edge_lengths`: per-face
//! lengths of the edges opposite each triangle corner. Definitions
//! are included from `edge_lengths.cpp` (see `edge_lengths_cpp.rs`).

pub const ORIGINAL_PATH: &str = "intern/slim/intern/edge_lengths.h";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

/// Inputs shared by both functions: `v` is #V×3 vertex positions and
/// `f` is #F×3 triangle indices. (The upstream doc comment also
/// mentions #F×2 edge lists and #T×4 tetrahedra, but the
/// implementation asserts exactly 3 columns, so only triangles are
/// declared here.)
///
/// Output shape: #F×3, where column `k` is the (squared) length of
/// the edge opposite corner `k`, i.e. columns correspond to edges
/// [1,2], [2,0], [0,1].
pub trait EdgeLengths {
    fn edge_lengths(v: &[[f64; 3]], f: &[[usize; 3]]) -> Vec<[f64; 3]>;
    fn squared_edge_lengths(v: &[[f64; 3]], f: &[[usize; 3]]) -> Vec<[f64; 3]>;
}

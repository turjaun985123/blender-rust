//! matrix_util.h: semi-definite symmetric eigen declaration (OGF).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/matrix_util.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";
/// Column-symmetric storage index for (i, j), i<=j: m11,m12,m22,m13,m23,m33,...
pub fn packed_index(i: usize, j: usize) -> usize {
    let (lo, hi) = if i <= j { (i, j) } else { (j, i) };
    hi * (hi + 1) / 2 + lo }
pub fn packed_size(n: usize) -> usize { n * (n + 1) / 2 }
pub fn unpack(mat: &[f64], n: usize) -> Vec<Vec<f64>> {
    (0..n).map(|i| (0..n).map(|j| mat[packed_index(i, j)]).collect()).collect() }
pub fn pack(full: &[Vec<f64>]) -> Vec<f64> {
    let n = full.len();
    let mut out = vec![0.0; packed_size(n)];
    for i in 0..n { for j in 0..n { out[packed_index(i, j)] = full[i][j]; } }
    out }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(packed_size(3), 6);
        assert_eq!(packed_index(0, 0), 0); assert_eq!(packed_index(0, 1), 1);
        assert_eq!(packed_index(1, 1), 2); assert_eq!(packed_index(0, 2), 3);
        assert_eq!(packed_index(1, 2), 4); assert_eq!(packed_index(2, 2), 5);
        let full = vec![vec![1.0,2.0],vec![2.0,3.0]];
        assert_eq!(unpack(&pack(&full), 2), full); } }

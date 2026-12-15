//! Rust counterpart of upstream Blender file
//! `intern/eigen/intern/matrix.h`.
//!
//! Declaration of the 4x4 inversion entry point. The original takes
//! `float[4][4]` in Blender's column-major convention (four columns of
//! four floats) and returns whether the matrix was invertible; on
//! failure the output is zeroed. Expressed here with fixed-size
//! arrays; the implementation lives in the counterpart of
//! `matrix.cc`. Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/intern/matrix.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 22;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Include guard of the original header.
pub const INCLUDE_GUARD: &str = "__EIGEN3_MATRIX_C_API_H__";

/// Name of the declared entry point.
pub const ENTRY_POINT: &str = "EIG_invert_m4_m4";

/// Matrix dimension of the entry point.
pub const SIZE: usize = 4;

/// A 4x4 matrix in Blender/Eigen column-major layout:
/// `matrix[column][row]`, matching `float matrix[4][4]`.
pub type Mat4 = [[f32; SIZE]; SIZE];

/// The identity matrix.
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// The zero matrix — what the original writes to the output when the
/// input is not invertible.
pub const ZERO: Mat4 = [[0.0; SIZE]; SIZE];

/// Outcome of `EIG_invert_m4_m4`: the inverse (or [`ZERO`]) plus the
/// invertibility flag the original returns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvertResult {
    pub inverse: Mat4,
    pub invertible: bool,
}

impl InvertResult {
    /// The failure outcome: zeroed output, `false` return.
    pub fn not_invertible() -> Self {
        InvertResult {
            inverse: ZERO,
            invertible: false,
        }
    }
}

/// Flatten a matrix to the 16-float column-major buffer the original
/// copies with `memcpy`.
pub fn flatten(matrix: &Mat4) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for (col, column) in matrix.iter().enumerate() {
        out[col * SIZE..col * SIZE + SIZE].copy_from_slice(column);
    }
    out
}

/// Inverse of [`flatten`].
pub fn unflatten(flat: &[f32; 16]) -> Mat4 {
    let mut out = ZERO;
    for col in 0..SIZE {
        out[col].copy_from_slice(&flat[col * SIZE..col * SIZE + SIZE]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatten_is_column_major() {
        let mut m = ZERO;
        m[2][1] = 7.0; // column 2, row 1
        let flat = flatten(&m);
        assert_eq!(flat[2 * 4 + 1], 7.0);
        assert_eq!(unflatten(&flat), m);
    }

    #[test]
    fn failure_outcome_is_zeroed() {
        let result = InvertResult::not_invertible();
        assert!(!result.invertible);
        assert_eq!(result.inverse, ZERO);
    }

    #[test]
    fn identity_round_trip() {
        assert_eq!(unflatten(&flatten(&IDENTITY)), IDENTITY);
    }
}

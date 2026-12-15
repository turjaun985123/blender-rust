//! Rust counterpart of upstream Blender file
//! `intern/eigen/intern/matrix.cc`.
//!
//! `EIG_invert_m4_m4`: invert a column-major 4x4 matrix. The original
//! calls Eigen's `computeInverseWithCheck` with a zero threshold and
//! zeroes the output when not invertible; that external call is
//! recorded as an [`EigenAction`] and the inversion is computed here
//! with Gauss-Jordan elimination with partial pivoting over a
//! stand-in matrix, preserving the contract. Self-contained (not
//! module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/intern/matrix.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 42;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Eigen computeInverseWithCheck call recorded as action, Gauss-Jordan stand-in used";

/// Matrix dimension.
pub const SIZE: usize = 4;

/// A 4x4 matrix in column-major layout: `matrix[column][row]`.
pub type Mat4 = [[f32; SIZE]; SIZE];

/// The zero matrix written on failure.
pub const ZERO: Mat4 = [[0.0; SIZE]; SIZE];

/// External Eigen operations the original performs, recorded instead
/// of executed against the Eigen library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EigenAction {
    /// `Map<Matrix4f>` view over the caller's buffer.
    MapMatrix,
    /// `computeInverseWithCheck(R, invertible, 0.0f)`.
    ComputeInverseWithCheck,
    /// `R = Matrix4f::Zero()` on the not-invertible path.
    ZeroResult,
    /// `memcpy(inverse, R.data(), sizeof(float) * 16)`.
    CopyResult,
}

/// Outcome of the inversion: output matrix, invertibility flag (the
/// original's return value) and the recorded Eigen actions.
#[derive(Debug, Clone, PartialEq)]
pub struct InvertOutcome {
    pub inverse: Mat4,
    pub invertible: bool,
    pub actions: Vec<EigenAction>,
}

/// Counterpart of `EIG_invert_m4_m4`.
pub fn eig_invert_m4_m4(matrix: &Mat4) -> InvertOutcome {
    let mut actions = vec![EigenAction::MapMatrix, EigenAction::ComputeInverseWithCheck];

    // Augmented matrix [A | I] in f64, row-major rows for elimination.
    let mut aug = [[0.0f64; 8]; SIZE];
    for row in 0..SIZE {
        for col in 0..SIZE {
            aug[row][col] = matrix[col][row] as f64;
        }
        aug[row][SIZE + row] = 1.0;
    }

    let mut invertible = true;
    for col in 0..SIZE {
        // Partial pivoting: largest magnitude in this column.
        let mut pivot = col;
        for row in (col + 1)..SIZE {
            if aug[row][col].abs() > aug[pivot][col].abs() {
                pivot = row;
            }
        }
        if aug[pivot][col].abs() < 1e-12 {
            invertible = false;
            break;
        }
        aug.swap(col, pivot);
        let div = aug[col][col];
        for j in 0..8 {
            aug[col][j] /= div;
        }
        for row in 0..SIZE {
            if row != col {
                let factor = aug[row][col];
                if factor != 0.0 {
                    for j in 0..8 {
                        aug[row][j] -= factor * aug[col][j];
                    }
                }
            }
        }
    }

    if !invertible {
        actions.push(EigenAction::ZeroResult);
        actions.push(EigenAction::CopyResult);
        return InvertOutcome {
            inverse: ZERO,
            invertible: false,
            actions,
        };
    }

    let mut inverse = ZERO;
    for row in 0..SIZE {
        for col in 0..SIZE {
            inverse[col][row] = aug[row][SIZE + col] as f32;
        }
    }
    actions.push(EigenAction::CopyResult);
    InvertOutcome {
        inverse,
        invertible: true,
        actions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> Mat4 {
        let mut m = ZERO;
        for i in 0..SIZE {
            m[i][i] = 1.0;
        }
        m
    }

    #[test]
    fn identity_inverts_to_itself() {
        let out = eig_invert_m4_m4(&identity());
        assert!(out.invertible);
        assert_eq!(out.inverse, identity());
    }

    #[test]
    fn scale_and_translate() {
        // Column-major: scale x by 2, translate z by 5 (column 3).
        let mut m = identity();
        m[0][0] = 2.0;
        m[3][2] = 5.0;
        let out = eig_invert_m4_m4(&m);
        assert!(out.invertible);
        assert!((out.inverse[0][0] - 0.5).abs() < 1e-6);
        assert!((out.inverse[3][2] + 5.0).abs() < 1e-6);
    }

    #[test]
    fn singular_matrix_zeroed() {
        let out = eig_invert_m4_m4(&ZERO);
        assert!(!out.invertible);
        assert_eq!(out.inverse, ZERO);
        assert!(out.actions.contains(&EigenAction::ZeroResult));
    }
}

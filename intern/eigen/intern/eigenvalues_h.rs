//! Rust counterpart of upstream Blender file
//! `intern/eigen/intern/eigenvalues.h`.
//!
//! Declaration of the self-adjoint eigen solver entry point. The
//! original is a single `extern "C"` function over raw buffers; here
//! the signature is expressed with slices, keeping the original's
//! contract: column-major square input, optional outputs (a null
//! pointer in C is `None` here), `false` when the decomposition
//! fails. The implementation lives in the counterpart of
//! `eigenvalues.cc`; this file is self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/intern/eigenvalues.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Include guard of the original header.
pub const INCLUDE_GUARD: &str = "__EIGEN3_EIGENVALUES_C_API_H__";

/// Name of the declared entry point.
pub const ENTRY_POINT: &str = "EIG_self_adjoint_eigen_solve";

/// Request shape of `EIG_self_adjoint_eigen_solve`: a `size` x `size`
/// column-major symmetric matrix plus which outputs the caller wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EigenSolveRequest {
    pub size: usize,
    /// Caller passed a non-null `r_eigen_values` buffer.
    pub want_eigen_values: bool,
    /// Caller passed a non-null `r_eigen_vectors` buffer.
    pub want_eigen_vectors: bool,
}

impl EigenSolveRequest {
    /// Number of floats in the input matrix buffer.
    pub fn matrix_len(&self) -> usize {
        self.size * self.size
    }

    /// Number of floats the eigen-values output needs (0 if unwanted).
    pub fn eigen_values_len(&self) -> usize {
        if self.want_eigen_values {
            self.size
        } else {
            0
        }
    }

    /// Number of floats the eigen-vectors output needs (0 if unwanted).
    /// Vectors are stored column-major, one eigenvector per column, in
    /// the same order as the eigenvalues.
    pub fn eigen_vectors_len(&self) -> usize {
        if self.want_eigen_vectors {
            self.size * self.size
        } else {
            0
        }
    }

    /// Whether the given buffer length satisfies the contract. A
    /// zero-size matrix is rejected: callers never legitimately hand
    /// Eigen an empty map.
    pub fn buffers_valid(&self, matrix_len: usize) -> bool {
        self.size > 0 && matrix_len == self.matrix_len()
    }
}

/// Result shape of a successful solve: eigenvalues in ascending order
/// (Eigen's `SelfAdjointEigenSolver` ordering) and, when requested,
/// the matching eigenvectors as columns.
#[derive(Debug, Clone, PartialEq)]
pub struct EigenSolveResult {
    pub eigen_values: Option<Vec<f32>>,
    pub eigen_vectors: Option<Vec<f32>>,
}

impl EigenSolveResult {
    /// Whether eigenvalues are in non-decreasing order, as the
    /// original guarantees.
    pub fn values_ascending(&self) -> bool {
        match &self.eigen_values {
            None => true,
            Some(values) => values.windows(2).all(|w| w[0] <= w[1]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_buffer_sizes() {
        let req = EigenSolveRequest {
            size: 3,
            want_eigen_values: true,
            want_eigen_vectors: false,
        };
        assert_eq!(req.matrix_len(), 9);
        assert_eq!(req.eigen_values_len(), 3);
        assert_eq!(req.eigen_vectors_len(), 0);
        assert!(req.buffers_valid(9));
        assert!(!req.buffers_valid(8));
    }

    #[test]
    fn zero_size_rejected() {
        let req = EigenSolveRequest {
            size: 0,
            want_eigen_values: true,
            want_eigen_vectors: true,
        };
        assert!(!req.buffers_valid(0));
    }

    #[test]
    fn ascending_check() {
        let ok = EigenSolveResult {
            eigen_values: Some(vec![-1.0, 0.5, 2.0]),
            eigen_vectors: None,
        };
        assert!(ok.values_ascending());
        let bad = EigenSolveResult {
            eigen_values: Some(vec![2.0, -1.0]),
            eigen_vectors: None,
        };
        assert!(!bad.values_ascending());
    }
}

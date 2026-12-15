//! Rust counterpart of upstream Blender file
//! `intern/eigen/intern/svd.h`.
//!
//! Declaration of the square-matrix SVD entry point. The original is
//! a single `extern "C"` function over raw buffers with optional
//! outputs (null pointer = not wanted); it returns nothing, so there
//! is no failure channel. Expressed here with a request/result shape;
//! the implementation lives in the counterpart of `svd.cc`.
//! Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/intern/svd.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 23;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Include guard of the original header.
pub const INCLUDE_GUARD: &str = "__EIGEN3_SVD_C_API_H__";

/// Name of the declared entry point.
pub const ENTRY_POINT: &str = "EIG_svd_square_matrix";

/// Request shape of `EIG_svd_square_matrix`: a `size` x `size`
/// column-major matrix decomposed as `A = U * diag(S) * V^T`, with
/// each output independently optional.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SvdRequest {
    /// Matrix dimension (rows == columns; the original only supports
    /// square input, which is why thin U/V suffice).
    pub size: usize,
    /// Caller passed a non-null `r_U` buffer.
    pub want_u: bool,
    /// Caller passed a non-null `r_S` buffer.
    pub want_s: bool,
    /// Caller passed a non-null `r_V` buffer.
    pub want_v: bool,
}

impl SvdRequest {
    /// Number of floats in the input matrix buffer.
    pub fn matrix_len(&self) -> usize {
        self.size * self.size
    }

    /// Floats needed for `r_U` (0 if unwanted). Column-major.
    pub fn u_len(&self) -> usize {
        if self.want_u {
            self.size * self.size
        } else {
            0
        }
    }

    /// Floats needed for `r_S` (0 if unwanted): one singular value
    /// per dimension, in descending order.
    pub fn s_len(&self) -> usize {
        if self.want_s {
            self.size
        } else {
            0
        }
    }

    /// Floats needed for `r_V` (0 if unwanted). Column-major; note
    /// the original returns V itself, not V transposed.
    pub fn v_len(&self) -> usize {
        if self.want_v {
            self.size * self.size
        } else {
            0
        }
    }

    /// Eigen computation flags the original derives from the null
    /// checks: `ComputeThinU` / `ComputeThinV`, as booleans because
    /// the flag values are Eigen-internal.
    pub fn compute_flags(&self) -> (bool, bool) {
        (self.want_u, self.want_v)
    }
}

/// Result shape of the decomposition.
#[derive(Debug, Clone, PartialEq)]
pub struct SvdResult {
    pub u: Option<Vec<f32>>,
    pub s: Option<Vec<f32>>,
    pub v: Option<Vec<f32>>,
}

impl SvdResult {
    /// Whether the singular values are non-negative and in descending
    /// order, as Eigen's `JacobiSVD` guarantees.
    pub fn singular_values_valid(&self) -> bool {
        match &self.s {
            None => true,
            Some(s) => s.iter().all(|&x| x >= 0.0) && s.windows(2).all(|w| w[0] >= w[1]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_buffer_sizes() {
        let req = SvdRequest {
            size: 4,
            want_u: true,
            want_s: true,
            want_v: false,
        };
        assert_eq!(req.matrix_len(), 16);
        assert_eq!(req.u_len(), 16);
        assert_eq!(req.s_len(), 4);
        assert_eq!(req.v_len(), 0);
        assert_eq!(req.compute_flags(), (true, false));
    }

    #[test]
    fn singular_value_validation() {
        let ok = SvdResult {
            u: None,
            s: Some(vec![3.0, 1.0, 0.0]),
            v: None,
        };
        assert!(ok.singular_values_valid());
        let bad = SvdResult {
            u: None,
            s: Some(vec![1.0, 3.0]),
            v: None,
        };
        assert!(!bad.singular_values_valid());
    }
}

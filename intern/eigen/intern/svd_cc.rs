//! Rust counterpart of upstream Blender file
//! `intern/eigen/intern/svd.cc`.
//!
//! `EIG_svd_square_matrix`: SVD of a square column-major matrix,
//! `A = U * diag(S) * V^T`, each output optional. The original runs
//! Eigen's `JacobiSVD` with thin-U/V flags derived from the null
//! checks; that external call is recorded as an [`SvdAction`] and the
//! decomposition is computed here with one-sided Jacobi rotations
//! over a stand-in dense matrix, preserving the contract (singular
//! values descending, V returned untransposed). Self-contained (not
//! module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/intern/svd.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 61;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Eigen JacobiSVD call recorded as action, one-sided Jacobi stand-in used";

/// External Eigen operations the original performs, recorded instead
/// of executed against the Eigen library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvdAction {
    /// `JacobiSVD<MatrixXf, NoQRPreconditioner>` construction with
    /// the thin-U/V flags.
    ComputeJacobiSvd {
        size: usize,
        compute_thin_u: bool,
        compute_thin_v: bool,
    },
    /// Copy `matrixU()` into the caller's buffer.
    CopyU,
    /// Copy `singularValues()` into the caller's buffer.
    CopyS,
    /// Copy `matrixV()` into the caller's buffer.
    CopyV,
}

/// Outcome of the decomposition (the original returns void).
#[derive(Debug, Clone, PartialEq)]
pub struct SvdOutcome {
    pub u: Option<Vec<f32>>,
    pub s: Option<Vec<f32>>,
    pub v: Option<Vec<f32>>,
    pub actions: Vec<SvdAction>,
}

/// Counterpart of `EIG_svd_square_matrix`.
///
/// `matrix` is `size * size` floats, column-major. The `want_*`
/// flags mirror the original's null-pointer checks and drive the
/// recorded thin-U/V computation flags exactly as in the original.
pub fn eig_svd_square_matrix(
    size: usize,
    matrix: &[f32],
    want_u: bool,
    want_s: bool,
    want_v: bool,
) -> SvdOutcome {
    let mut actions = vec![SvdAction::ComputeJacobiSvd {
        size,
        compute_thin_u: want_u,
        compute_thin_v: want_v,
    }];
    if size == 0 || matrix.len() != size * size {
        return SvdOutcome {
            u: None,
            s: None,
            v: None,
            actions,
        };
    }
    let n = size;

    // Columns of A in f64; one-sided Jacobi orthogonalizes them,
    // accumulating rotations into V. Afterwards column i of the
    // working matrix is sigma_i * u_i.
    let mut cols: Vec<Vec<f64>> = (0..n)
        .map(|col| (0..n).map(|row| matrix[col * n + row] as f64).collect())
        .collect();
    let mut v_cols: Vec<Vec<f64>> = (0..n)
        .map(|col| {
            let mut e = vec![0.0; n];
            e[col] = 1.0;
            e
        })
        .collect();

    for _sweep in 0..100 {
        let mut converged = true;
        for p in 0..n {
            for q in (p + 1)..n {
                let alpha: f64 = cols[p].iter().map(|x| x * x).sum();
                let beta: f64 = cols[q].iter().map(|x| x * x).sum();
                let gamma: f64 = cols[p]
                    .iter()
                    .zip(cols[q].iter())
                    .map(|(x, y)| x * y)
                    .sum();
                if gamma.abs() <= 1e-12 * (alpha * beta).sqrt().max(1e-300) {
                    continue;
                }
                converged = false;
                let zeta = (beta - alpha) / (2.0 * gamma);
                let t = zeta.signum() / (zeta.abs() + (zeta * zeta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = c * t;
                for k in 0..n {
                    let ap = cols[p][k];
                    let aq = cols[q][k];
                    cols[p][k] = c * ap - s * aq;
                    cols[q][k] = s * ap + c * aq;
                    let vp = v_cols[p][k];
                    let vq = v_cols[q][k];
                    v_cols[p][k] = c * vp - s * vq;
                    v_cols[q][k] = s * vp + c * vq;
                }
            }
        }
        if converged {
            break;
        }
    }

    // Singular values are the column norms; sort descending (Eigen's
    // ordering), permuting U and V columns to match.
    let sigmas: Vec<f64> = cols
        .iter()
        .map(|col| col.iter().map(|x| x * x).sum::<f64>().sqrt())
        .collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| sigmas[j].partial_cmp(&sigmas[i]).unwrap());

    let s_out = if want_s {
        actions.push(SvdAction::CopyS);
        Some(order.iter().map(|&i| sigmas[i] as f32).collect())
    } else {
        None
    };
    let u_out = if want_u {
        actions.push(SvdAction::CopyU);
        let mut out = vec![0.0f32; n * n];
        for (new_col, &old_col) in order.iter().enumerate() {
            let sigma = sigmas[old_col];
            for row in 0..n {
                out[new_col * n + row] = if sigma > 0.0 {
                    (cols[old_col][row] / sigma) as f32
                } else {
                    0.0
                };
            }
        }
        Some(out)
    } else {
        None
    };
    let v_out = if want_v {
        actions.push(SvdAction::CopyV);
        let mut out = vec![0.0f32; n * n];
        for (new_col, &old_col) in order.iter().enumerate() {
            for row in 0..n {
                out[new_col * n + row] = v_cols[old_col][row] as f32;
            }
        }
        Some(out)
    } else {
        None
    };

    SvdOutcome {
        u: u_out,
        s: s_out,
        v: v_out,
        actions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_singular_values() {
        // Column-major diag(1, 3): singular values descending 3, 1.
        let out = eig_svd_square_matrix(2, &[1.0, 0.0, 0.0, 3.0], true, true, true);
        let s = out.s.unwrap();
        assert!((s[0] - 3.0).abs() < 1e-6);
        assert!((s[1] - 1.0).abs() < 1e-6);
        assert!(out.u.is_some() && out.v.is_some());
    }

    #[test]
    fn reconstruction() {
        // A = [[1,2],[3,4]] column-major; check U diag(S) V^T == A.
        let a = [1.0f32, 3.0, 2.0, 4.0];
        let out = eig_svd_square_matrix(2, &a, true, true, true);
        let (u, s, v) = (out.u.unwrap(), out.s.unwrap(), out.v.unwrap());
        for col in 0..2 {
            for row in 0..2 {
                let mut sum = 0.0f32;
                for k in 0..2 {
                    sum += u[k * 2 + row] * s[k] * v[k * 2 + col];
                }
                assert!((sum - a[col * 2 + row]).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn flags_follow_null_checks() {
        let out = eig_svd_square_matrix(1, &[2.0], false, true, false);
        assert_eq!(
            out.actions[0],
            SvdAction::ComputeJacobiSvd {
                size: 1,
                compute_thin_u: false,
                compute_thin_v: false,
            }
        );
        assert!(out.u.is_none() && out.v.is_none());
        assert_eq!(out.s.unwrap(), vec![2.0]);
    }
}

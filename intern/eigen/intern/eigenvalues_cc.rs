//! Rust counterpart of upstream Blender file
//! `intern/eigen/intern/eigenvalues.cc`.
//!
//! `EIG_self_adjoint_eigen_solve`: eigen-decomposition of a symmetric
//! (self-adjoint) column-major matrix. The original maps the buffers
//! into Eigen and runs `SelfAdjointEigenSolver`; that external call
//! is recorded as an [`EigenAction`] and the decomposition itself is
//! computed here with the cyclic Jacobi rotation method over a
//! stand-in dense matrix, preserving the contract: eigenvalues
//! ascending, eigenvectors as matching columns, optional outputs,
//! `false` on failure. Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/eigen/intern/eigenvalues.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Eigen SelfAdjointEigenSolver call recorded as action, Jacobi stand-in used";

/// External Eigen operations the original performs, recorded instead
/// of executed against the Eigen library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EigenAction {
    /// `SelfAdjointEigenSolver<MatrixXf>::compute(Map<MatrixXf>(...))`.
    ComputeSelfAdjoint { size: usize },
    /// `eigen_solver.info() == Success` check.
    CheckInfo,
    /// Copy `eigenvalues()` into the caller's buffer.
    CopyEigenValues,
    /// Copy `eigenvectors()` into the caller's buffer.
    CopyEigenVectors,
}

/// Outcome of a solve, mirroring the original's bool return plus the
/// optional output buffers.
#[derive(Debug, Clone, PartialEq)]
pub struct EigenSolveOutcome {
    pub success: bool,
    pub eigen_values: Option<Vec<f32>>,
    pub eigen_vectors: Option<Vec<f32>>,
    pub actions: Vec<EigenAction>,
}

/// Counterpart of `EIG_self_adjoint_eigen_solve`.
///
/// `matrix` is `size * size` floats, column-major, assumed symmetric
/// (only the symmetric part matters, as with Eigen's solver, which
/// reads one triangle). `want_values` / `want_vectors` mirror the
/// original's null-pointer checks.
pub fn eig_self_adjoint_eigen_solve(
    size: usize,
    matrix: &[f32],
    want_values: bool,
    want_vectors: bool,
) -> EigenSolveOutcome {
    let mut actions = vec![EigenAction::ComputeSelfAdjoint { size }];
    let fail = |actions: Vec<EigenAction>| EigenSolveOutcome {
        success: false,
        eigen_values: None,
        eigen_vectors: None,
        actions,
    };
    if size == 0 || matrix.len() != size * size || matrix.iter().any(|x| !x.is_finite()) {
        actions.push(EigenAction::CheckInfo);
        return fail(actions);
    }

    // Working copy in f64, row-major a[row][col]; symmetrize so the
    // result matches the self-adjoint contract even if the caller
    // filled only one triangle imperfectly.
    let n = size;
    let mut a = vec![vec![0.0f64; n]; n];
    for col in 0..n {
        for row in 0..n {
            a[row][col] = matrix[col * n + row] as f64;
        }
    }
    for i in 0..n {
        for j in (i + 1)..n {
            let avg = 0.5 * (a[i][j] + a[j][i]);
            a[i][j] = avg;
            a[j][i] = avg;
        }
    }
    // Eigenvector accumulator, columns are eigenvectors.
    let mut v = vec![vec![0.0f64; n]; n];
    for i in 0..n {
        v[i][i] = 1.0;
    }

    // Cyclic Jacobi sweeps until the off-diagonal mass vanishes.
    for _sweep in 0..100 {
        let off: f64 = (0..n)
            .flat_map(|i| (0..n).map(move |j| (i, j)))
            .filter(|(i, j)| i != j)
            .map(|(i, j)| a[i][j] * a[i][j])
            .sum::<f64>()
            .sqrt();
        if off < 1e-12 {
            break;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                if a[p][q].abs() < 1e-15 {
                    continue;
                }
                let theta = 0.5 * (a[q][q] - a[p][p]) / a[p][q];
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let akp = a[k][p];
                    let akq = a[k][q];
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let apk = a[p][k];
                    let aqk = a[q][k];
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
                for k in 0..n {
                    let vkp = v[k][p];
                    let vkq = v[k][q];
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
    }

    actions.push(EigenAction::CheckInfo);

    // Eigen returns eigenvalues in ascending order; sort to match.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| a[i][i].partial_cmp(&a[j][j]).unwrap());

    let eigen_values = if want_values {
        actions.push(EigenAction::CopyEigenValues);
        Some(order.iter().map(|&i| a[i][i] as f32).collect())
    } else {
        None
    };
    let eigen_vectors = if want_vectors {
        actions.push(EigenAction::CopyEigenVectors);
        let mut out = vec![0.0f32; n * n];
        for (new_col, &old_col) in order.iter().enumerate() {
            for row in 0..n {
                out[new_col * n + row] = v[row][old_col] as f32;
            }
        }
        Some(out)
    } else {
        None
    };

    EigenSolveOutcome {
        success: true,
        eigen_values,
        eigen_vectors,
        actions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_matrix() {
        // Column-major diag(3, 1): eigenvalues ascending 1, 3.
        let out = eig_self_adjoint_eigen_solve(2, &[3.0, 0.0, 0.0, 1.0], true, true);
        assert!(out.success);
        let values = out.eigen_values.unwrap();
        assert!((values[0] - 1.0).abs() < 1e-6);
        assert!((values[1] - 3.0).abs() < 1e-6);
        assert!(out.actions.contains(&EigenAction::CopyEigenVectors));
    }

    #[test]
    fn symmetric_off_diagonal() {
        // [[2,1],[1,2]] has eigenvalues 1 and 3.
        let out = eig_self_adjoint_eigen_solve(2, &[2.0, 1.0, 1.0, 2.0], true, false);
        assert!(out.success);
        let values = out.eigen_values.unwrap();
        assert!((values[0] - 1.0).abs() < 1e-5);
        assert!((values[1] - 3.0).abs() < 1e-5);
        assert!(out.eigen_vectors.is_none());
    }

    #[test]
    fn invalid_input_fails() {
        assert!(!eig_self_adjoint_eigen_solve(0, &[], true, true).success);
        assert!(!eig_self_adjoint_eigen_solve(2, &[1.0, 2.0], true, true).success);
        assert!(!eig_self_adjoint_eigen_solve(1, &[f32::NAN], true, true).success);
    }
}

//! Rust port of upstream Blender file
//! `source/blender/simulation/intern/ConstrainedConjugateGradient.h`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//!
//! A preconditioned conjugate-gradient solver for sparse self-adjoint
//! `A x = b` with an extra constraint *filter* matrix `S` (Baraff-Witkin
//! style): every residual and search direction is projected through `S`,
//! so constrained degrees of freedom never move. Upstream this is an
//! Eigen `IterativeSolverBase` subclass templated on the matrix types;
//! here the matrix, filter and preconditioner are operator closures over
//! dense `f32` vectors, which is how the cloth solver consumes it.
//! Original algorithm reimplemented; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/simulation/intern/ConstrainedConjugateGradient.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 318;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Outcome of a solve, mirroring Eigen's `ComputationInfo` subset used
/// by the upstream class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComputationInfo {
    Success,
    NoConvergence,
    InvalidInput,
}

/// Which triangular part of a self-adjoint matrix an operator reads.
/// Upstream defaults to `Lower`; the operator closures here are expected
/// to already apply the full symmetric product, so this is bookkeeping
/// for callers building such an operator from stored triangle data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpLo {
    Lower,
    Upper,
}

/// Low-level constrained CG (`internal::constrained_conjugate_gradient`).
///
/// `mat` applies `A`, `filter` applies the constraint projection `S`,
/// `precond` approximately solves `A z = r`. On entry `x` holds the
/// initial guess; `iters`/`tol_error` carry the iteration cap and the
/// relative tolerance in, and the performed iterations and estimated
/// relative error out — exactly the upstream in/out convention.
pub fn constrained_conjugate_gradient(
    mat: &dyn Fn(&[f32], &mut [f32]),
    rhs: &[f32],
    x: &mut [f32],
    filter: &dyn Fn(&[f32], &mut [f32]),
    precond: &dyn Fn(&[f32], &mut [f32]),
    iters: &mut usize,
    tol_error: &mut f32,
) {
    let n = rhs.len();
    let tol = *tol_error;
    let max_iters = *iters;

    let dot = |a: &[f32], b: &[f32]| -> f32 { a.iter().zip(b).map(|(u, v)| u * v).sum() };

    // residual = S (b - A x)
    let mut tmp = vec![0.0f32; n];
    mat(x, &mut tmp);
    let mut residual: Vec<f32> = rhs.iter().zip(&tmp).map(|(b, t)| b - t).collect();
    let mut filtered = vec![0.0f32; n];
    filter(&residual, &mut filtered);
    residual.copy_from_slice(&filtered);

    // ||S b||^2, the scale the tolerance is relative to.
    filter(rhs, &mut filtered);
    let rhs_norm2 = dot(&filtered, &filtered);
    if rhs_norm2 == 0.0 {
        // Upstream zeroes the solution here (constrained result TODO).
        x.iter_mut().for_each(|v| *v = 0.0);
        *iters = 0;
        *tol_error = 0.0;
        return;
    }
    let threshold = tol * tol * rhs_norm2;
    let mut residual_norm2 = dot(&residual, &residual);
    if residual_norm2 < threshold {
        *iters = 0;
        *tol_error = (residual_norm2 / rhs_norm2).sqrt();
        return;
    }

    // p = S M^-1 residual
    let mut z = vec![0.0f32; n];
    precond(&residual, &mut z);
    let mut p = vec![0.0f32; n];
    filter(&z, &mut p);
    let mut abs_new = dot(&residual, &p);

    let mut i = 0usize;
    while i < max_iters {
        // tmp = S (A p), the bottleneck product.
        mat(&p, &mut tmp);
        filter(&tmp.clone(), &mut tmp);

        let alpha = abs_new / dot(&p, &tmp);
        for k in 0..n {
            x[k] += alpha * p[k];
            residual[k] -= alpha * tmp[k];
        }
        residual_norm2 = dot(&residual, &residual);
        if residual_norm2 < threshold {
            break;
        }
        precond(&residual, &mut z);
        let abs_old = abs_new;
        abs_new = dot(&residual, &z);
        let beta = abs_new / abs_old;
        // p = S (z + beta p)
        let combined: Vec<f32> = z.iter().zip(&p).map(|(zv, pv)| zv + beta * pv).collect();
        filter(&combined, &mut p);
        i += 1;
    }
    *tol_error = (residual_norm2 / rhs_norm2).sqrt();
    *iters = i;
}

/// Identity preconditioner (Eigen's `IdentityPreconditioner` analogue).
pub fn identity_preconditioner(r: &[f32], z: &mut [f32]) {
    z.copy_from_slice(r);
}

/// Diagonal (Jacobi) preconditioner from the matrix diagonal; zero or
/// non-finite diagonal entries fall back to 1, as Eigen's does.
pub fn diagonal_preconditioner<'a>(diag: &'a [f32]) -> impl Fn(&[f32], &mut [f32]) + 'a {
    move |r: &[f32], z: &mut [f32]| {
        for k in 0..r.len() {
            let d = diag.get(k).copied().unwrap_or(1.0);
            z[k] = if d != 0.0 && d.is_finite() { r[k] / d } else { r[k] };
        }
    }
}

/// The solver class: holds the operators plus Eigen-style settings
/// (`setMaxIterations`, `setTolerance`) and last-solve diagnostics
/// (`iterations`, `error`, `info`).
pub struct ConstrainedConjugateGradient<'a> {
    mat: &'a dyn Fn(&[f32], &mut [f32]),
    filter: &'a dyn Fn(&[f32], &mut [f32]),
    precond: &'a dyn Fn(&[f32], &mut [f32]),
    pub up_lo: UpLo,
    max_iterations: usize,
    tolerance: f32,
    iterations: usize,
    error: f32,
    info: ComputationInfo,
    initialized: bool,
}

impl<'a> ConstrainedConjugateGradient<'a> {
    /// Default settings mirror Eigen: max iterations = problem size
    /// (set on `compute`), tolerance = machine epsilon.
    pub fn new(
        mat: &'a dyn Fn(&[f32], &mut [f32]),
        filter: &'a dyn Fn(&[f32], &mut [f32]),
        precond: &'a dyn Fn(&[f32], &mut [f32]),
    ) -> Self {
        Self {
            mat,
            filter,
            precond,
            up_lo: UpLo::Lower,
            max_iterations: 0,
            tolerance: f32::EPSILON,
            iterations: 0,
            error: 0.0,
            info: ComputationInfo::InvalidInput,
            initialized: false,
        }
    }

    /// `compute(A)`: bind the problem size; operators were supplied at
    /// construction (upstream stores a reference to the matrix).
    pub fn compute(&mut self, size: usize) {
        if self.max_iterations == 0 {
            self.max_iterations = size;
        }
        self.initialized = true;
    }

    pub fn set_max_iterations(&mut self, iters: usize) {
        self.max_iterations = iters;
    }
    pub fn set_tolerance(&mut self, tol: f32) {
        self.tolerance = tol;
    }
    pub fn max_iterations(&self) -> usize {
        self.max_iterations
    }
    pub fn tolerance(&self) -> f32 {
        self.tolerance
    }
    pub fn iterations(&self) -> usize {
        self.iterations
    }
    pub fn error(&self) -> f32 {
        self.error
    }
    pub fn info(&self) -> ComputationInfo {
        self.info
    }

    /// Solve with an explicit initial guess (`solveWithGuess`).
    pub fn solve_with_guess(&mut self, b: &[f32], x0: &[f32]) -> Vec<f32> {
        assert!(self.initialized, "solver not initialized (call compute)");
        assert_eq!(b.len(), x0.len(), "rhs/guess size mismatch");
        let mut x = x0.to_vec();
        self.iterations = self.max_iterations;
        self.error = self.tolerance;
        constrained_conjugate_gradient(
            self.mat,
            b,
            &mut x,
            self.filter,
            self.precond,
            &mut self.iterations,
            &mut self.error,
        );
        self.info = if self.error <= self.tolerance {
            ComputationInfo::Success
        } else {
            ComputationInfo::NoConvergence
        };
        x
    }

    /// Solve from the upstream default guess. Note the upstream `_solve`
    /// seeds `x` with ones, not zeros — preserved here deliberately.
    pub fn solve(&mut self, b: &[f32]) -> Vec<f32> {
        let ones = vec![1.0f32; b.len()];
        self.solve_with_guess(b, &ones)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(v: &[f32], out: &mut [f32]) {
        out.copy_from_slice(v);
    }

    #[test]
    fn solves_diagonal_system() {
        // A = diag(2, 4), b = (2, 8) -> x = (1, 2).
        let mat = |v: &[f32], out: &mut [f32]| {
            out[0] = 2.0 * v[0];
            out[1] = 4.0 * v[1];
        };
        let diag = [2.0f32, 4.0];
        let pre = diagonal_preconditioner(&diag);
        let mut cg = ConstrainedConjugateGradient::new(&mat, &identity, &pre);
        cg.compute(2);
        cg.set_tolerance(1e-6);
        let x = cg.solve_with_guess(&[2.0, 8.0], &[0.0, 0.0]);
        assert_eq!(cg.info(), ComputationInfo::Success);
        assert!((x[0] - 1.0).abs() < 1e-5 && (x[1] - 2.0).abs() < 1e-5);
    }

    #[test]
    fn filter_freezes_constrained_dof() {
        // A = I, filter kills component 0: it must stay at the guess.
        let filter = |v: &[f32], out: &mut [f32]| {
            out[0] = 0.0;
            out[1] = v[1];
        };
        let mut cg =
            ConstrainedConjugateGradient::new(&identity, &filter, &identity_preconditioner);
        cg.compute(2);
        cg.set_tolerance(1e-6);
        let x = cg.solve_with_guess(&[5.0, 3.0], &[7.0, 0.0]);
        assert!((x[0] - 7.0).abs() < 1e-6);
        assert!((x[1] - 3.0).abs() < 1e-5);
    }

    #[test]
    fn zero_rhs_zeroes_solution() {
        let mut iters = 10usize;
        let mut tol = 1e-4f32;
        let mut x = [3.0f32, -1.0];
        constrained_conjugate_gradient(
            &identity,
            &[0.0, 0.0],
            &mut x,
            &identity,
            &identity_preconditioner,
            &mut iters,
            &mut tol,
        );
        assert_eq!(x, [0.0, 0.0]);
        assert_eq!(iters, 0);
        assert_eq!(tol, 0.0);
    }
}

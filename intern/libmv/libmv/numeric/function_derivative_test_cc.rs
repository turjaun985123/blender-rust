//! Rust port of upstream Blender file `intern/libmv/libmv/numeric/function_derivative_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/numeric/function_derivative_test.cc";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";
// Port of the upstream numeric Jacobian tests.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NumericJacobianMode { Central, Forward }
/// Numeric Jacobian by finite differences. Step rule matches upstream:
/// eps = |x| * 1e-5, with mean-eps fallback 1e-8 (~sqrt(machine eps))
/// for zero components.
pub struct NumericJacobian<F> {
    pub function: F,
    pub mode: NumericJacobianMode,
}
impl<F: Fn(&[f64]) -> Vec<f64>> NumericJacobian<F> {
    pub fn new(function: F) -> Self {
        Self { function, mode: NumericJacobianMode::Central }
    }
    pub fn with_mode(function: F, mode: NumericJacobianMode) -> Self {
        Self { function, mode }
    }
    fn steps(x: &[f64]) -> Vec<f64> {
        let mut eps: Vec<f64> = x.iter().map(|v| v.abs() * 1e-5).collect();
        let nonzero: Vec<f64> = eps.iter().copied().filter(|e| *e > 0.0).collect();
        let mean_eps = if nonzero.is_empty() { 1e-8 }
            else { nonzero.iter().sum::<f64>() / nonzero.len() as f64 };
        for e in eps.iter_mut() { if *e == 0.0 { *e = mean_eps.max(1e-8); } }
        eps
    }
    /// Jacobian as rows = residuals, columns = parameters.
    pub fn jacobian(&self, x: &[f64]) -> Vec<Vec<f64>> {
        let f0 = (self.function)(x);
        let m = f0.len();
        let n = x.len();
        let eps = Self::steps(x);
        let mut j = vec![vec![0.0; n]; m];
        let mut xp = x.to_vec();
        for c in 0..n {
            let h = eps[c];
            xp[c] = x[c] + h;
            let fp = (self.function)(&xp);
            match self.mode {
                NumericJacobianMode::Central => {
                    xp[c] = x[c] - h;
                    let fm = (self.function)(&xp);
                    for r in 0..m { j[r][c] = (fp[r] - fm[r]) / (2.0*h); }
                }
                NumericJacobianMode::Forward => {
                    for r in 0..m { j[r][c] = (fp[r] - f0[r]) / h; }
                }
            }
            xp[c] = x[c];
        }
        j
    }
}
/// Check an analytic Jacobian against the numeric one; true if every entry
/// agrees to relative tolerance 1e-4 (upstream CheckJacobian spirit).
pub fn check_jacobian<F, J>(function: F, analytic: J, x: &[f64]) -> bool
where F: Fn(&[f64]) -> Vec<f64>, J: Fn(&[f64]) -> Vec<Vec<f64>> {
    let numeric = NumericJacobian::new(function).jacobian(x);
    let exact = analytic(x);
    if numeric.len() != exact.len() { return false; }
    for r in 0..numeric.len() {
        if numeric[r].len() != exact[r].len() { return false; }
        for c in 0..numeric[r].len() {
            let scale = exact[r][c].abs().max(1.0);
            if (numeric[r][c] - exact[r][c]).abs() / scale > 1e-4 {
                return false;
            }
        }
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn quadratic_jacobian() {
        // f = [x^2 + y, x*y]; J = [[2x, 1], [y, x]]
        let nj = NumericJacobian::new(|x: &[f64]| vec![x[0]*x[0]+x[1], x[0]*x[1]]);
        let j = nj.jacobian(&[3.0, 4.0]);
        assert!((j[0][0]-6.0).abs() < 1e-6);
        assert!((j[0][1]-1.0).abs() < 1e-6);
        assert!((j[1][0]-4.0).abs() < 1e-6);
        assert!((j[1][1]-3.0).abs() < 1e-6);
    }
    #[test] fn forward_mode_and_zero_x() {
        let nj = NumericJacobian::with_mode(
            |x: &[f64]| vec![x[0]*x[0]], NumericJacobianMode::Forward);
        let j = nj.jacobian(&[0.0]);
        assert!(j[0][0].abs() < 1e-6);
    }
    #[test] fn check_jacobian_true_and_false() {
        let f = |x: &[f64]| vec![x[0]*x[0]];
        assert!(check_jacobian(f, |x: &[f64]| vec![vec![2.0*x[0]]], &[2.0]));
        assert!(!check_jacobian(f, |_x: &[f64]| vec![vec![0.0]], &[2.0]));
    }
}

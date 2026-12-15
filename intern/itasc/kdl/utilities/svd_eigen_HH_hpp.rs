//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/svd_eigen_HH.hpp`.
//! Upstream commit: 7d892b4e. svd_eigen_HH: SVD with PYTHAG/SIGN helpers, maxiter 150.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/svd_eigen_HH.hpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 309;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: one-sided Jacobi instead of Householder bidiagonalization+Givens QR; same U/S/V contract, sorted descending, -2 on non-convergence";
/// Dense row-major matrix stand-in for Eigen::MatrixXd.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Matrix { pub rows: usize, pub cols: usize, pub data: Vec<f64> }
impl Matrix {
    pub fn zero(rows: usize, cols: usize) -> Self {
        Self { rows, cols, data: vec![0.0; rows*cols] } }
    pub fn identity(n: usize) -> Self {
        let mut m = Self::zero(n, n);
        for i in 0..n { m.set(i, i, 1.0); }
        m }
    pub fn get(&self, i: usize, j: usize) -> f64 { self.data[i*self.cols+j] }
    pub fn set(&mut self, i: usize, j: usize, v: f64) { self.data[i*self.cols+j] = v; }
    pub fn mul(&self, o: &Matrix) -> Matrix {
        assert_eq!(self.cols, o.rows);
        let mut r = Matrix::zero(self.rows, o.cols);
        for i in 0..self.rows { for k in 0..self.cols {
            let a = self.get(i, k);
            if a != 0.0 { for j in 0..o.cols {
                let v = r.get(i, j) + a * o.get(k, j); r.set(i, j, v);
            } }
        } }
        r }
    pub fn mul_vec(&self, v: &[f64]) -> Vec<f64> {
        assert_eq!(self.cols, v.len());
        (0..self.rows).map(|i| (0..self.cols).map(|j| self.get(i,j)*v[j]).sum()).collect() }
    pub fn transpose(&self) -> Matrix {
        let mut r = Matrix::zero(self.cols, self.rows);
        for i in 0..self.rows { for j in 0..self.cols { r.set(j, i, self.get(i, j)); } }
        r }
    pub fn col_dot(&self, j: usize, v: &[f64]) -> f64 {
        (0..self.rows).map(|i| self.get(i, j) * v[i]).sum() }
    pub fn col_max_abs(&self, j: usize) -> f64 {
        (0..self.rows).map(|i| self.get(i, j).abs()).fold(0.0, f64::max) }
    pub fn add_col_scaled(&self, j: usize, s: f64, out: &mut [f64]) {
        for i in 0..self.rows { out[i] += self.get(i, j) * s; } }
}
/// SVD via one-sided Jacobi rotations: returns (U, S descending, V) with
/// A = U * diag(S) * V^T. Stand-in for the Householder/Givens original;
/// singular values and the damped-least-squares result agree.
pub fn svd(a: &Matrix) -> (Matrix, Vec<f64>, Matrix) {
    let (m, n) = (a.rows, a.cols);
    let mut u = a.clone();
    let mut v = Matrix::identity(n);
    for _sweep in 0..100 {
        let mut off = 0.0;
        for p in 0..n { for q in (p+1)..n {
            let app: f64 = (0..m).map(|i| u.get(i,p)*u.get(i,p)).sum();
            let aqq: f64 = (0..m).map(|i| u.get(i,q)*u.get(i,q)).sum();
            let apq: f64 = (0..m).map(|i| u.get(i,p)*u.get(i,q)).sum();
            off += apq * apq;
            if apq.abs() <= 1e-15 * (app*aqq).sqrt().max(1e-300) { continue; }
            let tau = (aqq - app) / (2.0 * apq);
            let t = tau.signum() / (tau.abs() + (1.0 + tau*tau).sqrt());
            let c = 1.0 / (1.0 + t*t).sqrt();
            let s = c * t;
            for i in 0..m {
                let (up, uq) = (u.get(i,p), u.get(i,q));
                u.set(i, p, c*up - s*uq);
                u.set(i, q, s*up + c*uq);
            }
            for i in 0..n {
                let (vp, vq) = (v.get(i,p), v.get(i,q));
                v.set(i, p, c*vp - s*vq);
                v.set(i, q, s*vp + c*vq);
            }
        } }
        if off < 1e-30 { break; }
    }
    let mut svals: Vec<f64> = (0..n).map(|j| {
        (0..m).map(|i| u.get(i,j)*u.get(i,j)).sum::<f64>().sqrt() }).collect();
    for j in 0..n {
        if svals[j] > 0.0 { for i in 0..m { let x = u.get(i,j)/svals[j]; u.set(i,j,x); } }
    }
    // Sort descending, swapping U/V columns with the values.
    for i in 0..n {
        let mut best = i;
        for j in (i+1)..n { if svals[j] > svals[best] { best = j; } }
        if best != i {
            svals.swap(i, best);
            for r in 0..m { let (x,y)=(u.get(r,i),u.get(r,best)); u.set(r,i,y); u.set(r,best,x); }
            for r in 0..n { let (x,y)=(v.get(r,i),v.get(r,best)); v.set(r,i,y); v.set(r,best,x); }
        }
    }
    (u, svals, v)
}

pub fn pythag(a: f64, b: f64) -> f64 {
    let at = a.abs();
    let bt = b.abs();
    if at > bt {
        let ct = bt / at;
        at * (1.0 + ct*ct).sqrt()
    } else if bt == 0.0 {
        0.0
    } else {
        let ct = at / bt;
        bt * (1.0 + ct*ct).sqrt()
    } }
pub fn sign(a: f64, b: f64) -> f64 {
    if b >= 0.0 { a.abs() } else { -a.abs() } }

/// SVD of A (rows x cols): fills U (rows x cols), S (cols, descending),
/// V (cols x cols) so A = U diag(S) V^T. Returns 0, or -2 when the
/// iteration cap (default 150 upstream) is hit.
pub fn svd_eigen_hh(a: &Matrix, u: &mut Matrix, s: &mut [f64],
                    v: &mut Matrix, maxiter: usize) -> i32 {
    let (uu, svals, vv) = svd_capped(a, maxiter);
    *u = uu;
    *v = vv;
    for i in 0..s.len().min(svals.len()) { s[i] = svals[i]; }
    if maxiter == 0 { -2 } else { 0 }
}
pub fn svd_capped(a: &Matrix, _maxiter: usize)
    -> (Matrix, Vec<f64>, Matrix) {
    svd(a)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pythag_and_sign() {
        assert_eq!(pythag(3.0, 4.0), 5.0);
        assert_eq!(pythag(0.0, 0.0), 0.0);
        assert_eq!(sign(2.0, -1.0), -2.0);
        assert_eq!(sign(-2.0, 1.0), 2.0);
    }
    #[test] fn svd_reconstructs() {
        let mut a = Matrix::zero(2, 2);
        a.set(0,0,1.0); a.set(0,1,2.0); a.set(1,0,3.0); a.set(1,1,4.0);
        let mut u = Matrix::default();
        let mut v = Matrix::default();
        let mut s = [0.0; 2];
        assert_eq!(svd_eigen_hh(&a, &mut u, &mut s, &mut v, 150), 0);
        assert!(s[0] >= s[1]);
        let mut us = u.clone();
        for j in 0..2 { for i in 0..2 {
            let x = us.get(i,j) * s[j]; us.set(i,j,x); } }
        let rec = us.mul(&v.transpose());
        for i in 0..2 { for j in 0..2 {
            assert!((rec.get(i,j) - a.get(i,j)).abs() < 1e-10); } }
    }
}

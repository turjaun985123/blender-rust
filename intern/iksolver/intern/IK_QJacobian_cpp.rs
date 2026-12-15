//! Jacobian inversion (mirror of `intern/IK_QJacobian.cpp`).
//!
//! The task Jacobian J (task rows x DoF columns) is pseudo-inverted via
//! SVD. Default is selectively damped least squares (SDLS): each
//! singular direction is damped so no DoF moves more than pi/4, which
//! keeps behaviour sane near singularities. A plain damped-least-squares
//! path is retained. Secondary tasks are projected into the primary
//! task's null space. Eigen is replaced by dense `Vec` matrices and a
//! one-sided Jacobi SVD. Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_QJacobian.cpp";
pub const ORIGINAL_LINES: u32 = 424;
pub const STATUS: &str = "written";

use std::f64::consts::FRAC_PI_4;

pub type Vec3 = [f64; 3];
pub type MatrixXd = Vec<Vec<f64>>;
pub type VectorXd = Vec<f64>;

fn zeros(rows: usize, cols: usize) -> MatrixXd { vec![vec![0.0; cols]; rows] }
fn transpose(a: &MatrixXd) -> MatrixXd {
    if a.is_empty() { return Vec::new(); }
    (0..a[0].len()).map(|j| a.iter().map(|r| r[j]).collect()).collect()
}
fn mat_mul(a: &MatrixXd, b: &MatrixXd) -> MatrixXd {
    if a.is_empty() || b.is_empty() { return zeros(a.len(), 0); }
    let (n, k, m) = (a.len(), b.len(), b[0].len());
    let mut r = zeros(n, m);
    for i in 0..n { for p in 0..k { let aip = a[i][p]; if aip != 0.0 {
        for j in 0..m { r[i][j] += aip * b[p][j]; }
    } } }
    r
}
fn mat_vec(a: &MatrixXd, v: &[f64]) -> VectorXd {
    a.iter().map(|row| row.iter().zip(v).map(|(x, y)| x * y).sum()).collect()
}

/// Thin SVD `a = U * diag(w) * V^T`, singular values descending.
/// One-sided Jacobi: column rotations orthogonalize the tall factor.
pub fn svd(a: &MatrixXd) -> (MatrixXd, VectorXd, MatrixXd) {
    if a.is_empty() || a[0].is_empty() { return (Vec::new(), Vec::new(), Vec::new()); }
    let (rows, cols) = (a.len(), a[0].len());
    if rows < cols {
        // SVD of the transpose, then swap U/V roles.
        let (u_t, w, v_t) = svd_tall(&transpose(a));
        return (v_t, w, u_t);
    }
    svd_tall(a)
}

fn svd_tall(a: &MatrixXd) -> (MatrixXd, VectorXd, MatrixXd) {
    let (rows, cols) = (a.len(), a[0].len());
    let mut b = a.to_vec(); // becomes A*V with orthogonal columns
    let mut v: MatrixXd = (0..cols)
        .map(|i| (0..cols).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    for _sweep in 0..100 {
        let mut off = 0.0f64;
        for p in 0..cols {
            for q in (p + 1)..cols {
                let (mut alpha, mut beta, mut gamma) = (0.0, 0.0, 0.0);
                for i in 0..rows {
                    alpha += b[i][p] * b[i][p];
                    beta += b[i][q] * b[i][q];
                    gamma += b[i][p] * b[i][q];
                }
                off = off.max(gamma.abs());
                if gamma.abs() <= 1e-15 * (alpha * beta).sqrt() || alpha == 0.0 || beta == 0.0 {
                    continue;
                }
                let zeta = (beta - alpha) / (2.0 * gamma);
                let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = c * t;
                for i in 0..rows {
                    let (bp, bq) = (b[i][p], b[i][q]);
                    b[i][p] = c * bp - s * bq;
                    b[i][q] = s * bp + c * bq;
                }
                for i in 0..cols {
                    let (vp, vq) = (v[i][p], v[i][q]);
                    v[i][p] = c * vp - s * vq;
                    v[i][q] = s * vp + c * vq;
                }
            }
        }
        if off < 1e-15 { break; }
    }
    let mut w: VectorXd = (0..cols)
        .map(|j| b.iter().map(|r| r[j] * r[j]).sum::<f64>().sqrt())
        .collect();
    let mut u = zeros(rows, cols);
    for j in 0..cols {
        if w[j] > 0.0 {
            for i in 0..rows { u[i][j] = b[i][j] / w[j]; }
        }
    }
    // Sort descending by singular value, permuting U/V columns.
    let mut order: Vec<usize> = (0..cols).collect();
    order.sort_by(|&x, &y| w[y].partial_cmp(&w[x]).unwrap_or(std::cmp::Ordering::Equal));
    let permute = |m: &MatrixXd| -> MatrixXd {
        m.iter().map(|row| order.iter().map(|&j| row[j]).collect()).collect()
    };
    u = permute(&u);
    v = permute(&v);
    w = order.iter().map(|&j| w[j]).collect();
    (u, w, v)
}

#[derive(Clone, Debug, Default)]
pub struct IkQJacobian {
    pub dof: usize,
    pub task_size: usize,
    pub transpose: bool,
    pub jacobian: MatrixXd,
    pub jacobian_tmp: MatrixXd,
    pub nullspace: MatrixXd,
    pub beta: VectorXd,
    pub d_theta: VectorXd,
    pub d_norm_weight: VectorXd,
    pub svd_w: VectorXd,
    pub svd_v: MatrixXd,
    pub svd_u: MatrixXd,
    pub svd_u_beta: VectorXd,
    pub sdls: bool,
    pub norm: VectorXd,
    pub d_theta_tmp: VectorXd,
    pub min_damp: f64,
    pub alpha: VectorXd,
    pub weight: VectorXd,
    pub weight_sqrt: VectorXd,
}

impl IkQJacobian {
    pub fn new() -> Self { Self { sdls: true, min_damp: 1.0, ..Default::default() } }

    /// Size all matrices for `dof` columns and `task_size` rows.
    pub fn arm_matrices(&mut self, dof: usize, task_size: usize) {
        self.dof = dof;
        self.task_size = task_size;
        self.jacobian = zeros(task_size, dof);
        self.alpha = vec![0.0; dof];
        self.nullspace = zeros(dof, dof);
        self.d_theta = vec![0.0; dof];
        self.d_theta_tmp = vec![0.0; dof];
        self.d_norm_weight = vec![0.0; dof];
        self.norm = vec![0.0; dof];
        self.beta = vec![0.0; task_size];
        self.weight = vec![1.0; dof];
        self.weight_sqrt = vec![1.0; dof];
        // SVD of the transpose when wider than tall: smaller matrices.
        self.transpose = task_size < dof;
        let k = dof.min(task_size);
        self.jacobian_tmp = if self.transpose { zeros(dof, task_size) } else { zeros(task_size, dof) };
        self.svd_u = zeros(task_size, k);
        self.svd_v = zeros(dof, k);
        self.svd_w = vec![0.0; k];
        self.svd_u_beta = vec![0.0; k];
    }

    pub fn set_betas(&mut self, id: usize, v: Vec3) {
        for k in 0..3 {
            if id + k < self.beta.len() { self.beta[id + k] = v[k]; }
        }
    }
    pub fn set_derivatives(&mut self, id: usize, dof_id: usize, v: Vec3, norm_weight: f64) {
        let ws = self.weight_sqrt.get(dof_id).copied().unwrap_or(1.0);
        for k in 0..3 {
            if id + k < self.jacobian.len() && dof_id < self.jacobian[id + k].len() {
                self.jacobian[id + k][dof_id] = v[k] * ws;
            }
        }
        if dof_id < self.d_norm_weight.len() { self.d_norm_weight[dof_id] = norm_weight; }
    }
    pub fn set_dof_weight(&mut self, dof: usize, weight: f64) {
        if dof < self.weight.len() {
            self.weight[dof] = weight;
            self.weight_sqrt[dof] = weight.sqrt();
        }
    }
    pub fn angle_update(&self, dof_id: usize) -> f64 {
        self.d_theta.get(dof_id).copied().unwrap_or(0.0)
    }
    pub fn angle_update_norm(&self) -> f64 {
        self.d_theta.iter().zip(&self.d_norm_weight)
            .map(|(d, w)| (d * w).abs()).fold(0.0, f64::max)
    }

    /// SVD the Jacobian and compute `d_theta` (SDLS or DLS).
    pub fn invert(&mut self) {
        let (u, w, v) = svd(&self.jacobian);
        self.svd_u = u;
        self.svd_w = w;
        self.svd_v = v;
        if self.sdls { self.invert_sdls(); } else { self.invert_dls(); }
    }

    /// Null-space projector `I - B B^T` from significant right singular
    /// vectors. False if rank < task size (no usable null space).
    pub fn compute_null_projection(&mut self) -> bool {
        let eps = 1e-10;
        let cols: Vec<usize> = (0..self.svd_w.len())
            .filter(|&i| self.svd_w[i] > eps).collect();
        if cols.len() < self.task_size { return false; }
        let basis: MatrixXd = self.svd_v.iter()
            .map(|row| cols.iter().map(|&i| row[i]).collect()).collect();
        let proj = mat_mul(&basis, &transpose(&basis));
        self.nullspace = proj.iter().enumerate().map(|(i, row)| {
            row.iter().enumerate()
                .map(|(j, x)| if i == j { 1.0 - x } else { -x }).collect()
        }).collect();
        true
    }

    /// Add a secondary task's update, restricted to this null space.
    pub fn sub_task(&mut self, jacobian: &mut IkQJacobian) {
        if !self.compute_null_projection() { return; }
        let nullspace = self.nullspace.clone();
        let d_theta = self.d_theta.clone();
        jacobian.restrict(&d_theta, &nullspace);
        jacobian.invert();
        for i in 0..self.d_theta.len() {
            self.d_theta[i] += jacobian.angle_update(i);
        }
    }

    /// Subtract motion already made by a higher task; project J.
    pub fn restrict(&mut self, d_theta: &[f64], nullspace: &MatrixXd) {
        let moved = mat_vec(&self.jacobian, d_theta);
        for i in 0..self.beta.len() { self.beta[i] -= moved.get(i).copied().unwrap_or(0.0); }
        self.jacobian = mat_mul(&self.jacobian, nullspace);
    }

    fn invert_sdls(&mut self) {
        let max_angle_change = FRAC_PI_4;
        let eps = 1e-10;
        self.d_theta = vec![0.0; self.dof];
        self.min_damp = 1.0;
        // Per-DoF column norm, summed over 3-row task blocks.
        for i in 0..self.dof {
            let mut total = 0.0;
            let mut j = 0;
            while j + 2 < self.task_size {
                let n = self.jacobian[j][i].powi(2)
                    + self.jacobian[j + 1][i].powi(2)
                    + self.jacobian[j + 2][i].powi(2);
                total += n.sqrt();
                j += 3;
            }
            if i < self.norm.len() { self.norm[i] = total; }
        }
        for i in 0..self.svd_w.len() {
            if self.svd_w[i] <= eps { continue; }
            let w_inv = 1.0 / self.svd_w[i];
            // alpha = (U_i . beta) / w_i ; N = sum of block norms of U_i.
            let (mut alpha, mut n_sum) = (0.0, 0.0);
            let mut j = 0;
            while j + 2 < self.svd_u.len() && j + 2 < self.beta.len() {
                alpha += self.svd_u[j][i] * self.beta[j]
                    + self.svd_u[j + 1][i] * self.beta[j + 1]
                    + self.svd_u[j + 2][i] * self.beta[j + 2];
                let tmp = self.svd_u[j][i].powi(2)
                    + self.svd_u[j + 1][i].powi(2)
                    + self.svd_u[j + 2][i].powi(2);
                n_sum += tmp.sqrt();
                j += 3;
            }
            alpha *= w_inv;
            let (mut m_sum, mut max_dtheta) = (0.0, 0.0f64);
            for jj in 0..self.dof {
                let v = self.svd_v[jj][i];
                m_sum += v.abs() * self.norm[jj];
                self.d_theta_tmp[jj] = v * alpha;
                max_dtheta = max_dtheta.max(self.d_theta_tmp[jj].abs() * self.weight_sqrt[jj]);
            }
            m_sum *= w_inv;
            let mut gamma = max_angle_change;
            if n_sum < m_sum { gamma *= n_sum / m_sum; }
            let damp = if gamma < max_dtheta { gamma / max_dtheta } else { 1.0 };
            for jj in 0..self.dof {
                // 0.80 under-relaxation helps convergence under limits.
                let dof_damp = (damp / self.weight[jj]).min(1.0);
                self.d_theta[jj] += 0.80 * dof_damp * self.d_theta_tmp[jj];
            }
            self.min_damp = self.min_damp.min(damp);
        }
        let mut max_angle = 0.0f64;
        for j in 0..self.dof {
            self.d_theta[j] *= self.weight[j];
            max_angle = max_angle.max(self.d_theta[j].abs());
        }
        if max_angle > max_angle_change {
            let damp = max_angle_change / (max_angle_change + max_angle);
            for d in &mut self.d_theta { *d *= damp; }
        }
    }

    fn invert_dls(&mut self) {
        let eps = 1e-10;
        let max_angle_change = 0.1;
        let x_length = self.beta.iter().map(|x| x * x).sum::<f64>().sqrt();
        let w_min = self.svd_w.iter().copied()
            .filter(|w| *w > eps).fold(f64::MAX, f64::min);
        let d = x_length / max_angle_change;
        let mut lambda = if w_min <= d / 2.0 {
            d / 2.0
        } else if w_min < d {
            (w_min * (d - w_min)).sqrt()
        } else {
            0.0
        };
        lambda = (lambda * lambda).min(10.0);
        self.svd_u_beta = mat_vec(&transpose(&self.svd_u), &self.beta);
        self.d_theta = vec![0.0; self.dof];
        for i in 0..self.svd_w.len() {
            if self.svd_w[i] > eps {
                let w = self.svd_w[i];
                self.svd_u_beta[i] *= w / (w * w + lambda);
                for j in 0..self.dof {
                    self.d_theta[j] += self.svd_v[j][i] * self.svd_u_beta[i];
                }
            }
        }
        for j in 0..self.dof { self.d_theta[j] *= self.weight[j]; }
    }

    /// Lock a DoF at clamped delta: remove its column, adjust beta.
    pub fn lock(&mut self, dof_id: usize, delta: f64) {
        for i in 0..self.task_size {
            if i < self.jacobian.len() && dof_id < self.jacobian[i].len() {
                self.beta[i] -= self.jacobian[i][dof_id] * delta;
                self.jacobian[i][dof_id] = 0.0;
            }
        }
        if dof_id < self.norm.len() { self.norm[dof_id] = 0.0; }
        if dof_id < self.d_theta.len() { self.d_theta[dof_id] = 0.0; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn svd_reconstructs() {
        let a = vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]];
        let (u, w, v) = svd(&a);
        let mut uw = u.clone();
        for row in &mut uw { for j in 0..w.len() { row[j] *= w[j]; } }
        let rec = mat_mul(&uw, &transpose(&v));
        for i in 0..3 { for j in 0..2 {
            assert!((rec[i][j] - a[i][j]).abs() < 1e-9, "{rec:?}");
        } }
        assert!(w[0] >= w[1]);
    }
    #[test]
    fn sdls_solves_simple_system() {
        // J = I (one 3-row task, 3 DoF), beta = small displacement:
        // update should move most of the way (0.8 relaxation).
        let mut j = IkQJacobian::new();
        j.arm_matrices(3, 3);
        j.set_derivatives(0, 0, [1.0, 0.0, 0.0], 1.0);
        j.set_derivatives(0, 1, [0.0, 1.0, 0.0], 1.0);
        j.set_derivatives(0, 2, [0.0, 0.0, 1.0], 1.0);
        j.set_betas(0, [0.1, 0.0, 0.0]);
        j.invert();
        assert!(j.angle_update(0) > 0.05 && j.angle_update(0) <= 0.1);
        assert!(j.angle_update(1).abs() < 1e-9);
    }
    #[test]
    fn lock_zeroes_column() {
        let mut j = IkQJacobian::new();
        j.arm_matrices(1, 3);
        j.set_derivatives(0, 0, [1.0, 0.0, 0.0], 1.0);
        j.set_betas(0, [1.0, 0.0, 0.0]);
        j.lock(0, 0.25);
        assert_eq!(j.beta[0], 0.75);
        assert_eq!(j.jacobian[0][0], 0.0);
    }
}

//! Jacobian type declaration (mirror of `intern/IK_QJacobian.h`).
//! Dense row-major matrices stand in for Eigen `MatrixXd`/`VectorXd`.
//! Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_QJacobian.h";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

pub type Vec3 = [f64; 3];
/// Dense matrix, `m[row][col]`.
pub type MatrixXd = Vec<Vec<f64>>;
pub type VectorXd = Vec<f64>;

pub fn zeros(rows: usize, cols: usize) -> MatrixXd { vec![vec![0.0; cols]; rows] }

/// Jacobian of all tasks w.r.t. all DoF, plus SVD workspace and the
/// computed angle update. Method bodies live in the IK_QJacobian.cpp
/// mirror; this file fixes the storage layout and simple accessors.
#[derive(Clone, Debug, Default)]
pub struct IkQJacobian {
    pub dof: usize,
    pub task_size: usize,
    /// True when SVD is taken of the transpose (task_size < dof).
    pub transpose: bool,
    pub jacobian: MatrixXd,
    pub jacobian_tmp: MatrixXd,
    pub nullspace: MatrixXd,
    /// Task-space desired displacement, per task row.
    pub beta: VectorXd,
    /// Computed per-DoF angle/translation update.
    pub d_theta: VectorXd,
    pub d_norm_weight: VectorXd,
    pub svd_w: VectorXd,
    pub svd_v: MatrixXd,
    pub svd_u: MatrixXd,
    pub svd_u_beta: VectorXd,
    /// Selectively-damped least squares (default) vs plain DLS.
    pub sdls: bool,
    pub norm: VectorXd,
    pub d_theta_tmp: VectorXd,
    pub min_damp: f64,
    pub alpha: VectorXd,
    pub weight: VectorXd,
    pub weight_sqrt: VectorXd,
}

impl IkQJacobian {
    pub fn new() -> Self {
        Self { sdls: true, min_damp: 1.0, ..Default::default() }
    }
    pub fn angle_update(&self, dof_id: usize) -> f64 {
        self.d_theta.get(dof_id).copied().unwrap_or(0.0)
    }
    /// Max |update * norm weight| over DoF (convergence measure).
    pub fn angle_update_norm(&self) -> f64 {
        self.d_theta.iter().zip(&self.d_norm_weight)
            .map(|(d, w)| (d * w).abs())
            .fold(0.0, f64::max)
    }
    pub fn set_dof_weight(&mut self, dof: usize, weight: f64) {
        if dof < self.weight.len() {
            self.weight[dof] = weight;
            self.weight_sqrt[dof] = weight.sqrt();
        }
    }
    /// Write one task's 3-vector beta at row offset `id`.
    pub fn set_betas(&mut self, id: usize, v: Vec3) {
        for k in 0..3 {
            if id + k < self.beta.len() { self.beta[id + k] = v[k]; }
        }
    }
    /// Write one DoF column block (3 rows at `id`), scaled by sqrt weight.
    pub fn set_derivatives(&mut self, id: usize, dof_id: usize, v: Vec3, norm_weight: f64) {
        let ws = self.weight_sqrt.get(dof_id).copied().unwrap_or(1.0);
        for k in 0..3 {
            if id + k < self.jacobian.len() && dof_id < self.jacobian[id + k].len() {
                self.jacobian[id + k][dof_id] = v[k] * ws;
            }
        }
        if dof_id < self.d_norm_weight.len() {
            self.d_norm_weight[dof_id] = norm_weight;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accessors() {
        let mut j = IkQJacobian::new();
        assert!(j.sdls);
        j.beta = vec![0.0; 3];
        j.set_betas(0, [1.0, 2.0, 3.0]);
        assert_eq!(j.beta, vec![1.0, 2.0, 3.0]);
        j.d_theta = vec![0.5, -2.0];
        j.d_norm_weight = vec![1.0, 0.25];
        assert_eq!(j.angle_update(1), -2.0);
        assert_eq!(j.angle_update(9), 0.0);
        assert_eq!(j.angle_update_norm(), 0.5);
    }
}

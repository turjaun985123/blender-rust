//! Jacobian solver declaration (mirror of `intern/IK_QJacobianSolver.h`).
//! Owns primary + secondary (null-space) Jacobians, the flattened
//! segment list, root matrix, and pole-vector constraint state.
//! Method bodies live in the IK_QJacobianSolver.cpp mirror.
//! Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_QJacobianSolver.h";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";

pub type Vec3 = [f64; 3];
pub type Mat3 = [[f64; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine3 {
    pub linear: Mat3,
    pub translation: Vec3,
}
impl Affine3 {
    pub const IDENTITY: Self = Self { linear: IDENTITY, translation: [0.0; 3] };
}

/// Jacobian storage summary (full type in IK_QJacobian.h mirror).
#[derive(Clone, Debug, Default)]
pub struct JacobianState {
    pub dof: usize,
    pub task_size: usize,
    pub beta: Vec<f64>,
    pub d_theta: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct IkQJacobianSolver {
    pub jacobian: JacobianState,
    pub jacobian_sub: JacobianState,
    pub secondary_enabled: bool,
    /// Flattened segment arena indices, root first (pre-order).
    pub segments: Vec<usize>,
    pub root_matrix: Affine3,
    pub pole_constraint: bool,
    pub get_pole_angle: bool,
    pub goal: Vec3,
    pub pole_goal: Vec3,
    pub pole_angle: f32,
    pub pole_tip: Option<usize>,
}

impl Default for IkQJacobianSolver {
    fn default() -> Self { Self::new() }
}

impl IkQJacobianSolver {
    pub fn new() -> Self {
        Self {
            jacobian: JacobianState::default(),
            jacobian_sub: JacobianState::default(),
            secondary_enabled: false,
            segments: Vec::new(),
            root_matrix: Affine3::IDENTITY,
            pole_constraint: false,
            get_pole_angle: false,
            goal: [0.0; 3],
            pole_goal: [0.0; 3],
            pole_angle: 0.0,
            pole_tip: None,
        }
    }
    pub fn set_pole_vector_constraint(&mut self, tip: usize, goal: Vec3,
                                      pole_goal: Vec3, pole_angle: f32,
                                      get_angle: bool) {
        self.pole_constraint = true;
        self.pole_tip = Some(tip);
        self.goal = goal;
        self.pole_goal = pole_goal;
        self.pole_angle = if get_angle { 0.0 } else { pole_angle };
        self.get_pole_angle = get_angle;
    }
    pub fn pole_angle(&self) -> f32 { self.pole_angle }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pole_setup() {
        let mut s = IkQJacobianSolver::new();
        assert!(!s.pole_constraint);
        s.set_pole_vector_constraint(3, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.5, true);
        assert!(s.pole_constraint && s.get_pole_angle);
        assert_eq!(s.pole_angle(), 0.0); // computed during solve
        assert_eq!(s.pole_tip, Some(3));
    }
}

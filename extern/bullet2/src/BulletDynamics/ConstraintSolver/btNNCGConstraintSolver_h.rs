//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btNNCGConstraintSolver.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btNNCGConstraintSolver.h";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

/// Solver type tags (btConstraintSolverType subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BtConstraintSolverType {
    SequentialImpulse = 1,
    Nncg = 2,
    MultiBody = 3,
}

/// btNNCGConstraintSolver: non-linear non-smooth conjugate gradient solver
/// derived from the sequential impulse solver. Iteration state kept here;
/// the CG iteration itself is in the .cpp port.
#[derive(Clone, Copy, Debug)]
pub struct BtNncgConstraintSolver {
    pub delta_f_length_sqr_prev: f32,
    /// Only apply NNCG to non-contact (joint) constraints.
    pub only_for_none_contact: bool,
    pub num_iterations: i32,
    pub solver_mode: i32,
}
impl Default for BtNncgConstraintSolver {
    fn default() -> Self {
        Self { delta_f_length_sqr_prev: 0.0, only_for_none_contact: false,
               num_iterations: 10, solver_mode: 0 } }
}
impl BtNncgConstraintSolver {
    pub fn new() -> Self { Self::default() }
    pub fn solver_type(&self) -> BtConstraintSolverType {
        BtConstraintSolverType::Nncg }
    /// reset(): clear CG history so next solve starts as plain PGS.
    pub fn reset(&mut self) { self.delta_f_length_sqr_prev = 0.0; }
    /// Polak-Ribiere beta from residual norms; first iteration beta = 0.
    pub fn conjugate_beta(&mut self, delta_f_length_sqr: f32) -> f32 {
        let beta = if self.delta_f_length_sqr_prev > 0.0 {
            (delta_f_length_sqr / self.delta_f_length_sqr_prev).max(0.0)
        } else { 0.0 };
        self.delta_f_length_sqr_prev = delta_f_length_sqr;
        beta
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beta_sequence_and_reset() {
        let mut s = BtNncgConstraintSolver::new();
        assert_eq!(s.solver_type(), BtConstraintSolverType::Nncg);
        assert_eq!(s.conjugate_beta(4.0), 0.0); // first iteration
        assert!((s.conjugate_beta(1.0) - 0.25).abs() < 1e-6);
        s.reset();
        assert_eq!(s.conjugate_beta(1.0), 0.0);
    }
}

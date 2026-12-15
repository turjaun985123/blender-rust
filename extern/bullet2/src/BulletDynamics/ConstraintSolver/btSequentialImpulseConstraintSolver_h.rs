//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.h";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: btSingleConstraintRowSolver function pointers replaced by RowSolverKind enum, SIMD row solvers scalar, manifold/dispatcher pointers replaced by ids; solver state, analytics, rand, restitution curve implemented";

/// Solver mode flags (btContactSolverInfo solverMode bits used here).
pub mod solver_mode {
    pub const SOLVER_RANDMIZE_ORDER: i32 = 1;
    pub const SOLVER_FRICTION_SEPARATE: i32 = 2;
    pub const SOLVER_USE_WARMSTARTING: i32 = 4;
    pub const SOLVER_USE_2_FRICTION_DIRECTIONS: i32 = 16;
    pub const SOLVER_ENABLE_FRICTION_DIRECTION_CACHING: i32 = 32;
    pub const SOLVER_DISABLE_VELOCITY_DEPENDENT_FRICTION_DIRECTION: i32 = 64;
    pub const SOLVER_CACHE_FRIENDLY: i32 = 128;
    pub const SOLVER_SIMD: i32 = 256;
    pub const SOLVER_INTERLEAVE_CONTACT_AND_FRICTION_CONSTRAINTS: i32 = 512;
    pub const SOLVER_ALLOW_ZERO_LENGTH_FRICTION_DIRECTIONS: i32 = 1024;
    pub const SOLVER_DISABLE_IMPLICIT_CONE_FRICTION: i32 = 2048;
    pub const SOLVER_USE_ARTICULATED_WARMSTARTING: i32 = 4096;
}

/// Which row-solver function setupSolverFunctions selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowSolverKind { Generic, GenericSimd, LowerLimit, LowerLimitSimd }

/// btSolverAnalyticsData.
#[derive(Clone, Copy, Debug, Default)]
pub struct BtSolverAnalyticsData {
    pub island_id: i32,
    pub num_bodies: i32,
    pub num_contact_manifolds: i32,
    pub num_solver_calls: i32,
    pub num_iterations_used: i32,
    pub max_override_num_solver_iterations: i32,
    pub fixed_body_id: i32,
    pub cached_solver_mode: i32,
    pub least_squares_residual: f32,
}

/// btContactSolverInfo subset the solver reads.
#[derive(Clone, Copy, Debug)]
pub struct ContactSolverInfo {
    pub num_iterations: i32,
    pub erp: f32,
    pub erp2: f32,
    pub global_cfm: f32,
    pub split_impulse: bool,
    pub split_impulse_penetration_threshold: f32,
    pub split_impulse_turn_erp: f32,
    pub linear_slop: f32,
    pub warmstarting_factor: f32,
    pub solver_mode: i32,
    pub restitution: f32,
    pub max_error_reduction: f32,
    pub sor: f32,
    pub time_step: f32,
}
impl Default for ContactSolverInfo {
    fn default() -> Self {
        Self { num_iterations: 10, erp: 0.2, erp2: 0.8, global_cfm: 0.0,
            split_impulse: true, split_impulse_penetration_threshold: -0.02,
            split_impulse_turn_erp: 0.1, linear_slop: 0.0,
            warmstarting_factor: 0.85,
            solver_mode: solver_mode::SOLVER_USE_WARMSTARTING
                | solver_mode::SOLVER_SIMD,
            restitution: 0.0, max_error_reduction: 20.0, sor: 1.0,
            time_step: 1.0 / 60.0 }
    }
}

/// btSequentialImpulseConstraintSolver state (arrays live in .cpp port's
/// SolverArrays; this is the persistent solver object).
#[derive(Clone, Debug)]
pub struct BtSequentialImpulseConstraintSolver {
    pub analytics: BtSolverAnalyticsData,
    pub rand_seed: u64,
    pub least_squares_residual: f32,
    pub row_solver_generic: RowSolverKind,
    pub row_solver_lower_limit: RowSolverKind,
    pub num_tmp_solver_bodies: usize,
    pub num_contact_constraints: usize,
    pub num_friction_constraints: usize,
    pub num_joint_constraints: usize,
}
impl Default for BtSequentialImpulseConstraintSolver {
    fn default() -> Self { Self::new() } }
impl BtSequentialImpulseConstraintSolver {
    pub fn new() -> Self {
        let mut s = Self { analytics: BtSolverAnalyticsData::default(),
            rand_seed: 0, least_squares_residual: 0.0,
            row_solver_generic: RowSolverKind::Generic,
            row_solver_lower_limit: RowSolverKind::LowerLimit,
            num_tmp_solver_bodies: 0, num_contact_constraints: 0,
            num_friction_constraints: 0, num_joint_constraints: 0 };
        s.setup_solver_functions(true);
        s
    }
    /// setupSolverFunctions(useSimd).
    pub fn setup_solver_functions(&mut self, use_simd: bool) {
        if use_simd {
            self.row_solver_generic = RowSolverKind::GenericSimd;
            self.row_solver_lower_limit = RowSolverKind::LowerLimitSimd;
        } else {
            self.row_solver_generic = RowSolverKind::Generic;
            self.row_solver_lower_limit = RowSolverKind::LowerLimit;
        }
    }
    pub fn set_constraint_row_solver_generic(&mut self, kind: RowSolverKind) {
        self.row_solver_generic = kind; }
    pub fn set_constraint_row_solver_lower_limit(&mut self, kind: RowSolverKind) {
        self.row_solver_lower_limit = kind; }
    pub fn solver_type(&self) -> i32 { 1 } // SEQUENTIAL_IMPULSE_SOLVER
    pub fn reset(&mut self) {
        self.num_tmp_solver_bodies = 0;
        self.num_contact_constraints = 0;
        self.num_friction_constraints = 0;
        self.num_joint_constraints = 0;
        self.least_squares_residual = 0.0;
        self.analytics = BtSolverAnalyticsData::default();
    }
    pub fn set_rand_seed(&mut self, seed: u64) { self.rand_seed = seed; }
    /// btRandInt2: deterministic LCG used for constraint order shuffling.
    pub fn rand_int(&mut self, n: i32) -> i32 {
        // upstream: seed = 1664525*seed + 1013904223 (Numerical Recipes)
        self.rand_seed = self.rand_seed.wrapping_mul(1664525)
            .wrapping_add(1013904223);
        if n <= 0 { 0 } else { ((self.rand_seed >> 16) % n as u64) as i32 }
    }
    /// restitutionCurve: restitution velocity from approach velocity.
    pub fn restitution_curve(rel_vel: f32, restitution: f32,
                             velocity_threshold: f32) -> f32 {
        if rel_vel < -velocity_threshold {
            -restitution * rel_vel
        } else { 0.0 }
    }
    /// Order indices for one iteration, shuffled when SOLVER_RANDMIZE_ORDER.
    pub fn iteration_order(&mut self, count: usize, mode: i32) -> Vec<usize> {
        let mut order: Vec<usize> = (0..count).collect();
        if mode & solver_mode::SOLVER_RANDMIZE_ORDER != 0 && count > 1 {
            for i in (1..count).rev() {
                let j = self.rand_int((i + 1) as i32) as usize;
                order.swap(i, j);
            }
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restitution_threshold() {
        assert_eq!(BtSequentialImpulseConstraintSolver::restitution_curve(
            -0.5, 0.8, 1.0), 0.0);
        let v = BtSequentialImpulseConstraintSolver::restitution_curve(
            -5.0, 0.8, 1.0);
        assert!((v - 4.0).abs() < 1e-6);
    }
    #[test]
    fn rand_deterministic_and_bounded() {
        let mut a = BtSequentialImpulseConstraintSolver::new();
        let mut b = BtSequentialImpulseConstraintSolver::new();
        a.set_rand_seed(42); b.set_rand_seed(42);
        for _ in 0..20 {
            let (x, y) = (a.rand_int(10), b.rand_int(10));
            assert_eq!(x, y);
            assert!((0..10).contains(&x));
        }
    }
    #[test]
    fn shuffle_is_permutation() {
        let mut s = BtSequentialImpulseConstraintSolver::new();
        s.set_rand_seed(7);
        let mut order = s.iteration_order(16, solver_mode::SOLVER_RANDMIZE_ORDER);
        order.sort_unstable();
        assert_eq!(order, (0..16).collect::<Vec<_>>());
        let plain = s.iteration_order(4, 0);
        assert_eq!(plain, vec![0,1,2,3]);
    }
}

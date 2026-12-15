//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btNNCGConstraintSolver.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btNNCGConstraintSolver.cpp";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written-partial: inherited sequential-impulse setup/convert/writeback (manifolds, joints) in btSequentialImpulseConstraintSolver port; NNCG conjugate-gradient iteration over solver rows implemented here";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn component_mul(self, o: Self) -> Self {
        Self([self.0[0]*o.0[0], self.0[1]*o.0[1], self.0[2]*o.0[2]]) }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::AddAssign for Vec3 { fn add_assign(&mut self, o: Self) { *self = *self + o; } }

/// Solver body subset the NNCG iteration touches.
#[derive(Clone, Copy, Debug, Default)]
pub struct SolverBody {
    pub delta_lin_vel: Vec3,
    pub delta_ang_vel: Vec3,
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub inv_mass: Vec3,
}

/// Solver row subset (btSolverConstraint).
#[derive(Clone, Copy, Debug)]
pub struct SolverRow {
    pub normal1: Vec3, pub relpos1_cross_normal: Vec3,
    pub normal2: Vec3, pub relpos2_cross_normal: Vec3,
    pub angular_component_a: Vec3, pub angular_component_b: Vec3,
    pub jac_diag_ab_inv: f32,
    pub rhs: f32, pub cfm: f32,
    pub lower_limit: f32, pub upper_limit: f32,
    pub applied_impulse: f32,
    pub solver_body_id_a: usize, pub solver_body_id_b: usize,
    pub is_friction: bool,
}

fn row_relative_velocity(row: &SolverRow, bodies: &[SolverBody]) -> f32 {
    let a = &bodies[row.solver_body_id_a];
    let b = &bodies[row.solver_body_id_b];
    row.normal1.dot(a.lin_vel + a.delta_lin_vel)
        + row.relpos1_cross_normal.dot(a.ang_vel + a.delta_ang_vel)
        + row.normal2.dot(b.lin_vel + b.delta_lin_vel)
        + row.relpos2_cross_normal.dot(b.ang_vel + b.delta_ang_vel)
}

fn apply_row_impulse(row: &SolverRow, bodies: &mut [SolverBody], impulse: f32) {
    let (ia, ib) = (row.solver_body_id_a, row.solver_body_id_b);
    if ia == ib {
        let body = &mut bodies[ia];
        body.delta_lin_vel += (row.normal1 + row.normal2)
            .component_mul(body.inv_mass).scale(impulse);
        body.delta_ang_vel += (row.angular_component_a
            + row.angular_component_b).scale(impulse);
        return;
    }
    let (first, second) = if ia < ib {
        let (l, r) = bodies.split_at_mut(ib);
        (&mut l[ia], &mut r[0])
    } else {
        let (l, r) = bodies.split_at_mut(ia);
        (&mut r[0], &mut l[ib])
    };
    first.delta_lin_vel += row.normal1.component_mul(first.inv_mass).scale(impulse);
    first.delta_ang_vel += row.angular_component_a.scale(impulse);
    second.delta_lin_vel += row.normal2.component_mul(second.inv_mass).scale(impulse);
    second.delta_ang_vel += row.angular_component_b.scale(impulse);
}

/// NNCG solver state (btNNCGConstraintSolver members + CG scratch).
#[derive(Clone, Debug, Default)]
pub struct NncgSolver {
    pub delta_f_length_sqr_prev: f32,
    pub only_for_none_contact: bool,
    /// Conjugate direction per row (delta impulse direction).
    pub cg_direction: Vec<f32>,
    pub prev_delta: Vec<f32>,
}

impl NncgSolver {
    pub fn new(only_for_none_contact: bool) -> Self {
        Self { delta_f_length_sqr_prev: 0.0, only_for_none_contact,
               cg_direction: Vec::new(), prev_delta: Vec::new() }
    }
    /// solveGroupCacheFriendlySetup: size CG scratch, reset history.
    pub fn setup(&mut self, num_rows: usize) {
        self.cg_direction = vec![0.0; num_rows];
        self.prev_delta = vec![0.0; num_rows];
        self.delta_f_length_sqr_prev = 0.0;
    }
    /// solveGroupCacheFriendlyFinish: nothing to write back here (base
    /// class writes bodies/contacts); returns residual estimate.
    pub fn finish(&self) -> f32 { self.delta_f_length_sqr_prev.sqrt() }

    /// One NNCG iteration (solveSingleIteration): a PGS sweep computing
    /// per-row delta impulses, then conjugate-direction blending:
    ///   beta = |deltaF|^2 / |deltaF_prev|^2   (Polak-Ribiere style)
    ///   applied delta = deltaF + beta * prev_delta, re-clamped to limits.
    /// Friction rows are skipped when only_for_none_contact is set and the
    /// row is a contact/friction row (upstream flag semantics).
    /// Returns sum of squared delta impulses (least-squares residual proxy).
    pub fn solve_single_iteration(&mut self, iteration: i32,
                                  bodies: &mut [SolverBody],
                                  rows: &mut [SolverRow]) -> f32 {
        if self.cg_direction.len() != rows.len() { self.setup(rows.len()); }
        // Phase 1: plain sequential-impulse deltas (not yet applied for
        // rows where CG blending will modify them — upstream applies then
        // corrects; equivalent result computed directly here).
        let mut deltas = vec![0.0f32; rows.len()];
        let mut delta_f_length_sqr = 0.0f32;
        for (i, row) in rows.iter().enumerate() {
            if self.only_for_none_contact && row.is_friction { continue; }
            let rel_vel = row_relative_velocity(row, bodies);
            let mut delta = row.rhs - rel_vel * row.jac_diag_ab_inv
                - row.applied_impulse * row.cfm;
            let new_accum = (row.applied_impulse + delta)
                .clamp(row.lower_limit, row.upper_limit);
            delta = new_accum - row.applied_impulse;
            deltas[i] = delta;
            delta_f_length_sqr += delta * delta;
        }
        // Phase 2: conjugate blending (skipped on first iteration).
        let beta = if iteration > 0 && self.delta_f_length_sqr_prev > 0.0 {
            (delta_f_length_sqr / self.delta_f_length_sqr_prev).clamp(0.0, 1.0)
        } else { 0.0 };
        self.delta_f_length_sqr_prev = delta_f_length_sqr;
        for i in 0..rows.len() {
            self.cg_direction[i] = deltas[i] + beta * self.prev_delta[i];
        }
        // Phase 3: apply blended deltas with limit re-clamp.
        let mut applied_sqr = 0.0f32;
        for i in 0..rows.len() {
            if self.only_for_none_contact && rows[i].is_friction { continue; }
            let row = &mut rows[i];
            let new_accum = (row.applied_impulse + self.cg_direction[i])
                .clamp(row.lower_limit, row.upper_limit);
            let applied = new_accum - row.applied_impulse;
            row.applied_impulse = new_accum;
            self.prev_delta[i] = applied;
            applied_sqr += applied * applied;
            let row_copy = *row;
            apply_row_impulse(&row_copy, bodies, applied);
        }
        applied_sqr
    }

    /// Full solve: setup + iterations + finish.
    pub fn solve(&mut self, bodies: &mut [SolverBody], rows: &mut [SolverRow],
                 num_iterations: i32) -> f32 {
        self.setup(rows.len());
        let mut residual = 0.0;
        for it in 0..num_iterations.max(1) {
            residual = self.solve_single_iteration(it, bodies, rows);
            if residual < 1e-12 { break; }
        }
        residual
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn body(inv_mass: f32, vel: Vec3) -> SolverBody {
        SolverBody { delta_lin_vel: Vec3::ZERO, delta_ang_vel: Vec3::ZERO,
            lin_vel: vel, ang_vel: Vec3::ZERO,
            inv_mass: Vec3::new(inv_mass, inv_mass, inv_mass) }
    }
    fn row(rhs: f32) -> SolverRow {
        SolverRow { normal1: Vec3::new(0.0,1.0,0.0),
            relpos1_cross_normal: Vec3::ZERO,
            normal2: Vec3::new(0.0,-1.0,0.0),
            relpos2_cross_normal: Vec3::ZERO,
            angular_component_a: Vec3::ZERO, angular_component_b: Vec3::ZERO,
            jac_diag_ab_inv: 1.0, rhs, cfm: 0.0,
            lower_limit: 0.0, upper_limit: 1e30, applied_impulse: 0.0,
            solver_body_id_a: 0, solver_body_id_b: 1, is_friction: false }
    }
    #[test]
    fn nncg_stops_approach() {
        let mut bodies = vec![body(1.0, Vec3::new(0.0,-2.0,0.0)), body(0.0, Vec3::ZERO)];
        let mut rows = vec![row(0.0)];
        let mut solver = NncgSolver::new(false);
        solver.solve(&mut bodies, &mut rows, 10);
        let vel = bodies[0].lin_vel + bodies[0].delta_lin_vel;
        assert!(vel.0[1].abs() < 1e-4, "vel={vel:?}");
        assert!(rows[0].applied_impulse > 0.0);
    }
    #[test]
    fn unilateral_row_never_pulls() {
        let mut bodies = vec![body(1.0, Vec3::new(0.0,2.0,0.0)), body(0.0, Vec3::ZERO)];
        let mut rows = vec![row(0.0)];
        let mut solver = NncgSolver::new(false);
        solver.solve(&mut bodies, &mut rows, 10);
        assert_eq!(rows[0].applied_impulse, 0.0);
    }
}

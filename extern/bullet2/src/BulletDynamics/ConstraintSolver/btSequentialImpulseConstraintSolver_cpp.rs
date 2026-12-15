//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.cpp";
pub const ORIGINAL_LINES: u32 = 1875;
pub const STATUS: &str = "written-partial: SIMD row solvers, btPersistentManifold/btDispatcher pointer conversion and debug-draw unported; convertBodies/Joints/Contacts, setupContact/Friction/TorsionalFriction, warmstarting, PGS iterations, split impulse, writeback implemented over row/body arrays";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub const ONE: Self = Self([1.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn cross(self, o: Self) -> Self { Self::new(
        self.0[1]*o.0[2]-self.0[2]*o.0[1], self.0[2]*o.0[0]-self.0[0]*o.0[2],
        self.0[0]*o.0[1]-self.0[1]*o.0[0]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn component_mul(self, o: Self) -> Self {
        Self([self.0[0]*o.0[0], self.0[1]*o.0[1], self.0[2]*o.0[2]]) }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length(); if l > 0.0 { self.scale(1.0/l) } else { Self::ZERO } }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]]) } }
impl std::ops::AddAssign for Vec3 { fn add_assign(&mut self, o: Self) { *self = *self + o; } }

pub fn mat_vec(m: [[f32;3];3], v: Vec3) -> Vec3 {
    Vec3::new(m[0][0]*v.0[0]+m[0][1]*v.0[1]+m[0][2]*v.0[2],
              m[1][0]*v.0[0]+m[1][1]*v.0[1]+m[1][2]*v.0[2],
              m[2][0]*v.0[0]+m[2][1]*v.0[1]+m[2][2]*v.0[2])
}

/// Rigid-body input for convertBodies.
#[derive(Clone, Copy, Debug)]
pub struct RigidBodyInput {
    pub body_id: i32,
    pub inv_mass: f32,
    pub inv_inertia_world: [[f32;3];3],
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub linear_factor: Vec3,
    pub angular_factor: Vec3,
    pub external_force_impulse: Vec3,
    pub external_torque_impulse: Vec3,
    pub friction: f32,
    pub restitution: f32,
}

/// btSolverBody working copy.
#[derive(Clone, Copy, Debug)]
pub struct SolverBody {
    pub original_body_id: i32,
    pub delta_lin_vel: Vec3,
    pub delta_ang_vel: Vec3,
    pub push_vel: Vec3,
    pub turn_vel: Vec3,
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub inv_mass: Vec3,
    pub linear_factor: Vec3,
    pub angular_factor: Vec3,
    pub external_force_impulse: Vec3,
    pub external_torque_impulse: Vec3,
}

/// btSolverConstraint row.
#[derive(Clone, Copy, Debug)]
pub struct SolverRow {
    pub normal1: Vec3, pub relpos1_cross_normal: Vec3,
    pub normal2: Vec3, pub relpos2_cross_normal: Vec3,
    pub angular_component_a: Vec3, pub angular_component_b: Vec3,
    pub applied_impulse: f32, pub applied_push_impulse: f32,
    pub friction: f32, pub jac_diag_ab_inv: f32,
    pub rhs: f32, pub cfm: f32,
    pub lower_limit: f32, pub upper_limit: f32,
    pub rhs_penetration: f32,
    pub friction_index: i32,
    pub solver_body_id_a: usize, pub solver_body_id_b: usize,
    pub override_num_solver_iterations: i32,
    pub contact_point_id: i32,
    pub is_friction: bool,
}
impl Default for SolverRow {
    fn default() -> Self {
        Self { normal1: Vec3::ZERO, relpos1_cross_normal: Vec3::ZERO,
            normal2: Vec3::ZERO, relpos2_cross_normal: Vec3::ZERO,
            angular_component_a: Vec3::ZERO, angular_component_b: Vec3::ZERO,
            applied_impulse: 0.0, applied_push_impulse: 0.0, friction: 0.0,
            jac_diag_ab_inv: 0.0, rhs: 0.0, cfm: 0.0,
            lower_limit: 0.0, upper_limit: 1e30, rhs_penetration: 0.0,
            friction_index: -1, solver_body_id_a: 0, solver_body_id_b: 0,
            override_num_solver_iterations: 0, contact_point_id: -1,
            is_friction: false }
    }
}

/// Manifold point input for convertContacts.
#[derive(Clone, Copy, Debug)]
pub struct ContactPoint {
    pub point_id: i32,
    pub body_a: usize, pub body_b: usize, // indices into rigid inputs
    pub position_a: Vec3, pub position_b: Vec3, // world, on each surface
    pub normal_on_b: Vec3,
    pub distance: f32, // negative = penetrating
    pub combined_friction: f32,
    pub combined_restitution: f32,
    pub applied_impulse: f32,       // warmstarting cache
    pub applied_impulse_lateral1: f32,
    pub applied_impulse_lateral2: f32,
    pub lateral_friction_dir1: Vec3,
    pub lateral_friction_dir2: Vec3,
    pub contact_cfm: f32,
    pub contact_erp: f32,
    pub rolling_friction: f32,
    pub spinning_friction: f32,
}

/// Joint row input for convertJoints (already Info2-expanded).
#[derive(Clone, Copy, Debug)]
pub struct JointRow {
    pub body_a: usize, pub body_b: usize,
    pub j1_linear: Vec3, pub j1_angular: Vec3,
    pub j2_linear: Vec3, pub j2_angular: Vec3,
    pub constraint_error: f32, pub cfm: f32,
    pub lower_limit: f32, pub upper_limit: f32,
    pub override_num_solver_iterations: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct SolverInfo {
    pub num_iterations: i32,
    pub erp: f32, pub erp2: f32, pub global_cfm: f32,
    pub split_impulse: bool,
    pub split_impulse_penetration_threshold: f32,
    pub linear_slop: f32,
    pub warmstarting_factor: f32,
    pub solver_mode: i32,
    pub max_error_reduction: f32,
    pub sor: f32,
    pub time_step: f32,
}
impl Default for SolverInfo {
    fn default() -> Self {
        Self { num_iterations: 10, erp: 0.2, erp2: 0.8, global_cfm: 0.0,
            split_impulse: true, split_impulse_penetration_threshold: -0.02,
            linear_slop: 0.0, warmstarting_factor: 0.85,
            solver_mode: 4 | 16, max_error_reduction: 20.0, sor: 1.0,
            time_step: 1.0/60.0 } }
}
pub const MODE_RANDMIZE_ORDER: i32 = 1;
pub const MODE_FRICTION_SEPARATE: i32 = 2;
pub const MODE_USE_WARMSTARTING: i32 = 4;
pub const MODE_USE_2_FRICTION_DIRECTIONS: i32 = 16;
pub const MODE_INTERLEAVE: i32 = 512;

/// The solver: persistent arrays reused across solve_group calls.
#[derive(Default)]
pub struct SequentialImpulseSolver {
    pub tmp_solver_bodies: Vec<SolverBody>,
    pub contact_constraints: Vec<SolverRow>,
    pub friction_constraints: Vec<SolverRow>,
    pub joint_constraints: Vec<SolverRow>,
    pub rand_seed: u64,
    pub least_squares_residual: f32,
    body_index_map: Vec<i32>, // rigid input index -> solver body index
}

impl SequentialImpulseSolver {
    pub fn new() -> Self { Self::default() }
    pub fn reset(&mut self) {
        self.tmp_solver_bodies.clear();
        self.contact_constraints.clear();
        self.friction_constraints.clear();
        self.joint_constraints.clear();
    }
    fn rand_int(&mut self, n: usize) -> usize {
        self.rand_seed = self.rand_seed.wrapping_mul(1664525)
            .wrapping_add(1013904223);
        if n == 0 { 0 } else { ((self.rand_seed >> 16) % n as u64) as usize }
    }

    /// getOrInitSolverBody + initSolverBody.
    pub fn get_or_init_solver_body(&mut self, rigid_index: usize,
                                   input: &RigidBodyInput) -> usize {
        if self.body_index_map.len() <= rigid_index {
            self.body_index_map.resize(rigid_index + 1, -1);
        }
        let existing = self.body_index_map[rigid_index];
        if existing >= 0 { return existing as usize; }
        let id = self.tmp_solver_bodies.len();
        self.tmp_solver_bodies.push(SolverBody {
            original_body_id: input.body_id,
            delta_lin_vel: Vec3::ZERO, delta_ang_vel: Vec3::ZERO,
            push_vel: Vec3::ZERO, turn_vel: Vec3::ZERO,
            lin_vel: input.lin_vel, ang_vel: input.ang_vel,
            inv_mass: Vec3::new(input.inv_mass, input.inv_mass, input.inv_mass),
            linear_factor: input.linear_factor,
            angular_factor: input.angular_factor,
            external_force_impulse: input.external_force_impulse,
            external_torque_impulse: input.external_torque_impulse,
        });
        self.body_index_map[rigid_index] = id as i32;
        id
    }

    /// convertBodies: create solver bodies for all inputs (fixed body
    /// appended by caller as an inv_mass=0 input when needed).
    pub fn convert_bodies(&mut self, inputs: &[RigidBodyInput]) {
        self.tmp_solver_bodies.clear();
        self.body_index_map = vec![-1; inputs.len()];
        for (i, input) in inputs.iter().enumerate() {
            self.get_or_init_solver_body(i, input);
        }
    }

    fn setup_row_geometry(&self, row: &mut SolverRow,
                          inputs: &[RigidBodyInput],
                          rigid_a: usize, rigid_b: usize,
                          normal: Vec3, rel_a: Vec3, rel_b: Vec3) {
        row.normal1 = normal;
        row.normal2 = normal.scale(-1.0);
        row.relpos1_cross_normal = rel_a.cross(normal);
        row.relpos2_cross_normal = rel_b.cross(normal.scale(-1.0));
        row.angular_component_a = mat_vec(inputs[rigid_a].inv_inertia_world,
                                          row.relpos1_cross_normal);
        row.angular_component_b = mat_vec(inputs[rigid_b].inv_inertia_world,
                                          row.relpos2_cross_normal);
        let diag = inputs[rigid_a].inv_mass + inputs[rigid_b].inv_mass
            + row.angular_component_a.dot(row.relpos1_cross_normal)
            + row.angular_component_b.dot(row.relpos2_cross_normal);
        row.jac_diag_ab_inv = if diag > 0.0 { 1.0 / diag } else { 0.0 };
        row.solver_body_id_a = self.body_index_map[rigid_a] as usize;
        row.solver_body_id_b = self.body_index_map[rigid_b] as usize;
    }

    /// setupContactConstraint + convertContact: normal row with
    /// restitution, ERP penetration recovery (split or Baumgarte),
    /// warmstarting; plus friction rows via setupFrictionConstraint.
    pub fn convert_contacts(&mut self, inputs: &[RigidBodyInput],
                            origins: &[Vec3], contacts: &[ContactPoint],
                            info: &SolverInfo) {
        self.contact_constraints.clear();
        self.friction_constraints.clear();
        let fps = if info.time_step > 0.0 { 1.0 / info.time_step } else { 0.0 };
        for cp in contacts {
            if cp.distance > info.linear_slop && cp.applied_impulse == 0.0 {
                // still create row upstream when touching; skip far points
                if cp.distance > 0.0 { continue; }
            }
            let rel_a = cp.position_a - origins[cp.body_a];
            let rel_b = cp.position_b - origins[cp.body_b];
            let normal = cp.normal_on_b.normalized();
            let mut row = SolverRow::default();
            self.setup_row_geometry(&mut row, inputs, cp.body_a, cp.body_b,
                                    normal, rel_a, rel_b);
            row.friction = cp.combined_friction;
            row.contact_point_id = cp.point_id;
            // Relative velocity incl. external impulses.
            let vel_a = inputs[cp.body_a].lin_vel
                + inputs[cp.body_a].external_force_impulse
                + (inputs[cp.body_a].ang_vel
                    + inputs[cp.body_a].external_torque_impulse).cross(rel_a);
            let vel_b = inputs[cp.body_b].lin_vel
                + inputs[cp.body_b].external_force_impulse
                + (inputs[cp.body_b].ang_vel
                    + inputs[cp.body_b].external_torque_impulse).cross(rel_b);
            let rel_vel = normal.dot(vel_a - vel_b);
            let restitution_vel = if rel_vel < -1.0 {
                -cp.combined_restitution * rel_vel } else { 0.0 };
            let penetration = (-cp.distance).max(0.0);
            let erp = if cp.contact_erp > 0.0 { cp.contact_erp } else { info.erp };
            if info.split_impulse
                && cp.distance < info.split_impulse_penetration_threshold {
                row.rhs_penetration = penetration * info.erp2 * fps
                    * row.jac_diag_ab_inv;
                row.rhs = restitution_vel * row.jac_diag_ab_inv;
            } else {
                let bias = (penetration * erp * fps)
                    .min(info.max_error_reduction);
                row.rhs = (restitution_vel + bias) * row.jac_diag_ab_inv;
                row.rhs_penetration = 0.0;
            }
            row.cfm = if cp.contact_cfm > 0.0 { cp.contact_cfm }
                      else { info.global_cfm } * row.jac_diag_ab_inv;
            // Warmstarting.
            if info.solver_mode & MODE_USE_WARMSTARTING != 0 {
                row.applied_impulse = cp.applied_impulse
                    * info.warmstarting_factor;
            }
            let contact_index = self.contact_constraints.len() as i32;
            self.contact_constraints.push(row);
            // Friction directions: tangent basis from relative velocity
            // or cached lateral dirs.
            let dirs = friction_directions(normal, vel_a - vel_b,
                                           cp.lateral_friction_dir1,
                                           cp.lateral_friction_dir2,
                                           info.solver_mode);
            for (k, dir) in dirs.iter().enumerate() {
                let mut frow = SolverRow::default();
                self.setup_row_geometry(&mut frow, inputs, cp.body_a,
                                        cp.body_b, *dir, rel_a, rel_b);
                frow.is_friction = true;
                frow.friction_index = contact_index;
                frow.friction = cp.combined_friction;
                frow.lower_limit = -1e30;
                frow.upper_limit = 1e30;
                frow.rhs = 0.0;
                frow.cfm = info.global_cfm * frow.jac_diag_ab_inv;
                if info.solver_mode & MODE_USE_WARMSTARTING != 0 {
                    frow.applied_impulse = if k == 0 {
                        cp.applied_impulse_lateral1 } else {
                        cp.applied_impulse_lateral2 } * info.warmstarting_factor;
                }
                self.friction_constraints.push(frow);
            }
            // Rolling/spinning friction as torsional rows (angular only).
            if cp.rolling_friction > 0.0 || cp.spinning_friction > 0.0 {
                let mut trow = SolverRow::default();
                trow.normal1 = Vec3::ZERO;
                trow.normal2 = Vec3::ZERO;
                trow.relpos1_cross_normal = normal;
                trow.relpos2_cross_normal = normal.scale(-1.0);
                trow.angular_component_a =
                    mat_vec(inputs[cp.body_a].inv_inertia_world, normal);
                trow.angular_component_b =
                    mat_vec(inputs[cp.body_b].inv_inertia_world,
                            normal.scale(-1.0));
                let diag = trow.angular_component_a.dot(normal)
                    + trow.angular_component_b.dot(normal.scale(-1.0));
                trow.jac_diag_ab_inv = if diag > 0.0 { 1.0/diag } else { 0.0 };
                trow.solver_body_id_a = self.body_index_map[cp.body_a] as usize;
                trow.solver_body_id_b = self.body_index_map[cp.body_b] as usize;
                trow.is_friction = true;
                trow.friction_index = contact_index;
                trow.friction = cp.spinning_friction.max(cp.rolling_friction);
                trow.lower_limit = -1e30;
                trow.upper_limit = 1e30;
                self.friction_constraints.push(trow);
            }
        }
        // Apply warmstart impulses to delta velocities.
        if info.solver_mode & MODE_USE_WARMSTARTING != 0 {
            let rows: Vec<SolverRow> = self.contact_constraints.iter()
                .chain(self.friction_constraints.iter()).copied().collect();
            for row in &rows {
                if row.applied_impulse != 0.0 {
                    self.apply_impulse(row, row.applied_impulse, false);
                }
            }
        }
    }

    /// convertJoints: Info2 rows -> solver rows (setupSolverConstraint).
    pub fn convert_joints(&mut self, inputs: &[RigidBodyInput],
                          joints: &[JointRow], info: &SolverInfo) {
        self.joint_constraints.clear();
        for jr in joints {
            let mut row = SolverRow::default();
            row.normal1 = jr.j1_linear;
            row.relpos1_cross_normal = jr.j1_angular;
            row.normal2 = jr.j2_linear;
            row.relpos2_cross_normal = jr.j2_angular;
            row.angular_component_a =
                mat_vec(inputs[jr.body_a].inv_inertia_world, jr.j1_angular);
            row.angular_component_b =
                mat_vec(inputs[jr.body_b].inv_inertia_world, jr.j2_angular);
            let diag = inputs[jr.body_a].inv_mass
                    * jr.j1_linear.dot(jr.j1_linear)
                + inputs[jr.body_b].inv_mass * jr.j2_linear.dot(jr.j2_linear)
                + row.angular_component_a.dot(jr.j1_angular)
                + row.angular_component_b.dot(jr.j2_angular)
                + jr.cfm;
            row.jac_diag_ab_inv = if diag > 0.0 { 1.0/diag } else { 0.0 };
            let rel_vel = jr.j1_linear.dot(inputs[jr.body_a].lin_vel
                    + inputs[jr.body_a].external_force_impulse)
                + jr.j1_angular.dot(inputs[jr.body_a].ang_vel
                    + inputs[jr.body_a].external_torque_impulse)
                + jr.j2_linear.dot(inputs[jr.body_b].lin_vel
                    + inputs[jr.body_b].external_force_impulse)
                + jr.j2_angular.dot(inputs[jr.body_b].ang_vel
                    + inputs[jr.body_b].external_torque_impulse);
            row.rhs = (-jr.constraint_error - rel_vel) * row.jac_diag_ab_inv;
            row.cfm = jr.cfm * row.jac_diag_ab_inv;
            row.lower_limit = jr.lower_limit;
            row.upper_limit = jr.upper_limit;
            row.solver_body_id_a = self.body_index_map[jr.body_a] as usize;
            row.solver_body_id_b = self.body_index_map[jr.body_b] as usize;
            row.override_num_solver_iterations =
                jr.override_num_solver_iterations;
            let _ = info;
            self.joint_constraints.push(row);
        }
    }

    fn apply_impulse(&mut self, row: &SolverRow, impulse: f32, push: bool) {
        let (ia, ib) = (row.solver_body_id_a, row.solver_body_id_b);
        let apply = |body: &mut SolverBody, normal: Vec3,
                     angular: Vec3, impulse: f32, push: bool| {
            if push {
                body.push_vel += normal.component_mul(body.inv_mass)
                    .scale(impulse);
                body.turn_vel += angular.scale(impulse);
            } else {
                body.delta_lin_vel += normal.component_mul(body.inv_mass)
                    .scale(impulse);
                body.delta_ang_vel += angular.scale(impulse);
            }
        };
        if ia == ib {
            let body = &mut self.tmp_solver_bodies[ia];
            apply(body, row.normal1 + row.normal2,
                  row.angular_component_a + row.angular_component_b,
                  impulse, push);
            return;
        }
        // Split borrow.
        let (lo, hi) = if ia < ib { (ia, ib) } else { (ib, ia) };
        let (left, right) = self.tmp_solver_bodies.split_at_mut(hi);
        let (body_a, body_b) = if ia < ib {
            (&mut left[lo], &mut right[0])
        } else {
            (&mut right[0], &mut left[lo])
        };
        apply(body_a, row.normal1, row.angular_component_a, impulse, push);
        apply(body_b, row.normal2, row.angular_component_b, impulse, push);
    }

    fn row_rel_vel(&self, row: &SolverRow, push: bool) -> f32 {
        let a = &self.tmp_solver_bodies[row.solver_body_id_a];
        let b = &self.tmp_solver_bodies[row.solver_body_id_b];
        if push {
            row.normal1.dot(a.push_vel)
                + row.relpos1_cross_normal.dot(a.turn_vel)
                + row.normal2.dot(b.push_vel)
                + row.relpos2_cross_normal.dot(b.turn_vel)
        } else {
            row.normal1.dot(a.lin_vel + a.delta_lin_vel)
                + row.relpos1_cross_normal.dot(a.ang_vel + a.delta_ang_vel)
                + row.normal2.dot(b.lin_vel + b.delta_lin_vel)
                + row.relpos2_cross_normal.dot(b.ang_vel + b.delta_ang_vel)
        }
    }

    /// resolveSingleConstraintRowGeneric.
    pub fn resolve_row(&mut self, row_index: usize, kind: RowKind,
                       sor: f32) -> f32 {
        let row = match kind {
            RowKind::Contact => self.contact_constraints[row_index],
            RowKind::Friction => self.friction_constraints[row_index],
            RowKind::Joint => self.joint_constraints[row_index],
        };
        let rel_vel = self.row_rel_vel(&row, false);
        let mut delta = row.rhs - rel_vel * row.jac_diag_ab_inv
            - row.applied_impulse * row.cfm;
        delta *= sor;
        let (mut lo, mut hi) = (row.lower_limit, row.upper_limit);
        if kind == RowKind::Friction && row.friction_index >= 0 {
            // Implicit cone: |friction| <= mu * normal impulse.
            let normal_impulse = self.contact_constraints
                [row.friction_index as usize].applied_impulse;
            let max_friction = row.friction * normal_impulse;
            lo = -max_friction;
            hi = max_friction;
        }
        let new_accum = (row.applied_impulse + delta).clamp(lo, hi);
        let applied = new_accum - row.applied_impulse;
        match kind {
            RowKind::Contact =>
                self.contact_constraints[row_index].applied_impulse = new_accum,
            RowKind::Friction =>
                self.friction_constraints[row_index].applied_impulse = new_accum,
            RowKind::Joint =>
                self.joint_constraints[row_index].applied_impulse = new_accum,
        }
        if applied != 0.0 { self.apply_impulse(&row, applied, false); }
        applied.abs()
    }

    /// resolveSplitPenetrationImpulse.
    pub fn resolve_split_penetration_row(&mut self, row_index: usize) -> f32 {
        let row = self.contact_constraints[row_index];
        if row.rhs_penetration == 0.0 { return 0.0; }
        let rel_vel = self.row_rel_vel(&row, true);
        let delta = row.rhs_penetration - rel_vel * row.jac_diag_ab_inv;
        let new_accum = (row.applied_push_impulse + delta).max(0.0);
        let applied = new_accum - row.applied_push_impulse;
        self.contact_constraints[row_index].applied_push_impulse = new_accum;
        if applied != 0.0 { self.apply_impulse(&row, applied, true); }
        applied.abs()
    }

    /// solveGroupCacheFriendlyIterations + split impulse iterations.
    pub fn solve_iterations(&mut self, info: &SolverInfo) -> f32 {
        let mut residual = 0.0f32;
        for iteration in 0..info.num_iterations.max(1) {
            residual = 0.0;
            let interleave = info.solver_mode & MODE_INTERLEAVE != 0;
            let friction_separate = info.solver_mode & MODE_FRICTION_SEPARATE != 0;
            // Joints first (upstream order), honouring override iterations.
            for i in 0..self.joint_constraints.len() {
                let over = self.joint_constraints[i]
                    .override_num_solver_iterations;
                if over > 0 && iteration >= over { continue; }
                residual += self.resolve_row(i, RowKind::Joint, info.sor);
            }
            if interleave {
                let n = self.contact_constraints.len()
                    .max(self.friction_constraints.len());
                for i in 0..n {
                    if i < self.contact_constraints.len() {
                        residual += self.resolve_row(i, RowKind::Contact, info.sor);
                    }
                    if i < self.friction_constraints.len() {
                        residual += self.resolve_row(i, RowKind::Friction, info.sor);
                    }
                }
            } else {
                let order = self.order(self.contact_constraints.len(), info);
                for i in order {
                    residual += self.resolve_row(i, RowKind::Contact, info.sor);
                }
                if !friction_separate || iteration == info.num_iterations - 1 {
                    let order = self.order(self.friction_constraints.len(), info);
                    for i in order {
                        residual += self.resolve_row(i, RowKind::Friction, info.sor);
                    }
                }
            }
            if residual < 1e-10 { break; }
        }
        if info.split_impulse {
            for _ in 0..info.num_iterations.max(1) {
                let mut push_residual = 0.0;
                for i in 0..self.contact_constraints.len() {
                    push_residual += self.resolve_split_penetration_row(i);
                }
                if push_residual < 1e-10 { break; }
            }
        }
        self.least_squares_residual = residual;
        residual
    }

    fn order(&mut self, count: usize, info: &SolverInfo) -> Vec<usize> {
        let mut order: Vec<usize> = (0..count).collect();
        if info.solver_mode & MODE_RANDMIZE_ORDER != 0 && count > 1 {
            for i in (1..count).rev() {
                let j = self.rand_int(i + 1);
                order.swap(i, j);
            }
        }
        order
    }

    /// solveGroup: convert + iterate. Writeback via writeback_bodies /
    /// writeback_contacts.
    pub fn solve_group(&mut self, inputs: &[RigidBodyInput],
                       origins: &[Vec3], contacts: &[ContactPoint],
                       joints: &[JointRow], info: &SolverInfo) -> f32 {
        self.convert_bodies(inputs);
        self.convert_joints(inputs, joints, info);
        self.convert_contacts(inputs, origins, contacts, info);
        self.solve_iterations(info)
    }

    /// writeBackBodies: (body_id, lin_vel, ang_vel, push_vel, turn_vel).
    pub fn writeback_bodies(&self) -> Vec<(i32, Vec3, Vec3, Vec3, Vec3)> {
        self.tmp_solver_bodies.iter().map(|b| {
            (b.original_body_id,
             (b.lin_vel + b.delta_lin_vel + b.external_force_impulse)
                 .component_mul(b.linear_factor),
             (b.ang_vel + b.delta_ang_vel + b.external_torque_impulse)
                 .component_mul(b.angular_factor),
             b.push_vel, b.turn_vel)
        }).collect()
    }

    /// writeBackContacts: (point_id, applied_impulse, lateral1, lateral2)
    /// for warmstarting next frame.
    pub fn writeback_contacts(&self) -> Vec<(i32, f32, f32, f32)> {
        let mut out = Vec::new();
        for (i, row) in self.contact_constraints.iter().enumerate() {
            let mut lat = [0.0f32; 2];
            let mut k = 0;
            for f in &self.friction_constraints {
                if f.friction_index == i as i32 && k < 2 {
                    lat[k] = f.applied_impulse;
                    k += 1;
                }
            }
            out.push((row.contact_point_id, row.applied_impulse, lat[0], lat[1]));
        }
        out
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RowKind { Contact, Friction, Joint }

/// Friction tangent directions: velocity-aligned first direction when
/// allowed, else cached lateral dirs / arbitrary tangent basis.
pub fn friction_directions(normal: Vec3, rel_vel: Vec3,
                           cached1: Vec3, cached2: Vec3,
                           solver_mode: i32) -> Vec<Vec3> {
    let tangent_vel = rel_vel - normal.scale(normal.dot(rel_vel));
    let dir1 = if tangent_vel.length() > 1e-4 {
        tangent_vel.normalized()
    } else if cached1.length() > 0.5 {
        cached1.normalized()
    } else {
        let helper = if normal.0[0].abs() < 0.9 {
            Vec3::new(1.0,0.0,0.0) } else { Vec3::new(0.0,1.0,0.0) };
        normal.cross(helper).normalized()
    };
    if solver_mode & MODE_USE_2_FRICTION_DIRECTIONS != 0 {
        let dir2 = if cached2.length() > 0.5
            && cached2.dot(dir1).abs() < 0.9 {
            cached2.normalized()
        } else {
            normal.cross(dir1).normalized()
        };
        vec![dir1, dir2]
    } else {
        vec![dir1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input(id: i32, inv_mass: f32, vel: Vec3) -> RigidBodyInput {
        RigidBodyInput { body_id: id, inv_mass,
            inv_inertia_world: [[inv_mass,0.0,0.0],[0.0,inv_mass,0.0],
                                [0.0,0.0,inv_mass]],
            lin_vel: vel, ang_vel: Vec3::ZERO,
            linear_factor: Vec3::ONE, angular_factor: Vec3::ONE,
            external_force_impulse: Vec3::ZERO,
            external_torque_impulse: Vec3::ZERO,
            friction: 0.5, restitution: 0.0 }
    }
    #[test]
    fn ball_resting_on_ground() {
        // Body 0 falling onto static body 1, contact normal +y on A side:
        // normal_on_b points from B to A convention here: use +y.
        let inputs = vec![input(0, 1.0, Vec3::new(0.0,-3.0,0.0)),
                          input(1, 0.0, Vec3::ZERO)];
        let origins = vec![Vec3::new(0.0,1.0,0.0), Vec3::ZERO];
        let contacts = vec![ContactPoint {
            point_id: 0, body_a: 0, body_b: 1,
            position_a: Vec3::ZERO, position_b: Vec3::ZERO,
            normal_on_b: Vec3::new(0.0,1.0,0.0), distance: -0.01,
            combined_friction: 0.5, combined_restitution: 0.0,
            applied_impulse: 0.0, applied_impulse_lateral1: 0.0,
            applied_impulse_lateral2: 0.0,
            lateral_friction_dir1: Vec3::ZERO,
            lateral_friction_dir2: Vec3::ZERO,
            contact_cfm: 0.0, contact_erp: 0.0,
            rolling_friction: 0.0, spinning_friction: 0.0 }];
        let info = SolverInfo::default();
        let mut solver = SequentialImpulseSolver::new();
        solver.solve_group(&inputs, &origins, &contacts, &[], &info);
        let wb = solver.writeback_bodies();
        // Baumgarte bias adds erp*fps*penetration = 0.12 upward velocity.
        assert!(wb[0].1.0[1].abs() < 0.2, "vel={:?}", wb[0].1);
        let wc = solver.writeback_contacts();
        assert!(wc[0].1 > 0.0);
    }
    #[test]
    fn friction_stops_sliding_within_cone() {
        let inputs = vec![input(0, 1.0, Vec3::new(2.0,-1.0,0.0)),
                          input(1, 0.0, Vec3::ZERO)];
        let origins = vec![Vec3::new(0.0,1.0,0.0), Vec3::ZERO];
        let contacts = vec![ContactPoint {
            point_id: 0, body_a: 0, body_b: 1,
            position_a: Vec3::ZERO, position_b: Vec3::ZERO,
            normal_on_b: Vec3::new(0.0,1.0,0.0), distance: 0.0,
            combined_friction: 1.0, combined_restitution: 0.0,
            applied_impulse: 0.0, applied_impulse_lateral1: 0.0,
            applied_impulse_lateral2: 0.0,
            lateral_friction_dir1: Vec3::ZERO,
            lateral_friction_dir2: Vec3::ZERO,
            contact_cfm: 0.0, contact_erp: 0.0,
            rolling_friction: 0.0, spinning_friction: 0.0 }];
        let mut info = SolverInfo::default();
        info.split_impulse = false;
        let mut solver = SequentialImpulseSolver::new();
        solver.solve_group(&inputs, &origins, &contacts, &[], &info);
        let wb = solver.writeback_bodies();
        // normal impulse ~1, mu=1 => friction can remove at most 1 of vx=2
        assert!(wb[0].1.0[0] > 0.9 && wb[0].1.0[0] < 1.1, "vel={:?}", wb[0].1);
    }
    #[test]
    fn joint_row_holds_distance() {
        // Bilateral row along x between two free bodies moving apart.
        let inputs = vec![input(0, 1.0, Vec3::new(-1.0,0.0,0.0)),
                          input(1, 1.0, Vec3::new(1.0,0.0,0.0))];
        let origins = vec![Vec3::ZERO, Vec3::new(2.0,0.0,0.0)];
        let joints = vec![JointRow { body_a: 0, body_b: 1,
            j1_linear: Vec3::new(1.0,0.0,0.0), j1_angular: Vec3::ZERO,
            j2_linear: Vec3::new(-1.0,0.0,0.0), j2_angular: Vec3::ZERO,
            constraint_error: 0.0, cfm: 0.0,
            lower_limit: -1e30, upper_limit: 1e30,
            override_num_solver_iterations: 0 }];
        let info = SolverInfo::default();
        let mut solver = SequentialImpulseSolver::new();
        solver.solve_group(&inputs, &origins, &[], &joints, &info);
        let wb = solver.writeback_bodies();
        assert!(wb[0].1.0[0].abs() < 1e-4 && wb[1].1.0[0].abs() < 1e-4);
    }
}

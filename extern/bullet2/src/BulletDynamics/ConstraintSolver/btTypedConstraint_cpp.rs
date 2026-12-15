//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btTypedConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btTypedConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 214;
pub const STATUS: &str = "written-partial: btSerializer chunk allocation/name registration replaced by byte-buffer serialization; fixed-body singleton replaced by FIXED_BODY_ID";

/// Id of the shared static body used for single-body constraints
/// (upstream getFixedBody()).
pub const FIXED_BODY_ID: i32 = -2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }

/// Constraint row produced by setupSolverConstraint (subset of
/// btSolverConstraint the base class fills).
#[derive(Clone, Copy, Debug, Default)]
pub struct SolverRow {
    pub normal1: Vec3,
    pub normal2: Vec3,
    pub relpos1_cross_normal: Vec3,
    pub relpos2_cross_normal: Vec3,
    pub angular_component_a: Vec3,
    pub angular_component_b: Vec3,
    pub jac_diag_ab_inv: f32,
    pub rhs: f32,
    pub cfm: f32,
    pub lower_limit: f32,
    pub upper_limit: f32,
    pub solver_body_id_a: i32,
    pub solver_body_id_b: i32,
    pub override_num_solver_iterations: i32,
}

/// Info2 row input (mirrors btConstraintInfo2 arrays).
#[derive(Clone, Copy, Debug, Default)]
pub struct Info2Row {
    pub j1_linear: Vec3, pub j1_angular: Vec3,
    pub j2_linear: Vec3, pub j2_angular: Vec3,
    pub constraint_error: f32, pub cfm: f32,
    pub lower_limit: f32, pub upper_limit: f32,
}

/// Body data setupSolverConstraint needs from each rigid body.
#[derive(Clone, Copy, Debug)]
pub struct BodySolverData {
    pub inv_mass: f32,
    pub inv_inertia_world: [[f32;3];3],
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub external_force_impulse: Vec3,  // gravity etc. over step, pre-scaled
    pub external_torque_impulse: Vec3,
}

pub fn mat_vec(m: [[f32;3];3], v: Vec3) -> Vec3 {
    Vec3::new(m[0][0]*v.0[0]+m[0][1]*v.0[1]+m[0][2]*v.0[2],
              m[1][0]*v.0[0]+m[1][1]*v.0[1]+m[1][2]*v.0[2],
              m[2][0]*v.0[0]+m[2][1]*v.0[1]+m[2][2]*v.0[2])
}

/// btTypedConstraint::setupSolverConstraint: convert Info2 rows into
/// solver rows. rhs = -(error*erp*fps + J*v_ext) style upstream:
/// constraintError already carries erp*fps scaling from getInfo2, and the
/// velocity term includes external impulses so gravity is accounted.
pub fn setup_solver_constraint(rows_in: &[Info2Row], fps: f32, erp: f32,
                               damping: f32,
                               body_a: &BodySolverData, body_b: &BodySolverData,
                               solver_body_id_a: i32, solver_body_id_b: i32,
                               override_num_solver_iterations: i32,
                               out: &mut Vec<SolverRow>) {
    let _ = (fps, erp);
    for r in rows_in {
        let angular_a = mat_vec(body_a.inv_inertia_world, r.j1_angular);
        let angular_b = mat_vec(body_b.inv_inertia_world, r.j2_angular);
        let diag = body_a.inv_mass * r.j1_linear.dot(r.j1_linear)
            + body_b.inv_mass * r.j2_linear.dot(r.j2_linear)
            + angular_a.dot(r.j1_angular)
            + angular_b.dot(r.j2_angular)
            + r.cfm;
        let jac_diag_inv = if diag > 0.0 { 1.0 / diag } else { 0.0 };
        // J * (v + external impulse velocity)
        let rel_vel = r.j1_linear.dot(body_a.lin_vel + body_a.external_force_impulse)
            + r.j1_angular.dot(body_a.ang_vel + body_a.external_torque_impulse)
            + r.j2_linear.dot(body_b.lin_vel + body_b.external_force_impulse)
            + r.j2_angular.dot(body_b.ang_vel + body_b.external_torque_impulse);
        let rhs = (-r.constraint_error - rel_vel * damping) * jac_diag_inv;
        out.push(SolverRow {
            normal1: r.j1_linear, normal2: r.j2_linear,
            relpos1_cross_normal: r.j1_angular,
            relpos2_cross_normal: r.j2_angular,
            angular_component_a: angular_a,
            angular_component_b: angular_b,
            jac_diag_ab_inv: jac_diag_inv,
            rhs, cfm: r.cfm * jac_diag_inv,
            lower_limit: r.lower_limit, upper_limit: r.upper_limit,
            solver_body_id_a, solver_body_id_b,
            override_num_solver_iterations,
        });
    }
}

/// getMotorFactor (also in header port; .cpp holds the definition).
pub fn get_motor_factor(pos: f32, low_lim: f32, upp_lim: f32,
                        vel: f32, time_fact: f32) -> f32 {
    if low_lim > upp_lim { return 1.0; }
    let lim_fact = if vel > 0.0 {
        if pos >= upp_lim { 0.0 }
        else if pos < low_lim { 1.0 }
        else { (upp_lim - pos) * time_fact / vel }
    } else if vel < 0.0 {
        if pos <= low_lim { 0.0 }
        else if pos > upp_lim { 1.0 }
        else { (low_lim - pos) * time_fact / vel }
    } else { 1.0 };
    lim_fact.clamp(0.0, 1.0)
}

/// Byte-buffer serialization of the base constraint data
/// (calculateSerializeBufferSize / serialize): fixed little-endian layout.
pub const SERIALIZED_SIZE: usize = 40;
pub fn calculate_serialize_buffer_size() -> usize { SERIALIZED_SIZE }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TypedConstraintRecord {
    pub constraint_type: i32,
    pub user_constraint_type: i32,
    pub user_constraint_id: i32,
    pub needs_feedback: i32,
    pub override_num_solver_iterations: i32,
    pub breaking_impulse_threshold: f32,
    pub is_enabled: i32,
    pub applied_impulse: f32,
    pub dbg_draw_size: f32,
}
impl TypedConstraintRecord {
    pub fn serialize(&self, out: &mut Vec<u8>) {
        for v in [self.constraint_type, self.user_constraint_type,
                  self.user_constraint_id, self.needs_feedback,
                  self.override_num_solver_iterations] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.breaking_impulse_threshold.to_le_bytes());
        out.extend_from_slice(&self.is_enabled.to_le_bytes());
        out.extend_from_slice(&self.applied_impulse.to_le_bytes());
        out.extend_from_slice(&self.dbg_draw_size.to_le_bytes());
        out.extend_from_slice(&0i32.to_le_bytes()); // padding
    }
    pub fn deserialize(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < SERIALIZED_SIZE { return None; }
        let i32_at = |o: usize| i32::from_le_bytes(bytes[o..o+4].try_into().unwrap());
        let f32_at = |o: usize| f32::from_le_bytes(bytes[o..o+4].try_into().unwrap());
        Some(Self {
            constraint_type: i32_at(0), user_constraint_type: i32_at(4),
            user_constraint_id: i32_at(8), needs_feedback: i32_at(12),
            override_num_solver_iterations: i32_at(16),
            breaking_impulse_threshold: f32_at(20), is_enabled: i32_at(24),
            applied_impulse: f32_at(28), dbg_draw_size: f32_at(32) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn body(inv_mass: f32) -> BodySolverData {
        BodySolverData { inv_mass,
            inv_inertia_world: [[inv_mass,0.0,0.0],[0.0,inv_mass,0.0],[0.0,0.0,inv_mass]],
            lin_vel: Vec3::ZERO, ang_vel: Vec3::ZERO,
            external_force_impulse: Vec3::ZERO,
            external_torque_impulse: Vec3::ZERO }
    }
    #[test]
    fn setup_row_rhs_cancels_error() {
        let row = Info2Row { j1_linear: Vec3::new(1.0,0.0,0.0),
            j2_linear: Vec3::new(-1.0,0.0,0.0),
            constraint_error: 2.0, lower_limit: -1e30, upper_limit: 1e30,
            ..Default::default() };
        let mut out = Vec::new();
        setup_solver_constraint(&[row], 60.0, 0.2, 1.0,
            &body(0.5), &body(0.5), 0, 1, 0, &mut out);
        assert_eq!(out.len(), 1);
        // diag = 1, rhs = -2
        assert!((out[0].jac_diag_ab_inv - 1.0).abs() < 1e-6);
        assert!((out[0].rhs + 2.0).abs() < 1e-6);
    }
    #[test]
    fn serialize_roundtrip() {
        let rec = TypedConstraintRecord { constraint_type: 4,
            user_constraint_id: 7, breaking_impulse_threshold: 100.0,
            is_enabled: 1, dbg_draw_size: 5.0, ..Default::default() };
        let mut buf = Vec::new();
        rec.serialize(&mut buf);
        assert_eq!(buf.len(), calculate_serialize_buffer_size());
        assert_eq!(TypedConstraintRecord::deserialize(&buf), Some(rec));
    }
    #[test]
    fn motor_factor_edges() {
        assert_eq!(get_motor_factor(0.0, -1.0, 1.0, 0.0, 60.0), 1.0);
        assert_eq!(get_motor_factor(-1.0, -1.0, 1.0, -1.0, 60.0), 0.0);
    }
}

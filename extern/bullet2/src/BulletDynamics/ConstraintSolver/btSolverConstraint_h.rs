//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSolverConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSolverConstraint.h";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn cross(self, o: Self) -> Self { Self::new(
        self.0[1]*o.0[2]-self.0[2]*o.0[1], self.0[2]*o.0[0]-self.0[0]*o.0[2],
        self.0[0]*o.0[1]-self.0[1]*o.0[0]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]]) } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BtSolverConstraintType { Contact1d = 0, Friction1d = 1 }

/// One 1-DOF solver row. Upstream union (original contact point / row
/// count) modelled as an enum; body pointers become solver-body indices.
#[derive(Clone, Copy, Debug)]
pub struct BtSolverConstraint {
    pub relpos1_cross_normal: Vec3,
    pub contact_normal1: Vec3,
    pub relpos2_cross_normal: Vec3,
    pub contact_normal2: Vec3,
    pub angular_component_a: Vec3,
    pub angular_component_b: Vec3,
    pub applied_impulse: f32,
    pub applied_push_impulse: f32,
    pub friction: f32,
    pub jac_diag_ab_inv: f32,
    pub rhs: f32,
    pub cfm: f32,
    pub lower_limit: f32,
    pub upper_limit: f32,
    pub rhs_penetration: f32,
    pub original: SolverConstraintOriginal,
    pub override_num_solver_iterations: i32,
    pub friction_index: i32,
    pub solver_body_id_a: i32,
    pub solver_body_id_b: i32,
    pub constraint_type: BtSolverConstraintType,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SolverConstraintOriginal {
    ContactPoint(usize),
    NonContactRows(i32),
    None,
}

impl Default for BtSolverConstraint {
    fn default() -> Self {
        Self {
            relpos1_cross_normal: Vec3::ZERO, contact_normal1: Vec3::ZERO,
            relpos2_cross_normal: Vec3::ZERO, contact_normal2: Vec3::ZERO,
            angular_component_a: Vec3::ZERO, angular_component_b: Vec3::ZERO,
            applied_impulse: 0.0, applied_push_impulse: 0.0, friction: 0.0,
            jac_diag_ab_inv: 0.0, rhs: 0.0, cfm: 0.0,
            lower_limit: 0.0, upper_limit: 1.0e30, rhs_penetration: 0.0,
            original: SolverConstraintOriginal::None,
            override_num_solver_iterations: 0, friction_index: -1,
            solver_body_id_a: -1, solver_body_id_b: -1,
            constraint_type: BtSolverConstraintType::Contact1d,
        }
    }
}

impl BtSolverConstraint {
    pub fn setup_geometry(&mut self, normal: Vec3, rel_pos_a: Vec3, rel_pos_b: Vec3,
                          inv_inertia_a: [[f32;3];3], inv_inertia_b: [[f32;3];3],
                          inv_mass_a: f32, inv_mass_b: f32) {
        self.contact_normal1 = normal;
        self.contact_normal2 = normal.scale(-1.0);
        self.relpos1_cross_normal = rel_pos_a.cross(normal);
        self.relpos2_cross_normal = rel_pos_b.cross(normal.scale(-1.0));
        self.angular_component_a = mat_vec(inv_inertia_a, self.relpos1_cross_normal);
        self.angular_component_b = mat_vec(inv_inertia_b, self.relpos2_cross_normal);
        let diag = inv_mass_a + inv_mass_b
            + self.angular_component_a.dot(self.relpos1_cross_normal)
            + self.angular_component_b.dot(self.relpos2_cross_normal);
        self.jac_diag_ab_inv = if diag > 0.0 { 1.0 / diag } else { 0.0 };
    }
    pub fn relative_velocity(&self, lin_a: Vec3, ang_a: Vec3,
                             lin_b: Vec3, ang_b: Vec3) -> f32 {
        self.contact_normal1.dot(lin_a) + self.relpos1_cross_normal.dot(ang_a)
            + self.contact_normal2.dot(lin_b) + self.relpos2_cross_normal.dot(ang_b)
    }
    pub fn clamp_accumulated(&self, accumulated: f32, delta: f32) -> (f32, f32) {
        let new = (accumulated + delta).clamp(self.lower_limit, self.upper_limit);
        (new, new - accumulated)
    }
    pub fn is_friction(&self) -> bool {
        self.constraint_type == BtSolverConstraintType::Friction1d }
    pub fn reset_applied(&mut self) {
        self.applied_impulse = 0.0; self.applied_push_impulse = 0.0; }
}

pub type BtConstraintArray = Vec<BtSolverConstraint>;

pub fn mat_vec(m: [[f32;3];3], v: Vec3) -> Vec3 {
    Vec3::new(m[0][0]*v.0[0]+m[0][1]*v.0[1]+m[0][2]*v.0[2],
              m[1][0]*v.0[0]+m[1][1]*v.0[1]+m[1][2]*v.0[2],
              m[2][0]*v.0[0]+m[2][1]*v.0[1]+m[2][2]*v.0[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    const I: [[f32;3];3] = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
    #[test]
    fn central_contact_diag() {
        let mut c = BtSolverConstraint::default();
        c.setup_geometry(Vec3::new(0.0,1.0,0.0), Vec3::ZERO, Vec3::ZERO, I, I, 0.5, 0.5);
        assert!((c.jac_diag_ab_inv - 1.0).abs() < 1e-6);
        assert_eq!(c.contact_normal2, Vec3::new(0.0,-1.0,0.0));
    }
    #[test]
    fn clamp_respects_limits() {
        let mut c = BtSolverConstraint::default();
        c.lower_limit = 0.0; c.upper_limit = 10.0;
        assert_eq!(c.clamp_accumulated(8.0, 5.0), (10.0, 2.0));
        assert_eq!(c.clamp_accumulated(1.0, -5.0), (0.0, -1.0));
    }
    #[test]
    fn off_centre_reduces_effective_mass() {
        let mut c = BtSolverConstraint::default();
        c.setup_geometry(Vec3::new(0.0,1.0,0.0), Vec3::new(1.0,0.0,0.0),
                         Vec3::ZERO, I, I, 1.0, 0.0);
        assert!((c.jac_diag_ab_inv - 0.5).abs() < 1e-6);
    }
}

//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btJacobianEntry.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btJacobianEntry.h";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written";

/// Minimal 3-vector (btScalar = f32 build), self-contained per file convention.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0] + self.0[1]*o.0[1] + self.0[2]*o.0[2] }
    pub fn cross(self, o: Self) -> Self { Self::new(
        self.0[1]*o.0[2]-self.0[2]*o.0[1],
        self.0[2]*o.0[0]-self.0[0]*o.0[2],
        self.0[0]*o.0[1]-self.0[1]*o.0[0]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn component_mul(self, o: Self) -> Self {
        Self([self.0[0]*o.0[0], self.0[1]*o.0[1], self.0[2]*o.0[2]]) }
    pub fn length2(self) -> f32 { self.dot(self) }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0], self.0[1]+o.0[1], self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0], self.0[1]-o.0[1], self.0[2]-o.0[2]]) } }

/// One Jacobian row for a two-body constraint, as in btJacobianEntry:
/// J = [linear_axis, a_j | -linear_axis, b_j] with precomputed
/// Minv*Jt angular parts and the diagonal J*Minv*Jt.
#[derive(Clone, Copy, Debug, Default)]
pub struct BtJacobianEntry {
    pub linear_joint_axis: Vec3,
    pub a_j: Vec3,
    pub b_j: Vec3,
    pub minv_jt0: Vec3,
    pub minv_jt1: Vec3,
    pub a_diag: f32,
}

impl BtJacobianEntry {
    pub fn new_two_body(linear_axis: Vec3, rel_pos_a: Vec3, rel_pos_b: Vec3,
                        inv_inertia_a: [[f32;3];3], inv_inertia_b: [[f32;3];3],
                        mass_inv_a: f32, mass_inv_b: f32) -> Self {
        let a_j = rel_pos_a.cross(linear_axis).scale(-1.0);
        let b_j = rel_pos_b.cross(linear_axis);
        let minv_jt0 = mat_vec(inv_inertia_a, a_j);
        let minv_jt1 = mat_vec(inv_inertia_b, b_j);
        let a_diag = mass_inv_a + mass_inv_b
            + minv_jt0.dot(a_j) + minv_jt1.dot(b_j);
        Self { linear_joint_axis: linear_axis, a_j, b_j, minv_jt0, minv_jt1, a_diag }
    }
    pub fn new_one_body(linear_axis: Vec3, rel_pos_a: Vec3,
                        inv_inertia_a: [[f32;3];3], mass_inv_a: f32) -> Self {
        let a_j = rel_pos_a.cross(linear_axis).scale(-1.0);
        let minv_jt0 = mat_vec(inv_inertia_a, a_j);
        let a_diag = mass_inv_a + minv_jt0.dot(a_j);
        Self { linear_joint_axis: linear_axis, a_j, b_j: Vec3::ZERO,
               minv_jt0, minv_jt1: Vec3::ZERO, a_diag }
    }
    pub fn new_angular(axis_a: Vec3, axis_b: Vec3,
                       inv_inertia_a: [[f32;3];3], inv_inertia_b: [[f32;3];3]) -> Self {
        let minv_jt0 = mat_vec(inv_inertia_a, axis_a);
        let minv_jt1 = mat_vec(inv_inertia_b, axis_b);
        let a_diag = minv_jt0.dot(axis_a) + minv_jt1.dot(axis_b);
        Self { linear_joint_axis: Vec3::ZERO, a_j: axis_a, b_j: axis_b,
               minv_jt0, minv_jt1, a_diag }
    }
    pub fn diagonal(&self) -> f32 { self.a_diag }
    pub fn non_diagonal_one_body(&self, other: &Self, mass_inv_a: f32) -> f32 {
        mass_inv_a * self.linear_joint_axis.dot(other.linear_joint_axis)
            + self.minv_jt0.dot(other.a_j)
    }
    pub fn non_diagonal_two_bodies(&self, other: &Self,
                                   mass_inv_a: f32, mass_inv_b: f32) -> f32 {
        let lin = self.linear_joint_axis.component_mul(other.linear_joint_axis);
        let sum = self.minv_jt0.component_mul(other.a_j)
            + self.minv_jt1.component_mul(other.b_j)
            + lin.scale(mass_inv_a) + lin.scale(mass_inv_b);
        sum.0[0] + sum.0[1] + sum.0[2]
    }
    pub fn relative_velocity(&self, lin_a: Vec3, ang_a: Vec3,
                             lin_b: Vec3, ang_b: Vec3) -> f32 {
        self.linear_joint_axis.dot(lin_a - lin_b)
            + self.a_j.dot(ang_a) + self.b_j.dot(ang_b)
    }
    pub fn apply_impulse(&self, lambda: f32, mass_inv_a: f32, mass_inv_b: f32)
        -> (Vec3, Vec3, Vec3, Vec3) {
        (self.linear_joint_axis.scale(lambda * mass_inv_a),
         self.minv_jt0.scale(lambda),
         self.linear_joint_axis.scale(-lambda * mass_inv_b),
         self.minv_jt1.scale(lambda))
    }
    pub fn effective_mass(&self) -> f32 {
        if self.a_diag > 0.0 { 1.0 / self.a_diag } else { 0.0 } }
}

pub fn mat_vec(m: [[f32;3];3], v: Vec3) -> Vec3 {
    Vec3::new(m[0][0]*v.0[0]+m[0][1]*v.0[1]+m[0][2]*v.0[2],
              m[1][0]*v.0[0]+m[1][1]*v.0[1]+m[1][2]*v.0[2],
              m[2][0]*v.0[0]+m[2][1]*v.0[1]+m[2][2]*v.0[2])
}
pub fn diag3(d: Vec3) -> [[f32;3];3] {
    [[d.0[0],0.0,0.0],[0.0,d.0[1],0.0],[0.0,0.0,d.0[2]]] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn central_row_diag_is_mass_sum() {
        let e = BtJacobianEntry::new_two_body(Vec3::new(0.0,1.0,0.0),
            Vec3::ZERO, Vec3::ZERO, diag3(Vec3::new(0.5,0.5,0.5)),
            diag3(Vec3::new(0.25,0.25,0.25)), 0.5, 0.25);
        assert!((e.diagonal() - 0.75).abs() < 1e-6);
    }
    #[test]
    fn impulse_cancels_relative_velocity() {
        let e = BtJacobianEntry::new_two_body(Vec3::new(1.0,0.0,0.0),
            Vec3::new(0.0,1.0,0.0), Vec3::new(0.0,-1.0,0.0),
            diag3(Vec3::new(1.0,1.0,1.0)), diag3(Vec3::new(1.0,1.0,1.0)), 1.0, 1.0);
        let la = Vec3::new(-2.0,0.0,0.0);
        let rel = e.relative_velocity(la, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
        let (dl_a, da_a, dl_b, da_b) = e.apply_impulse(-rel / e.diagonal(), 1.0, 1.0);
        let rel2 = e.relative_velocity(la+dl_a, da_a, dl_b, da_b);
        assert!(rel2.abs() < 1e-5, "rel2={rel2}");
    }
    #[test]
    fn non_diagonal_symmetric() {
        let a = BtJacobianEntry::new_two_body(Vec3::new(1.0,0.0,0.0),
            Vec3::new(0.0,1.0,0.0), Vec3::ZERO,
            diag3(Vec3::new(1.0,2.0,3.0)), diag3(Vec3::ZERO), 1.0, 0.0);
        let b = BtJacobianEntry::new_two_body(Vec3::new(0.0,1.0,0.0),
            Vec3::new(1.0,0.0,0.0), Vec3::ZERO,
            diag3(Vec3::new(1.0,2.0,3.0)), diag3(Vec3::ZERO), 1.0, 0.0);
        assert!((a.non_diagonal_two_bodies(&b,1.0,0.0)
               - b.non_diagonal_two_bodies(&a,1.0,0.0)).abs() < 1e-6);
    }
}

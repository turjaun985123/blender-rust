//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSolve2LinearConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSolve2LinearConstraint.h";
pub const ORIGINAL_LINES: u32 = 101;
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

/// Body data the pair solver reads/writes (btRigidBody subset).
#[derive(Clone, Copy, Debug)]
pub struct BodyData {
    pub inv_mass: f32,
    pub inv_inertia_world: [[f32;3];3],
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub origin: Vec3,
}
impl BodyData {
    pub fn velocity_at(&self, world_point: Vec3) -> Vec3 {
        self.lin_vel + self.ang_vel.cross(world_point - self.origin) }
    pub fn apply_impulse_at(&mut self, impulse: Vec3, rel_pos: Vec3) {
        self.lin_vel = self.lin_vel + impulse.scale(self.inv_mass);
        let torque_impulse = rel_pos.cross(impulse);
        self.ang_vel = self.ang_vel + mat_vec(self.inv_inertia_world, torque_impulse);
    }
}

pub fn mat_vec(m: [[f32;3];3], v: Vec3) -> Vec3 {
    Vec3::new(m[0][0]*v.0[0]+m[0][1]*v.0[1]+m[0][2]*v.0[2],
              m[1][0]*v.0[0]+m[1][1]*v.0[1]+m[1][2]*v.0[2],
              m[2][0]*v.0[0]+m[2][1]*v.0[1]+m[2][2]*v.0[2])
}

/// btSolve2LinearConstraint: simultaneous solve of two linear constraint
/// rows sharing two bodies (used by the obsolete contact solver).
#[derive(Clone, Copy, Debug)]
pub struct BtSolve2LinearConstraint {
    pub tau: f32,
    pub damping: f32,
}
impl Default for BtSolve2LinearConstraint {
    fn default() -> Self { Self { tau: 0.3, damping: 1.0 } } }

impl BtSolve2LinearConstraint {
    pub fn new() -> Self { Self::default() }

    /// Effective-mass matrix entries for two rows (normals n0, n1 at
    /// relative positions r0/r1 on each body): a00, a01, a11 of
    /// J Minv J^T. Shared by bilateral/unilateral/angular variants.
    pub fn mass_matrix(&self, body0: &BodyData, body1: &BodyData,
                       rel0_a: Vec3, normal_a: Vec3,
                       rel0_b: Vec3, normal_b: Vec3,
                       rel1_a: Vec3, rel1_b: Vec3) -> (f32, f32, f32) {
        let ang = |body: &BodyData, rel: Vec3, n: Vec3| {
            mat_vec(body.inv_inertia_world, rel.cross(n)) };
        let a00 = body0.inv_mass + body1.inv_mass
            + ang(body0, rel0_a, normal_a).dot(rel0_a.cross(normal_a))
            + ang(body1, rel0_b, normal_a).dot(rel0_b.cross(normal_a));
        let a11 = body0.inv_mass + body1.inv_mass
            + ang(body0, rel1_a, normal_b).dot(rel1_a.cross(normal_b))
            + ang(body1, rel1_b, normal_b).dot(rel1_b.cross(normal_b));
        let a01 = (body0.inv_mass + body1.inv_mass) * normal_a.dot(normal_b)
            + ang(body0, rel0_a, normal_a).dot(rel1_a.cross(normal_b))
            + ang(body1, rel0_b, normal_a).dot(rel1_b.cross(normal_b));
        (a00, a01, a11)
    }

    /// Bilateral pair: solve A * imp = rhs exactly (2x2), impulses may be
    /// either sign. Returns (imp0, imp1) increments.
    pub fn solve_bilateral(a00: f32, a01: f32, a11: f32,
                           rhs0: f32, rhs1: f32) -> (f32, f32) {
        let det = a00 * a11 - a01 * a01;
        if det.abs() < 1e-12 {
            // Degenerate (parallel rows): fall back to independent solves.
            return (if a00 > 0.0 { rhs0 / a00 } else { 0.0 },
                    if a11 > 0.0 { rhs1 / a11 } else { 0.0 });
        }
        ((rhs0 * a11 - rhs1 * a01) / det,
         (rhs1 * a00 - rhs0 * a01) / det)
    }

    /// Unilateral pair: impulses clamped >= 0 with active-set fallback —
    /// if one goes negative, resolve the other alone (upstream logic).
    pub fn solve_unilateral(a00: f32, a01: f32, a11: f32,
                            rhs0: f32, rhs1: f32) -> (f32, f32) {
        let (mut i0, mut i1) = Self::solve_bilateral(a00, a01, a11, rhs0, rhs1);
        if i0 < 0.0 && i1 < 0.0 {
            i0 = 0.0; i1 = 0.0;
        } else if i0 < 0.0 {
            i0 = 0.0;
            i1 = if a11 > 0.0 { (rhs1 / a11).max(0.0) } else { 0.0 };
        } else if i1 < 0.0 {
            i1 = 0.0;
            i0 = if a00 > 0.0 { (rhs0 / a00).max(0.0) } else { 0.0 };
        }
        (i0, i1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bilateral_independent_rows() {
        let (i0, i1) = BtSolve2LinearConstraint::solve_bilateral(
            2.0, 0.0, 4.0, 6.0, 8.0);
        assert!((i0-3.0).abs() < 1e-6 && (i1-2.0).abs() < 1e-6);
    }
    #[test]
    fn unilateral_clamps_negative() {
        let (i0, i1) = BtSolve2LinearConstraint::solve_unilateral(
            1.0, 0.5, 1.0, -1.0, 2.0);
        assert_eq!(i0, 0.0);
        assert!((i1-2.0).abs() < 1e-6);
    }
    #[test]
    fn mass_matrix_central() {
        let s = BtSolve2LinearConstraint::new();
        let b = BodyData { inv_mass: 0.5,
            inv_inertia_world: [[0.5,0.0,0.0],[0.0,0.5,0.0],[0.0,0.0,0.5]],
            lin_vel: Vec3::ZERO, ang_vel: Vec3::ZERO, origin: Vec3::ZERO };
        let (a00, a01, a11) = s.mass_matrix(&b, &b,
            Vec3::ZERO, Vec3::new(0.0,1.0,0.0),
            Vec3::ZERO, Vec3::new(1.0,0.0,0.0),
            Vec3::ZERO, Vec3::ZERO);
        assert!((a00-1.0).abs() < 1e-6);
        assert!(a01.abs() < 1e-6);
        assert!((a11-1.0).abs() < 1e-6);
    }
}

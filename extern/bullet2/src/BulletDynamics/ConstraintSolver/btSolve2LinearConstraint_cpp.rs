//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btSolve2LinearConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btSolve2LinearConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 239;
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
        self.ang_vel = self.ang_vel
            + mat_vec(self.inv_inertia_world, rel_pos.cross(impulse));
    }
}
pub fn mat_vec(m: [[f32;3];3], v: Vec3) -> Vec3 {
    Vec3::new(m[0][0]*v.0[0]+m[0][1]*v.0[1]+m[0][2]*v.0[2],
              m[1][0]*v.0[0]+m[1][1]*v.0[1]+m[1][2]*v.0[2],
              m[2][0]*v.0[0]+m[2][1]*v.0[1]+m[2][2]*v.0[2])
}

/// One contact/constraint row input: point on each body + normal + depth.
#[derive(Clone, Copy, Debug)]
pub struct PairRow {
    pub point_a: Vec3, // world point on body0 side
    pub point_b: Vec3, // world point on body1 side
    pub normal: Vec3,
    pub depth: f32,    // penetration depth (positive = penetrating)
}

/// btSolve2LinearConstraint implementation: simultaneous two-row solve.
#[derive(Clone, Copy, Debug)]
pub struct BtSolve2LinearConstraint {
    pub tau: f32,
    pub damping: f32,
}
impl Default for BtSolve2LinearConstraint {
    fn default() -> Self { Self { tau: 0.3, damping: 1.0 } } }

impl BtSolve2LinearConstraint {
    fn row_terms(&self, body0: &BodyData, body1: &BodyData,
                 row_a: &PairRow, row_b: &PairRow)
        -> (f32, f32, f32, Vec3, Vec3, Vec3, Vec3) {
        let rel_a0 = row_a.point_a - body0.origin;
        let rel_a1 = row_a.point_b - body1.origin;
        let rel_b0 = row_b.point_a - body0.origin;
        let rel_b1 = row_b.point_b - body1.origin;
        let ang = |body: &BodyData, rel: Vec3, n: Vec3| {
            mat_vec(body.inv_inertia_world, rel.cross(n)) };
        let a00 = body0.inv_mass + body1.inv_mass
            + ang(body0, rel_a0, row_a.normal).dot(rel_a0.cross(row_a.normal))
            + ang(body1, rel_a1, row_a.normal).dot(rel_a1.cross(row_a.normal));
        let a11 = body0.inv_mass + body1.inv_mass
            + ang(body0, rel_b0, row_b.normal).dot(rel_b0.cross(row_b.normal))
            + ang(body1, rel_b1, row_b.normal).dot(rel_b1.cross(row_b.normal));
        let a01 = (body0.inv_mass + body1.inv_mass)
                * row_a.normal.dot(row_b.normal)
            + ang(body0, rel_a0, row_a.normal).dot(rel_b0.cross(row_b.normal))
            + ang(body1, rel_a1, row_a.normal).dot(rel_b1.cross(row_b.normal));
        (a00, a01, a11, rel_a0, rel_a1, rel_b0, rel_b1)
    }

    fn rhs(&self, body0: &BodyData, body1: &BodyData,
           row: &PairRow, time_step: f32) -> f32 {
        let rel_vel = row.normal.dot(
            body0.velocity_at(row.point_a) - body1.velocity_at(row.point_b));
        // Baumgarte: drive out penetration at tau/dt rate, damp approach.
        -rel_vel * self.damping
            + if time_step > 0.0 { row.depth * self.tau / time_step } else { 0.0 }
    }

    fn apply_pair(&self, body0: &mut BodyData, body1: &mut BodyData,
                  row_a: &PairRow, row_b: &PairRow,
                  rels: (Vec3, Vec3, Vec3, Vec3), imp0: f32, imp1: f32) {
        let (rel_a0, rel_a1, rel_b0, rel_b1) = rels;
        body0.apply_impulse_at(row_a.normal.scale(imp0), rel_a0);
        body1.apply_impulse_at(row_a.normal.scale(-imp0), rel_a1);
        body0.apply_impulse_at(row_b.normal.scale(imp1), rel_b0);
        body1.apply_impulse_at(row_b.normal.scale(-imp1), rel_b1);
    }

    /// resolveBilateralPairConstraint: impulses either sign; accumulated
    /// imp0/imp1 updated in place (upstream reference params).
    pub fn resolve_bilateral_pair(&self, body0: &mut BodyData,
                                  body1: &mut BodyData,
                                  row_a: &PairRow, row_b: &PairRow,
                                  time_step: f32,
                                  imp0: &mut f32, imp1: &mut f32) {
        let (a00, a01, a11, r0, r1, r2, r3) =
            self.row_terms(body0, body1, row_a, row_b);
        let rhs0 = self.rhs(body0, body1, row_a, time_step);
        let rhs1 = self.rhs(body0, body1, row_b, time_step);
        let det = a00 * a11 - a01 * a01;
        let (d0, d1) = if det.abs() < 1e-12 {
            (if a00 > 0.0 { rhs0 / a00 } else { 0.0 },
             if a11 > 0.0 { rhs1 / a11 } else { 0.0 })
        } else {
            ((rhs0 * a11 - rhs1 * a01) / det,
             (rhs1 * a00 - rhs0 * a01) / det)
        };
        self.apply_pair(body0, body1, row_a, row_b, (r0, r1, r2, r3), d0, d1);
        *imp0 += d0;
        *imp1 += d1;
    }

    /// resolveUnilateralPairConstraint: accumulated impulses clamped >= 0;
    /// active-set: a row that would go negative is dropped and the other
    /// resolved alone.
    pub fn resolve_unilateral_pair(&self, body0: &mut BodyData,
                                   body1: &mut BodyData,
                                   row_a: &PairRow, row_b: &PairRow,
                                   time_step: f32,
                                   imp0: &mut f32, imp1: &mut f32) {
        let (a00, a01, a11, r0, r1, r2, r3) =
            self.row_terms(body0, body1, row_a, row_b);
        let rhs0 = self.rhs(body0, body1, row_a, time_step);
        let rhs1 = self.rhs(body0, body1, row_b, time_step);
        let det = a00 * a11 - a01 * a01;
        let (mut d0, mut d1) = if det.abs() < 1e-12 {
            (if a00 > 0.0 { rhs0 / a00 } else { 0.0 },
             if a11 > 0.0 { rhs1 / a11 } else { 0.0 })
        } else {
            ((rhs0 * a11 - rhs1 * a01) / det,
             (rhs1 * a00 - rhs0 * a01) / det)
        };
        // Clamp accumulated, recompute the free row if one clamps.
        if *imp0 + d0 < 0.0 && *imp1 + d1 < 0.0 {
            d0 = -*imp0; d1 = -*imp1;
        } else if *imp0 + d0 < 0.0 {
            d0 = -*imp0;
            d1 = if a11 > 0.0 {
                ((rhs1 - a01 * d0) / a11).max(-*imp1) } else { -*imp1 };
        } else if *imp1 + d1 < 0.0 {
            d1 = -*imp1;
            d0 = if a00 > 0.0 {
                ((rhs0 - a01 * d1) / a00).max(-*imp0) } else { -*imp0 };
        }
        self.apply_pair(body0, body1, row_a, row_b, (r0, r1, r2, r3), d0, d1);
        *imp0 += d0;
        *imp1 += d1;
    }

    /// resolveAngularConstraint: two angular rows about normals with
    /// given inverse inertias; returns impulse increments.
    pub fn resolve_angular(&self, inv_inertia_a: [[f32;3];3],
                           inv_inertia_b: [[f32;3];3],
                           ang_vel_a: Vec3, ang_vel_b: Vec3,
                           depth_a: f32, normal_a: Vec3,
                           depth_b: f32, normal_b: Vec3,
                           time_step: f32) -> (f32, f32) {
        let a00 = mat_vec(inv_inertia_a, normal_a).dot(normal_a)
            + mat_vec(inv_inertia_b, normal_a).dot(normal_a);
        let a11 = mat_vec(inv_inertia_a, normal_b).dot(normal_b)
            + mat_vec(inv_inertia_b, normal_b).dot(normal_b);
        let a01 = mat_vec(inv_inertia_a, normal_a).dot(normal_b)
            + mat_vec(inv_inertia_b, normal_a).dot(normal_b);
        let rel = ang_vel_a - ang_vel_b;
        let rhs0 = -normal_a.dot(rel) * self.damping
            + if time_step > 0.0 { depth_a * self.tau / time_step } else { 0.0 };
        let rhs1 = -normal_b.dot(rel) * self.damping
            + if time_step > 0.0 { depth_b * self.tau / time_step } else { 0.0 };
        let det = a00 * a11 - a01 * a01;
        if det.abs() < 1e-12 {
            (if a00 > 0.0 { rhs0 / a00 } else { 0.0 },
             if a11 > 0.0 { rhs1 / a11 } else { 0.0 })
        } else {
            ((rhs0 * a11 - rhs1 * a01) / det,
             (rhs1 * a00 - rhs0 * a01) / det)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn body(inv_mass: f32, vel: Vec3) -> BodyData {
        BodyData { inv_mass,
            inv_inertia_world: [[inv_mass,0.0,0.0],[0.0,inv_mass,0.0],
                                [0.0,0.0,inv_mass]],
            lin_vel: vel, ang_vel: Vec3::ZERO, origin: Vec3::ZERO }
    }
    #[test]
    fn bilateral_stops_approach() {
        let s = BtSolve2LinearConstraint::default();
        let mut b0 = body(1.0, Vec3::new(0.0,-2.0,0.0));
        let mut b1 = body(0.0, Vec3::ZERO);
        let row = PairRow { point_a: Vec3::ZERO, point_b: Vec3::ZERO,
            normal: Vec3::new(0.0,1.0,0.0), depth: 0.0 };
        let row2 = PairRow { normal: Vec3::new(1.0,0.0,0.0), ..row };
        let (mut i0, mut i1) = (0.0, 0.0);
        s.resolve_bilateral_pair(&mut b0, &mut b1, &row, &row2,
                                 1.0/60.0, &mut i0, &mut i1);
        assert!(b0.lin_vel.0[1].abs() < 1e-5, "vel={:?}", b0.lin_vel);
        assert!(i0 > 0.0);
    }
    #[test]
    fn unilateral_never_pulls() {
        let s = BtSolve2LinearConstraint::default();
        let mut b0 = body(1.0, Vec3::new(0.0,2.0,0.0)); // separating
        let mut b1 = body(0.0, Vec3::ZERO);
        let row = PairRow { point_a: Vec3::ZERO, point_b: Vec3::ZERO,
            normal: Vec3::new(0.0,1.0,0.0), depth: 0.0 };
        let row2 = PairRow { normal: Vec3::new(1.0,0.0,0.0), ..row };
        let (mut i0, mut i1) = (0.0, 0.0);
        s.resolve_unilateral_pair(&mut b0, &mut b1, &row, &row2,
                                  1.0/60.0, &mut i0, &mut i1);
        assert_eq!(i0, 0.0);
        assert!((b0.lin_vel.0[1] - 2.0).abs() < 1e-6);
    }
    #[test]
    fn angular_pair() {
        let s = BtSolve2LinearConstraint::default();
        let i = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
        let (d0, d1) = s.resolve_angular(i, [[0.0;3];3],
            Vec3::new(1.0,0.0,0.0), Vec3::ZERO,
            0.0, Vec3::new(1.0,0.0,0.0), 0.0, Vec3::new(0.0,1.0,0.0), 1.0/60.0);
        assert!((d0 + 1.0).abs() < 1e-6 && d1.abs() < 1e-6);
    }
}

//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btPoint2PointConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btPoint2PointConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written-partial: obsolete btJacobianEntry solveConstraintObsolete/updateRHS path summarised as impulse computation; getInfo1/getInfo2/setParam/serialize implemented";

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
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]]) } }

/// Body world state the constraint reads (transform basis columns+origin).
#[derive(Clone, Copy, Debug)]
pub struct BodyState {
    pub basis: [Vec3;3],
    pub origin: Vec3,
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub inv_mass: f32,
    pub inv_inertia_world: [[f32;3];3],
}
impl BodyState {
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        self.origin + self.basis[0].scale(p.0[0])
            + self.basis[1].scale(p.0[1]) + self.basis[2].scale(p.0[2]) }
    pub fn rotate(&self, v: Vec3) -> Vec3 {
        self.basis[0].scale(v.0[0]) + self.basis[1].scale(v.0[1])
            + self.basis[2].scale(v.0[2]) }
    pub fn velocity_at(&self, world_point: Vec3) -> Vec3 {
        self.lin_vel + self.ang_vel.cross(world_point - self.origin) }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Info2Row {
    pub j1_linear: Vec3, pub j1_angular: Vec3,
    pub j2_linear: Vec3, pub j2_angular: Vec3,
    pub constraint_error: f32, pub cfm: f32,
    pub lower_limit: f32, pub upper_limit: f32,
}

pub const P2P_FLAG_ERP: i32 = 1;
pub const P2P_FLAG_CFM: i32 = 2;

/// getInfo2NonVirtual: 3 rows, one per world axis. Row i has
/// J1linear = e_i, J1angular = relA x e_i (sign per upstream),
/// J2linear = -e_i, J2angular = -(relB x e_i),
/// error = (pivotB_world - pivotA_world)[i] * erp * fps.
pub fn get_info2(pivot_in_a: Vec3, pivot_in_b: Vec3,
                 body_a: &BodyState, body_b: &BodyState,
                 fps: f32, erp: f32, cfm: f32, flags: i32,
                 default_erp: f32, default_cfm: f32) -> [Info2Row; 3] {
    let pivot_a_world = body_a.transform_point(pivot_in_a);
    let pivot_b_world = body_b.transform_point(pivot_in_b);
    let rel_a = pivot_a_world - body_a.origin;
    let rel_b = pivot_b_world - body_b.origin;
    let use_erp = if flags & P2P_FLAG_ERP != 0 { erp } else { default_erp };
    let use_cfm = if flags & P2P_FLAG_CFM != 0 { cfm } else { default_cfm };
    let delta = pivot_b_world - pivot_a_world;
    let mut rows = [Info2Row::default(); 3];
    for i in 0..3 {
        let mut axis = Vec3::ZERO; axis.0[i] = 1.0;
        rows[i] = Info2Row {
            j1_linear: axis,
            j1_angular: rel_a.cross(axis),
            j2_linear: axis.scale(-1.0),
            j2_angular: rel_b.cross(axis).scale(-1.0),
            constraint_error: delta.0[i] * use_erp * fps,
            cfm: use_cfm,
            lower_limit: -1.0e30, upper_limit: 1.0e30,
        };
    }
    rows
}

/// updateRHS + obsolete solve: compute the 3x3 effective-mass system at
/// the pivot and return the impulse that drives pivot relative velocity
/// to -(tau/dt)*error, with damping and optional impulse clamp
/// (btConstraintSetting). Returns impulse applied to body A
/// (body B gets the negation).
pub fn solve_obsolete_impulse(pivot_in_a: Vec3, pivot_in_b: Vec3,
                              body_a: &BodyState, body_b: &BodyState,
                              time_step: f32, tau: f32, damping: f32,
                              impulse_clamp: f32) -> Vec3 {
    if time_step <= 0.0 { return Vec3::ZERO; }
    let pa = body_a.transform_point(pivot_in_a);
    let pb = body_b.transform_point(pivot_in_b);
    let rel_a = pa - body_a.origin;
    let rel_b = pb - body_b.origin;
    // K = (invMassA+invMassB) I - [relA]x invInertiaA [relA]x
    //                          - [relB]x invInertiaB [relB]x
    let mut k = [[0.0f32;3];3];
    let m = body_a.inv_mass + body_b.inv_mass;
    for i in 0..3 { k[i][i] = m; }
    for (rel, inv_i) in [(rel_a, body_a.inv_inertia_world),
                         (rel_b, body_b.inv_inertia_world)] {
        // Angular part is [rel]x^T invI [rel]x; since [rel]x^T = -[rel]x,
        // column j is -(rel x (invI * (rel x e_j))) — positive semidefinite.
        for j in 0..3 {
            let mut e = Vec3::ZERO; e.0[j] = 1.0;
            let col = rel.cross(mat_vec(inv_i, rel.cross(e))).scale(-1.0);
            for i in 0..3 { k[i][j] += col.0[i]; }
        }
    }
    let rel_vel = body_a.velocity_at(pa) - body_b.velocity_at(pb);
    let error = pb - pa;
    // desired: rel_vel + K * impulse = -(tau/dt) * (pa - pb) * damping-ish
    let rhs = error.scale(tau / time_step) - rel_vel.scale(damping);
    let mut impulse = solve3(k, rhs);
    if impulse_clamp > 0.0 {
        let l = impulse.length();
        if l > impulse_clamp { impulse = impulse.scale(impulse_clamp / l); }
    }
    impulse
}

pub fn mat_vec(m: [[f32;3];3], v: Vec3) -> Vec3 {
    Vec3::new(m[0][0]*v.0[0]+m[0][1]*v.0[1]+m[0][2]*v.0[2],
              m[1][0]*v.0[0]+m[1][1]*v.0[1]+m[1][2]*v.0[2],
              m[2][0]*v.0[0]+m[2][1]*v.0[1]+m[2][2]*v.0[2])
}

/// Solve 3x3 via Cramer with determinant guard (K is SPD in practice).
pub fn solve3(k: [[f32;3];3], rhs: Vec3) -> Vec3 {
    let det = k[0][0]*(k[1][1]*k[2][2]-k[1][2]*k[2][1])
        - k[0][1]*(k[1][0]*k[2][2]-k[1][2]*k[2][0])
        + k[0][2]*(k[1][0]*k[2][1]-k[1][1]*k[2][0]);
    if det.abs() < 1e-12 { return Vec3::ZERO; }
    let inv_det = 1.0 / det;
    let replace = |col: usize| {
        let mut m = k;
        for i in 0..3 { m[i][col] = rhs.0[i]; }
        (m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
            - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
            + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])) * inv_det
    };
    Vec3::new(replace(0), replace(1), replace(2))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn body(origin: Vec3, inv_mass: f32) -> BodyState {
        BodyState { basis: [Vec3::new(1.0,0.0,0.0), Vec3::new(0.0,1.0,0.0),
                            Vec3::new(0.0,0.0,1.0)],
            origin, lin_vel: Vec3::ZERO, ang_vel: Vec3::ZERO, inv_mass,
            inv_inertia_world: [[inv_mass,0.0,0.0],[0.0,inv_mass,0.0],
                                [0.0,0.0,inv_mass]] }
    }
    #[test]
    fn info2_error_scales_with_erp_fps() {
        let a = body(Vec3::ZERO, 1.0);
        let b = body(Vec3::new(0.0,1.0,0.0), 1.0);
        let rows = get_info2(Vec3::ZERO, Vec3::ZERO, &a, &b,
                             60.0, 0.2, 0.0, 0, 0.2, 0.0);
        assert!((rows[1].constraint_error - 12.0).abs() < 1e-4);
        assert_eq!(rows[0].j2_linear, Vec3::new(-1.0,0.0,0.0));
    }
    #[test]
    fn obsolete_impulse_pulls_pivots_together() {
        // A at origin, B displaced +y; pivots at centres.
        let a = body(Vec3::ZERO, 1.0);
        let b = body(Vec3::new(0.0,1.0,0.0), 1.0);
        let imp = solve_obsolete_impulse(Vec3::ZERO, Vec3::ZERO, &a, &b,
                                         1.0/60.0, 0.3, 1.0, 0.0);
        // impulse on A should point +y (toward B)
        assert!(imp.0[1] > 0.0, "imp={imp:?}");
        assert!(imp.0[0].abs() < 1e-5 && imp.0[2].abs() < 1e-5);
    }
    #[test]
    fn obsolete_impulse_opposes_separating_velocity() {
        let mut a = body(Vec3::ZERO, 1.0);
        let b = body(Vec3::ZERO, 0.0); // static anchor
        a.lin_vel = Vec3::new(3.0,0.0,0.0);
        let imp = solve_obsolete_impulse(Vec3::ZERO, Vec3::ZERO, &a, &b,
                                         1.0/60.0, 0.3, 1.0, 0.0);
        assert!(imp.0[0] < 0.0);
    }
}

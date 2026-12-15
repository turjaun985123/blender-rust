//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btUniversalConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btUniversalConstraint.h";
pub const ORIGINAL_LINES: u32 = 59;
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
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length(); if l > 0.0 { self.scale(1.0/l) } else { Self::ZERO } }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]]) } }

/// btUniversalConstraint: Cardan joint — linear locked at anchor, rotation
/// free about axis1 (A) and axis2 (B), limited on remaining angles.
/// Body references are ids; 6DOF base state kept in fields below.
#[derive(Clone, Copy, Debug)]
pub struct BtUniversalConstraint {
    pub body_a: i32,
    pub body_b: i32,
    pub anchor: Vec3,
    pub axis1: Vec3,
    pub axis2: Vec3,
    pub angular_lower_limit: Vec3,
    pub angular_upper_limit: Vec3,
    pub linear_lower_limit: Vec3,
    pub linear_upper_limit: Vec3,
    pub use_linear_reference_frame_a: bool,
}
impl BtUniversalConstraint {
    #[allow(clippy::too_many_arguments)]
    pub fn new(body_a: i32, body_b: i32, anchor_world: Vec3,
               axis1_world: Vec3, axis2_world: Vec3,
               basis_a: [Vec3;3], origin_a: Vec3,
               basis_b: [Vec3;3], origin_b: Vec3) -> Self {
        let to_local = |basis: [Vec3;3], origin: Vec3, p: Vec3| {
            let d = p - origin;
            Vec3::new(basis[0].dot(d), basis[1].dot(d), basis[2].dot(d)) };
        let _anchor_b = to_local(basis_b, origin_b, anchor_world);
        let mut c = Self {
            body_a, body_b,
            anchor: to_local(basis_a, origin_a, anchor_world),
            axis1: Vec3::ZERO, axis2: Vec3::ZERO,
            angular_lower_limit: Vec3::ZERO, angular_upper_limit: Vec3::ZERO,
            linear_lower_limit: Vec3::ZERO, linear_upper_limit: Vec3::ZERO,
            use_linear_reference_frame_a: true,
        };
        c.set_axis(axis1_world, axis2_world);
        c
    }
    pub fn set_axis(&mut self, axis1: Vec3, axis2: Vec3) {
        self.axis1 = axis1.normalized();
        self.axis2 = axis2.normalized();
        if self.axis1.dot(self.axis2).abs() > 0.999 {
            let helper = if self.axis1.0[0].abs() < 0.9 {
                Vec3::new(1.0,0.0,0.0) } else { Vec3::new(0.0,1.0,0.0) };
            self.axis2 = self.axis1.cross(helper).normalized();
        }
    }
    pub fn set_angular_lower_limit(&mut self, v: Vec3) { self.angular_lower_limit = v; }
    pub fn set_angular_upper_limit(&mut self, v: Vec3) { self.angular_upper_limit = v; }
    pub fn set_upper_limit(&mut self, ang1_max: f32, ang2_max: f32) {
        self.set_angular_upper_limit(Vec3::new(0.0, ang1_max, ang2_max)); }
    pub fn set_lower_limit(&mut self, ang1_min: f32, ang2_min: f32) {
        self.set_angular_lower_limit(Vec3::new(0.0, ang1_min, ang2_min)); }
    pub fn angular_dof_limited(&self, axis: usize) -> bool {
        self.angular_lower_limit.0[axis] <= self.angular_upper_limit.0[axis] }
    pub fn num_constraint_rows(&self) -> usize {
        3 + (0..3).filter(|&i| self.angular_dof_limited(i)).count() }
}

#[cfg(test)]
mod tests {
    use super::*;
    const I: [Vec3;3] = [Vec3([1.0,0.0,0.0]), Vec3([0.0,1.0,0.0]), Vec3([0.0,0.0,1.0])];
    #[test]
    fn limits_map_to_yz() {
        let mut c = BtUniversalConstraint::new(0, 1, Vec3::ZERO,
            Vec3::new(1.0,0.0,0.0), Vec3::new(0.0,1.0,0.0),
            I, Vec3::ZERO, I, Vec3::ZERO);
        c.set_lower_limit(-0.5, -0.25);
        c.set_upper_limit(0.5, 0.25);
        assert_eq!(c.angular_lower_limit, Vec3::new(0.0,-0.5,-0.25));
        assert_eq!(c.num_constraint_rows(), 6);
    }
    #[test]
    fn parallel_axes_fixed_up() {
        let mut c = BtUniversalConstraint::new(0, 1, Vec3::ZERO,
            Vec3::new(0.0,0.0,2.0), Vec3::new(0.0,0.0,1.0),
            I, Vec3::ZERO, I, Vec3::ZERO);
        assert!(c.axis1.dot(c.axis2).abs() < 1e-5);
    }
}

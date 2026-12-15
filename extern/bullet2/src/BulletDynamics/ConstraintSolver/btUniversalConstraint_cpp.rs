//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btUniversalConstraint.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btUniversalConstraint.cpp";
pub const ORIGINAL_LINES: u32 = 80;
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

/// Frame (basis columns + origin) as btTransform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub basis: [Vec3;3], pub origin: Vec3 }
impl Frame {
    pub fn identity() -> Self {
        Self { basis: [Vec3::new(1.0,0.0,0.0), Vec3::new(0.0,1.0,0.0),
                       Vec3::new(0.0,0.0,1.0)], origin: Vec3::ZERO } }
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        self.origin + self.basis[0].scale(p.0[0])
            + self.basis[1].scale(p.0[1]) + self.basis[2].scale(p.0[2]) }
    pub fn inverse_transform_point(&self, p: Vec3) -> Vec3 {
        let d = p - self.origin;
        Vec3::new(self.basis[0].dot(d), self.basis[1].dot(d), self.basis[2].dot(d)) }
    pub fn rotate(&self, v: Vec3) -> Vec3 {
        self.basis[0].scale(v.0[0]) + self.basis[1].scale(v.0[1])
            + self.basis[2].scale(v.0[2]) }
    pub fn inverse_rotate(&self, v: Vec3) -> Vec3 {
        Vec3::new(self.basis[0].dot(v), self.basis[1].dot(v), self.basis[2].dot(v)) }
}

/// Build an orthonormal basis with `axis` as the given column index,
/// completing the frame the way btUniversalConstraint::setAxis does via
/// the 6DOF frame construction.
pub fn basis_with_axis(axis: Vec3, column: usize) -> [Vec3;3] {
    let a = axis.normalized();
    let helper = if a.0[0].abs() < 0.9 { Vec3::new(1.0,0.0,0.0) }
                 else { Vec3::new(0.0,1.0,0.0) };
    let b = a.cross(helper).normalized();
    let c = a.cross(b).normalized();
    // columns: place a at `column`, b/c fill the rest right-handedly
    match column {
        0 => [a, c, b.scale(-1.0)],
        1 => [b, a, c],
        _ => [c, b.scale(-1.0), a],
    }
}

/// Result of the universal-joint constructor: local frames in A and B.
#[derive(Clone, Copy, Debug)]
pub struct UniversalFrames {
    pub frame_in_a: Frame,
    pub frame_in_b: Frame,
    pub anchor: Vec3,
    pub axis1: Vec3,
    pub axis2: Vec3,
}

/// Constructor logic: anchor/axes in world space, converted into each
/// body's local space; linear limits locked at zero, angular limits
/// default to +/-PI/2 on the two free axes via caller afterwards.
pub fn construct_universal(anchor_world: Vec3, axis1_world: Vec3, axis2_world: Vec3,
                           body_a_world: &Frame, body_b_world: &Frame)
    -> UniversalFrames {
    let axis1 = axis1_world.normalized();
    let mut axis2 = axis2_world.normalized();
    if axis1.dot(axis2).abs() > 0.999 {
        axis2 = basis_with_axis(axis1, 0)[1];
    }
    // World frames at the anchor: A frame has axis1 as x, B frame axis2 as y
    // (6DOF convention for universal: rotation about x in A, y in B free).
    let world_a = Frame { basis: basis_with_axis(axis1, 0), origin: anchor_world };
    let world_b = Frame { basis: basis_with_axis(axis2, 1), origin: anchor_world };
    let to_local = |body: &Frame, world: &Frame| Frame {
        basis: [body.inverse_rotate(world.basis[0]),
                body.inverse_rotate(world.basis[1]),
                body.inverse_rotate(world.basis[2])],
        origin: body.inverse_transform_point(world.origin),
    };
    UniversalFrames {
        frame_in_a: to_local(body_a_world, &world_a),
        frame_in_b: to_local(body_b_world, &world_b),
        anchor: anchor_world, axis1, axis2,
    }
}

/// getAngle(axis) support: current joint angles from the relative frame
/// rotation, decomposed as the 6DOF constraint does (XYZ euler of
/// frameB^-1 * frameA in world). Returns angles for axes 0,1,2;
/// upstream getAngle1() = getAngle(2), getAngle2() = getAngle(1).
pub fn joint_angles(frame_a_world: &Frame, frame_b_world: &Frame) -> Vec3 {
    // Relative basis R = B^T * A (columns)
    let rel = [frame_b_world.inverse_rotate(frame_a_world.basis[0]),
               frame_b_world.inverse_rotate(frame_a_world.basis[1]),
               frame_b_world.inverse_rotate(frame_a_world.basis[2])];
    // R as rows for euler extraction: r[row][col] = rel[col].0[row]
    let r = |row: usize, col: usize| rel[col].0[row];
    let sy = (-r(2,0)).clamp(-1.0, 1.0);
    let y = sy.asin();
    let (x, z) = if y.cos().abs() > 1e-6 {
        (r(2,1).atan2(r(2,2)), r(1,0).atan2(r(0,0)))
    } else {
        ((-r(1,2)).atan2(r(1,1)), 0.0)
    };
    Vec3::new(x, y, z)
}
pub fn angle1(frame_a_world: &Frame, frame_b_world: &Frame) -> f32 {
    joint_angles(frame_a_world, frame_b_world).0[2] }
pub fn angle2(frame_a_world: &Frame, frame_b_world: &Frame) -> f32 {
    joint_angles(frame_a_world, frame_b_world).0[1] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn construct_identity_bodies() {
        let f = construct_universal(Vec3::new(1.0,2.0,3.0),
            Vec3::new(1.0,0.0,0.0), Vec3::new(0.0,1.0,0.0),
            &Frame::identity(), &Frame::identity());
        assert_eq!(f.frame_in_a.origin, Vec3::new(1.0,2.0,3.0));
        assert_eq!(f.frame_in_a.basis[0], Vec3::new(1.0,0.0,0.0));
        // orthonormal
        assert!(f.frame_in_b.basis[0].dot(f.frame_in_b.basis[1]).abs() < 1e-6);
        assert!((f.frame_in_b.basis[1].length() - 1.0).abs() < 1e-6);
    }
    #[test]
    fn angles_zero_when_aligned() {
        let a = Frame::identity();
        let ang = joint_angles(&a, &a);
        assert!(ang.length() < 1e-6);
    }
    #[test]
    fn angle_about_z() {
        let th = 0.5f32;
        let a = Frame { basis: [Vec3::new(th.cos(), th.sin(), 0.0),
                                Vec3::new(-th.sin(), th.cos(), 0.0),
                                Vec3::new(0.0,0.0,1.0)], origin: Vec3::ZERO };
        assert!((angle1(&a, &Frame::identity()) - th).abs() < 1e-5);
    }
}

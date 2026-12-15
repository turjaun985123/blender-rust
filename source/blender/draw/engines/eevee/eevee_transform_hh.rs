//! Compact affine transform (3x4) and its conversions, CPU mirror.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_transform.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 117;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

/// Row-major 4x4 matrix stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [[f32; 4]; 4]);
impl Mat4 {
    pub const IDENTITY: Self = Self([
        [1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]);
    pub fn translation(t: Vec3) -> Self {
        let mut m = Self::IDENTITY;
        m.0[0][3] = t.x; m.0[1][3] = t.y; m.0[2][3] = t.z;
        m
    }
    pub fn scaling(s: Vec3) -> Self {
        Self([[s.x,0.0,0.0,0.0],[0.0,s.y,0.0,0.0],[0.0,0.0,s.z,0.0],[0.0,0.0,0.0,1.0]])
    }
    pub fn mul(self, o: Self) -> Self {
        let mut r = [[0.0f32; 4]; 4];
        for i in 0..4 { for j in 0..4 {
            r[i][j] = (0..4).map(|k| self.0[i][k] * o.0[k][j]).sum();
        } }
        Self(r)
    }
    pub fn transform_point(self, p: Vec3) -> Vec3 {
        Vec3::new(
            self.0[0][0]*p.x + self.0[0][1]*p.y + self.0[0][2]*p.z + self.0[0][3],
            self.0[1][0]*p.x + self.0[1][1]*p.y + self.0[1][2]*p.z + self.0[1][3],
            self.0[2][0]*p.x + self.0[2][1]*p.y + self.0[2][2]*p.z + self.0[2][3])
    }
}

/// Affine transform stored as three rows of four: the bottom row of a
/// rigid/affine matrix is constant, so storing it wastes bandwidth in
/// the per-object buffer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform(pub [[f32; 4]; 3]);
impl Default for Transform {
    fn default() -> Self { Self::IDENTITY }
}
impl Transform {
    pub const IDENTITY: Self = Self([
        [1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]]);
    pub fn from_translation(t: Vec3) -> Self {
        Self([[1.0,0.0,0.0,t.x],[0.0,1.0,0.0,t.y],[0.0,0.0,1.0,t.z]])
    }
    pub fn translation(&self) -> Vec3 {
        Vec3::new(self.0[0][3], self.0[1][3], self.0[2][3])
    }
    /// Basis columns: images of the unit axes (carry scale/rotation).
    pub fn basis(&self, axis: usize) -> Vec3 {
        Vec3::new(self.0[0][axis], self.0[1][axis], self.0[2][axis])
    }
    pub fn scale(&self) -> Vec3 {
        Vec3::new(self.basis(0).length(), self.basis(1).length(), self.basis(2).length())
    }
    /// Determinant of the 3x3 part; negative means mirrored geometry,
    /// which flips triangle winding and normal orientation.
    pub fn determinant(&self) -> f32 {
        self.basis(0).dot(self.basis(1).cross(self.basis(2)))
    }
    pub fn is_mirrored(&self) -> bool { self.determinant() < 0.0 }
    /// Inverse via adjugate; None for (near-)singular transforms.
    pub fn inverse(&self) -> Option<Self> {
        let (a, b, c) = (self.basis(0), self.basis(1), self.basis(2));
        let det = a.dot(b.cross(c));
        if det.abs() < 1e-12 { return None; }
        let inv_det = 1.0 / det;
        let rows = [
            b.cross(c) * inv_det,
            c.cross(a) * inv_det,
            a.cross(b) * inv_det,
        ];
        let t = self.translation();
        Some(Self([
            [rows[0].x, rows[0].y, rows[0].z, -rows[0].dot(t)],
            [rows[1].x, rows[1].y, rows[1].z, -rows[1].dot(t)],
            [rows[2].x, rows[2].y, rows[2].z, -rows[2].dot(t)],
        ]))
    }
}

pub fn transform_to_matrix(t: &Transform) -> Mat4 {
    Mat4([t.0[0], t.0[1], t.0[2], [0.0, 0.0, 0.0, 1.0]])
}
pub fn transform_from_matrix(m: &Mat4) -> Transform {
    Transform([m.0[0], m.0[1], m.0[2]])
}
pub fn transform_equal(a: &Transform, b: &Transform) -> bool {
    a.0.iter().zip(b.0.iter()).all(|(ra, rb)| ra == rb)
}
pub fn transform_point(t: &Transform, p: Vec3) -> Vec3 {
    Vec3::new(
        t.0[0][0]*p.x + t.0[0][1]*p.y + t.0[0][2]*p.z + t.0[0][3],
        t.0[1][0]*p.x + t.0[1][1]*p.y + t.0[1][2]*p.z + t.0[1][3],
        t.0[2][0]*p.x + t.0[2][1]*p.y + t.0[2][2]*p.z + t.0[2][3])
}
/// Directions ignore translation.
pub fn transform_direction(t: &Transform, d: Vec3) -> Vec3 {
    Vec3::new(
        t.0[0][0]*d.x + t.0[0][1]*d.y + t.0[0][2]*d.z,
        t.0[1][0]*d.x + t.0[1][1]*d.y + t.0[1][2]*d.z,
        t.0[2][0]*d.x + t.0[2][1]*d.y + t.0[2][2]*d.z)
}
/// Normals transform by the inverse-transpose; for the common case
/// the transposed basis rows give the correct direction up to scale.
pub fn transform_direction_transposed(t: &Transform, d: Vec3) -> Vec3 {
    Vec3::new(
        t.0[0][0]*d.x + t.0[1][0]*d.y + t.0[2][0]*d.z,
        t.0[0][1]*d.x + t.0[1][1]*d.y + t.0[2][1]*d.z,
        t.0[0][2]*d.x + t.0[1][2]*d.y + t.0[2][2]*d.z)
}
pub fn transform_point_inversed(t: &Transform, p: Vec3) -> Option<Vec3> {
    t.inverse().map(|inv| transform_point(&inv, p))
}
/// Compose: apply `b` first, then `a`.
pub fn transform_compose(a: &Transform, b: &Transform) -> Transform {
    transform_from_matrix(&transform_to_matrix(a).mul(transform_to_matrix(b)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_matrix() {
        let t = Transform::from_translation(Vec3::new(1.0, 2.0, 3.0));
        assert!(transform_equal(&t, &transform_from_matrix(&transform_to_matrix(&t))));
        assert_eq!(transform_point(&t, Vec3::ZERO), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(transform_direction(&t, Vec3::new(1.0, 0.0, 0.0)), Vec3::new(1.0, 0.0, 0.0));
    }
    #[test]
    fn inverse_undoes_point() {
        let t = transform_compose(
            &Transform::from_translation(Vec3::new(4.0, -1.0, 2.0)),
            &transform_from_matrix(&Mat4::scaling(Vec3::new(2.0, 3.0, 4.0))));
        let p = Vec3::new(1.0, 1.0, 1.0);
        let back = transform_point_inversed(&t, transform_point(&t, p)).unwrap();
        assert!((back - p).length() < 1e-5);
        assert!(!t.is_mirrored());
    }
    #[test]
    fn singular_has_no_inverse() {
        let t = transform_from_matrix(&Mat4::scaling(Vec3::ZERO));
        assert!(t.inverse().is_none());
    }
}

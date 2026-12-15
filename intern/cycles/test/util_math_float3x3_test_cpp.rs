//! Rust port of upstream Blender file `intern/cycles/test/util_math_float3x3_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_math_float3x3_test.cpp";
pub const ORIGINAL_LINES: u32 = 319;
pub const STATUS: &str = "written";

//! float3x3 operations (util/math_float3x3.h) and packed variant.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    fn dot(self, o: Float3) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3x3 { pub x: Float3, pub y: Float3, pub z: Float3 }
pub fn make_float3x3(x: Float3, y: Float3, z: Float3) -> Float3x3 { Float3x3 { x, y, z } }
pub fn identity_float3x3() -> Float3x3 {
    make_float3x3(Float3::new(1.0,0.0,0.0), Float3::new(0.0,1.0,0.0), Float3::new(0.0,0.0,1.0))
}
pub fn zero_float3x3() -> Float3x3 { Float3x3::default() }
impl Float3x3 {
    pub fn rows(&self) -> [Float3; 3] { [self.x, self.y, self.z] }
    pub fn scale(self, s: f32) -> Self {
        let m = |v: Float3| Float3::new(v.x*s, v.y*s, v.z*s);
        make_float3x3(m(self.x), m(self.y), m(self.z))
    }
}
impl std::ops::Mul<f32> for Float3x3 {
    type Output = Self;
    fn mul(self, s: f32) -> Self { self.scale(s) }
}
impl std::ops::Div<f32> for Float3x3 {
    type Output = Self;
    fn div(self, s: f32) -> Self { self.scale(1.0 / s) }
}
impl std::ops::Mul<Float3> for Float3x3 {
    type Output = Float3;
    fn mul(self, v: Float3) -> Float3 {
        Float3::new(self.x.dot(v), self.y.dot(v), self.z.dot(v))
    }
}
impl std::ops::Mul<Float3x3> for Float3x3 {
    type Output = Self;
    fn mul(self, o: Float3x3) -> Self {
        let col = |j: usize| match j {
            0 => Float3::new(o.x.x, o.y.x, o.z.x),
            1 => Float3::new(o.x.y, o.y.y, o.z.y),
            _ => Float3::new(o.x.z, o.y.z, o.z.z),
        };
        let row = |r: Float3| Float3::new(r.dot(col(0)), r.dot(col(1)), r.dot(col(2)));
        make_float3x3(row(self.x), row(self.y), row(self.z))
    }
}
pub fn float3x3_scale(s: Float3) -> Float3x3 {
    make_float3x3(Float3::new(s.x,0.0,0.0), Float3::new(0.0,s.y,0.0), Float3::new(0.0,0.0,s.z))
}
pub fn transposed(m: Float3x3) -> Float3x3 {
    make_float3x3(Float3::new(m.x.x,m.y.x,m.z.x),
                  Float3::new(m.x.y,m.y.y,m.z.y),
                  Float3::new(m.x.z,m.y.z,m.z.z))
}
pub fn determinant(m: Float3x3) -> f32 {
    m.x.x*(m.y.y*m.z.z - m.y.z*m.z.y)
        - m.x.y*(m.y.x*m.z.z - m.y.z*m.z.x)
        + m.x.z*(m.y.x*m.z.y - m.y.y*m.z.x)
}
pub fn adjoint(m: Float3x3) -> Float3x3 {
    // Transpose of cofactor matrix.
    let c = |a: f32, b: f32, d: f32, e: f32| a*e - b*d;
    make_float3x3(
        Float3::new(c(m.y.y,m.y.z,m.z.y,m.z.z), -c(m.x.y,m.x.z,m.z.y,m.z.z), c(m.x.y,m.x.z,m.y.y,m.y.z)),
        Float3::new(-c(m.y.x,m.y.z,m.z.x,m.z.z), c(m.x.x,m.x.z,m.z.x,m.z.z), -c(m.x.x,m.x.z,m.y.x,m.y.z)),
        Float3::new(c(m.y.x,m.y.y,m.z.x,m.z.y), -c(m.x.x,m.x.y,m.z.x,m.z.y), c(m.x.x,m.x.y,m.y.x,m.y.y)))
}
pub fn inverted(m: Float3x3) -> Float3x3 { adjoint(m).scale(1.0 / determinant(m)) }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quaternion { pub w: f32, pub x: f32, pub y: f32, pub z: f32 }
pub fn make_quaternion(w: f32, x: f32, y: f32, z: f32) -> Quaternion { Quaternion { w, x, y, z } }
pub fn quaternion_to_scaled_rotation(q: Quaternion) -> Float3x3 {
    let (w, x, y, z) = (q.w, q.x, q.y, q.z);
    make_float3x3(
        Float3::new(w*w+x*x-y*y-z*z, 2.0*(x*y-w*z), 2.0*(x*z+w*y)),
        Float3::new(2.0*(x*y+w*z), w*w-x*x+y*y-z*z, 2.0*(y*z-w*x)),
        Float3::new(2.0*(x*z-w*y), 2.0*(y*z+w*x), w*w-x*x-y*y+z*z))
}
pub fn quaternion_to_rotation(q: Quaternion) -> Float3x3 {
    let len2 = q.w*q.w + q.x*q.x + q.y*q.y + q.z*q.z;
    quaternion_to_scaled_rotation(q).scale(1.0 / len2)
}
/// transform_euler + transform_to_quat stand-ins for the round-trip case:
/// euler XYZ rotation matrix, then matrix-to-quaternion.
pub fn transform_euler(e: Float3) -> Float3x3 {
    let (cx, sx) = (e.x.cos(), e.x.sin());
    let (cy, sy) = (e.y.cos(), e.y.sin());
    let (cz, sz) = (e.z.cos(), e.z.sin());
    let rx = make_float3x3(Float3::new(1.0,0.0,0.0), Float3::new(0.0,cx,-sx), Float3::new(0.0,sx,cx));
    let ry = make_float3x3(Float3::new(cy,0.0,sy), Float3::new(0.0,1.0,0.0), Float3::new(-sy,0.0,cy));
    let rz = make_float3x3(Float3::new(cz,-sz,0.0), Float3::new(sz,cz,0.0), Float3::new(0.0,0.0,1.0));
    rz * ry * rx
}
pub fn transform_to_quat(m: Float3x3) -> Quaternion {
    let trace = m.x.x + m.y.y + m.z.z;
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        Quaternion { w: 0.25 * s, x: (m.z.y - m.y.z) / s,
                     y: (m.x.z - m.z.x) / s, z: (m.y.x - m.x.y) / s }
    } else if m.x.x > m.y.y && m.x.x > m.z.z {
        let s = (1.0 + m.x.x - m.y.y - m.z.z).sqrt() * 2.0;
        Quaternion { w: (m.z.y - m.y.z) / s, x: 0.25 * s,
                     y: (m.x.y + m.y.x) / s, z: (m.x.z + m.z.x) / s }
    } else if m.y.y > m.z.z {
        let s = (1.0 + m.y.y - m.x.x - m.z.z).sqrt() * 2.0;
        Quaternion { w: (m.x.z - m.z.x) / s, x: (m.x.y + m.y.x) / s,
                     y: 0.25 * s, z: (m.y.z + m.z.y) / s }
    } else {
        let s = (1.0 + m.z.z - m.x.x - m.y.y).sqrt() * 2.0;
        Quaternion { w: (m.y.x - m.x.y) / s, x: (m.x.z + m.z.x) / s,
                     y: (m.y.z + m.z.y) / s, z: 0.25 * s }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackedFloat3x3 { pub x: Float3, pub y: Float3, pub z: Float3 }
impl From<Float3x3> for PackedFloat3x3 {
    fn from(m: Float3x3) -> Self { Self { x: m.x, y: m.y, z: m.z } }
}
impl From<PackedFloat3x3> for Float3x3 {
    fn from(p: PackedFloat3x3) -> Self { make_float3x3(p.x, p.y, p.z) }
}
pub fn is_near_float3(a: Float3, b: Float3, eps: f32) -> bool {
    (a.x-b.x).abs() <= eps && (a.y-b.y).abs() <= eps && (a.z-b.z).abs() <= eps
}
pub fn is_near_float3x3(a: Float3x3, b: Float3x3, eps: f32) -> bool {
    a.rows().iter().zip(b.rows()).all(|(x, y)| is_near_float3(*x, y, eps))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn f3(x: f32, y: f32, z: f32) -> Float3 { Float3::new(x, y, z) }
    fn sample() -> Float3x3 {
        make_float3x3(f3(0.1,0.2,0.3), f3(1.1,1.2,1.3), f3(2.1,2.2,2.3))
    }
    #[test] fn matcher() {
        assert!(is_near_float3x3(identity_float3x3(), identity_float3x3(), 1e-6));
        assert!(!is_near_float3x3(zero_float3x3(), identity_float3x3(), 1e-6));
    }
    #[test] fn scalar_multiply_divide() {
        let want = make_float3x3(f3(0.32,0.64,0.96), f3(3.52,3.84,4.16), f3(6.72,7.04,7.36));
        assert!(is_near_float3x3(sample().scale(3.2), want, 1e-6));
        assert!(is_near_float3x3(sample() * 3.2, want, 1e-6));
        let want_div = make_float3x3(f3(0.03125,0.0625,0.09375),
                                     f3(0.34375,0.375,0.40625), f3(0.65625,0.6875,0.71875));
        assert!(is_near_float3x3(sample() / 3.2, want_div, 1e-6));
    }
    #[test] fn matrix_multiply() {
        let b = make_float3x3(f3(3.1,3.2,3.3), f3(4.1,4.2,4.3), f3(5.1,5.2,5.3));
        let want = make_float3x3(f3(2.66,2.72,2.78), f3(14.96,15.32,15.68), f3(27.26,27.92,28.58));
        assert!(is_near_float3x3(sample() * b, want, 1e-5));
        assert!(is_near_float3(sample() * f3(3.1,3.2,3.3), f3(1.94,11.54,21.14), 1e-6));
    }
    #[test] fn scale_transpose_det_adjoint_inverse() {
        assert!(is_near_float3x3(float3x3_scale(f3(0.1,1.2,2.3)),
            make_float3x3(f3(0.1,0.0,0.0), f3(0.0,1.2,0.0), f3(0.0,0.0,2.3)), 1e-6));
        assert!(is_near_float3x3(
            transposed(make_float3x3(f3(0.0,0.1,0.2), f3(1.0,1.1,1.2), f3(2.0,2.1,2.2))),
            make_float3x3(f3(0.0,1.0,2.0), f3(0.1,1.1,2.1), f3(0.2,1.2,2.2)), 1e-6));
        let m = make_float3x3(f3(0.1,0.2,0.3), f3(1.3,1.2,1.1), f3(2.2,2.1,2.3));
        assert!((determinant(m) + 0.042).abs() <= 1e-6);
        assert!(is_near_float3x3(
            adjoint(make_float3x3(f3(-3.0,2.0,-5.0), f3(-1.0,0.0,-2.0), f3(3.0,-4.0,1.0))),
            make_float3x3(f3(-8.0,18.0,-4.0), f3(-5.0,12.0,-1.0), f3(4.0,-6.0,2.0)), 1e-6));
        assert!(is_near_float3x3(inverted(m),
            make_float3x3(f3(-10.71428571,-4.04761905,3.33333333),
                          f3(13.57142857,10.23809524,-6.66666667),
                          f3(-2.14285714,-5.47619048,3.33333333)), 1e-4));
        assert!(is_near_float3x3(m * inverted(m), identity_float3x3(), 1e-5));
        assert!(is_near_float3x3(inverted(m) * m, identity_float3x3(), 1e-5));
    }
    #[test] fn quaternion_rotation() {
        let pi = std::f32::consts::PI;
        assert!(is_near_float3x3(
            quaternion_to_scaled_rotation(make_quaternion(
                2.0 * (pi/4.0).cos(), 0.0, 0.0, 2.0 * (pi/4.0).sin())),
            make_float3x3(f3(0.0,-4.0,0.0), f3(4.0,0.0,0.0), f3(0.0,0.0,4.0)), 1e-6));
        let want = make_float3x3(f3(0.0,-1.0,0.0), f3(1.0,0.0,0.0), f3(0.0,0.0,1.0));
        assert!(is_near_float3x3(quaternion_to_rotation(
            make_quaternion((pi/4.0).cos(), 0.0, 0.0, (pi/4.0).sin())), want, 1e-6));
        assert!(is_near_float3x3(quaternion_to_rotation(
            make_quaternion(2.0*(pi/4.0).cos(), 0.0, 0.0, 2.0*(pi/4.0).sin())), want, 1e-6));
        let tfm = transform_euler(f3(0.1, -0.2, 0.3));
        let q = transform_to_quat(tfm);
        let r = quaternion_to_rotation(q);
        assert!(is_near_float3(r.x, tfm.x, 1e-6));
        assert!(is_near_float3(r.y, tfm.y, 1e-6));
        assert!(is_near_float3(r.z, tfm.z, 1e-6));
    }
    #[test] fn packed() {
        let m = make_float3x3(f3(0.0,0.1,0.2), f3(1.0,1.1,1.2), f3(2.0,2.1,2.2));
        let packed = PackedFloat3x3::from(m);
        assert!((packed.x.y - 0.1).abs() <= 1e-6);
        assert!((packed.y.z - 1.2).abs() <= 1e-6);
        assert!((packed.z.x - 2.0).abs() <= 1e-6);
        assert!(is_near_float3x3(Float3x3::from(packed), m, 1e-6));
        let mut assigned = PackedFloat3x3::from(identity_float3x3());
        assigned = PackedFloat3x3::from(m);
        assert!(is_near_float3x3(Float3x3::from(assigned), m, 1e-6));
    }
}

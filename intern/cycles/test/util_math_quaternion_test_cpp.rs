//! Rust port of upstream Blender file `intern/cycles/test/util_math_quaternion_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_math_quaternion_test.cpp";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written";

//! Quaternion operations (util/math_quaternion.h).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quaternion { pub w: f32, pub x: f32, pub y: f32, pub z: f32 }
pub fn make_quaternion(w: f32, x: f32, y: f32, z: f32) -> Quaternion { Quaternion { w, x, y, z } }
pub fn identity_quaternion() -> Quaternion { make_quaternion(1.0, 0.0, 0.0, 0.0) }
impl std::ops::Neg for Quaternion {
    type Output = Self;
    fn neg(self) -> Self { make_quaternion(-self.w, -self.x, -self.y, -self.z) }
}
impl std::ops::Mul<f32> for Quaternion {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        make_quaternion(self.w*s, self.x*s, self.y*s, self.z*s)
    }
}
impl std::ops::Add for Quaternion {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        make_quaternion(self.w+o.w, self.x+o.x, self.y+o.y, self.z+o.z)
    }
}
impl std::ops::AddAssign for Quaternion {
    fn add_assign(&mut self, o: Self) { *self = *self + o; }
}
impl std::ops::Sub for Quaternion {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        make_quaternion(self.w-o.w, self.x-o.x, self.y-o.y, self.z-o.z)
    }
}
impl std::ops::SubAssign for Quaternion {
    fn sub_assign(&mut self, o: Self) { *self = *self - o; }
}
pub fn dot(a: Quaternion, b: Quaternion) -> f32 {
    a.w*b.w + a.x*b.x + a.y*b.y + a.z*b.z
}
pub fn normalized(q: Quaternion) -> Quaternion {
    let len = dot(q, q).sqrt();
    if len == 0.0 { q } else { q * (1.0 / len) }
}
/// Normalized lerp taking the shortest arc (negates b when dot < 0).
pub fn lerp(a: Quaternion, b: Quaternion, t: f32) -> Quaternion {
    let b = if dot(a, b) < 0.0 { -b } else { b };
    normalized(a * (1.0 - t) + b * t)
}
pub fn is_near_quaternion(a: Quaternion, b: Quaternion, eps: f32) -> bool {
    (a.w-b.w).abs() <= eps && (a.x-b.x).abs() <= eps
        && (a.y-b.y).abs() <= eps && (a.z-b.z).abs() <= eps
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn matcher_and_negate() {
        assert!(is_near_quaternion(identity_quaternion(), identity_quaternion(), 1e-6));
        assert!(!is_near_quaternion(make_quaternion(1.0,2.0,3.0,4.0),
                                    identity_quaternion(), 1e-6));
        assert!(is_near_quaternion(-make_quaternion(1.0,-2.0,3.0,-4.0),
                                   make_quaternion(-1.0,2.0,-3.0,4.0), 1e-6));
    }
    #[test] fn scalar_add_sub_dot() {
        let a = make_quaternion(1.0,-2.0,3.0,-4.0);
        assert!(is_near_quaternion(a * 0.5, make_quaternion(0.5,-1.0,1.5,-2.0), 1e-6));
        let b = make_quaternion(0.1,-0.2,0.3,-0.4);
        assert!(is_near_quaternion(a + b, make_quaternion(1.1,-2.2,3.3,-4.4), 1e-6));
        let mut c = a; c += b;
        assert!(is_near_quaternion(c, make_quaternion(1.1,-2.2,3.3,-4.4), 1e-6));
        assert!(is_near_quaternion(make_quaternion(1.1,-2.2,3.3,-4.4) - b, a, 1e-6));
        let mut d = make_quaternion(1.1,-2.2,3.3,-4.4); d -= b;
        assert!(is_near_quaternion(d, a, 1e-6));
        assert!((dot(a, b) - 3.0).abs() <= 1e-6);
    }
    #[test] fn normalized_and_lerp() {
        assert!(is_near_quaternion(normalized(make_quaternion(1.0,0.0,0.0,0.0)),
                                   make_quaternion(1.0,0.0,0.0,0.0), 1e-6));
        assert!(is_near_quaternion(normalized(make_quaternion(1.2,2.3,3.4,4.5)),
            make_quaternion(0.193297,0.370486,0.547675,0.724864), 1e-5));
        let want = make_quaternion(0.349109,0.549467,0.443217,0.616253);
        assert!(is_near_quaternion(
            lerp(make_quaternion(1.2,2.3,3.4,4.5), make_quaternion(6.7,8.9,1.0,2.3), 0.2),
            want, 1e-5));
        assert!(is_near_quaternion(
            lerp(make_quaternion(1.2,2.3,3.4,4.5), -make_quaternion(6.7,8.9,1.0,2.3), 0.2),
            want, 1e-5));
    }
}

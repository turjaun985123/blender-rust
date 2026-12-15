//! Rust port of upstream Blender file `intern/cycles/test/util_float8_test.h` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_float8_test.h";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written-partial: SIMD lane operations scalar; CPU capability gate always true";

//! vfloat8 operations and their tests (shared by SSE2/AVX/AVX2 variants).
//! Lane semantics are scalar here; shuffles follow the upstream patterns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VFloat8(pub [f32; 8]);
pub fn make_vfloat8(v: [f32; 8]) -> VFloat8 { VFloat8(v) }
pub fn make_vfloat8_splat(v: f32) -> VFloat8 { VFloat8([v; 8]) }
impl std::ops::Index<usize> for VFloat8 {
    type Output = f32;
    fn index(&self, i: usize) -> &f32 { &self.0[i] }
}
macro_rules! binop {
    ($trait:ident, $fn:ident, $op:tt) => {
        impl std::ops::$trait for VFloat8 {
            type Output = Self;
            fn $fn(self, o: Self) -> Self {
                let mut r = [0.0; 8];
                for i in 0..8 { r[i] = self.0[i] $op o.0[i]; }
                VFloat8(r)
            }
        }
        impl std::ops::$trait<f32> for VFloat8 {
            type Output = Self;
            fn $fn(self, o: f32) -> Self {
                let mut r = [0.0; 8];
                for i in 0..8 { r[i] = self.0[i] $op o; }
                VFloat8(r)
            }
        }
    };
}
binop!(Add, add, +);
binop!(Sub, sub, -);
binop!(Mul, mul, *);
binop!(Div, div, /);
pub fn sqrt8(v: VFloat8) -> VFloat8 {
    let mut r = [0.0; 8];
    for i in 0..8 { r[i] = v.0[i].sqrt(); }
    VFloat8(r)
}
pub fn min8(a: VFloat8, b: VFloat8) -> VFloat8 {
    let mut r = [0.0; 8];
    for i in 0..8 { r[i] = a.0[i].min(b.0[i]); }
    VFloat8(r)
}
pub fn max8(a: VFloat8, b: VFloat8) -> VFloat8 {
    let mut r = [0.0; 8];
    for i in 0..8 { r[i] = a.0[i].max(b.0[i]); }
    VFloat8(r)
}
/// shuffle<0,1,2,3,1,3,2,0>: low half from indices, high half offset by 4.
pub fn shuffle_0123_1320(v: VFloat8) -> VFloat8 {
    VFloat8([v[0], v[1], v[2], v[3], v[4 + 1], v[4 + 3], v[4 + 2], v[4 + 0]])
}
/// shuffle<3>: broadcast lane 3 of each 4-wide half.
pub fn shuffle_3(v: VFloat8) -> VFloat8 {
    VFloat8([v[3], v[3], v[3], v[3], v[7], v[7], v[7], v[7]])
}
/// shuffle<3,2,1,0>(a, b): reversed low halves of a then b, per 4-wide half.
pub fn shuffle_3210(a: VFloat8, b: VFloat8) -> VFloat8 {
    VFloat8([a[3], a[2], b[1], b[0], a[7], a[6], b[5], b[4]])
}
pub fn float8_a() -> VFloat8 { make_vfloat8([0.1,0.2,0.3,0.4,0.5,0.6,0.7,0.8]) }
pub fn float8_b() -> VFloat8 { make_vfloat8([1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0]) }
pub fn float8_c() -> VFloat8 { make_vfloat8([1.1,2.2,3.3,4.4,5.5,6.6,7.7,8.8]) }
pub const FLOAT_B: f32 = 1.5;
/// CPU capability gate (validate_cpu_capabilities upstream).
pub fn validate_cpu_capabilities() -> bool { true }
#[cfg(test)]
mod tests {
    use super::*;
    fn eq(a: VFloat8, b: VFloat8) { assert_eq!(a.0, b.0); }
    #[test] fn arithmetic_vv() {
        let (a, b) = (float8_a(), float8_b());
        for (c, op) in [(a + b, (|x: f32, y: f32| x + y) as fn(f32, f32) -> f32),
                        (a - b, (|x, y| x - y) as fn(f32, f32) -> f32),
                        (a * b, (|x, y| x * y) as fn(f32, f32) -> f32),
                        (a / b, (|x, y| x / y) as fn(f32, f32) -> f32)] {
            for i in 0..8 { assert_eq!(c[i], op(a[i], b[i])); }
        }
    }
    #[test] fn arithmetic_vf() {
        let a = float8_a();
        for i in 0..8 {
            assert_eq!((a + FLOAT_B)[i], a[i] + FLOAT_B);
            assert_eq!((a - FLOAT_B)[i], a[i] - FLOAT_B);
            assert_eq!((a * FLOAT_B)[i], a[i] * FLOAT_B);
            assert_eq!((a / FLOAT_B)[i], a[i] / FLOAT_B);
        }
    }
    #[test] fn ctor() {
        let v = make_vfloat8([0.0,1.0,2.0,3.0,4.0,5.0,6.0,7.0]);
        for i in 0..8 { assert_eq!(v[i], i as f32); }
        eq(make_vfloat8_splat(1.0), VFloat8([1.0; 8]));
    }
    #[test] fn sqrt_min_max() {
        eq(sqrt8(make_vfloat8([1.0,4.0,9.0,16.0,25.0,36.0,49.0,64.0])), float8_b());
        eq(min8(float8_a(), float8_b()), float8_a());
        eq(max8(float8_a(), float8_b()), float8_b());
    }
    #[test] fn shuffle() {
        eq(shuffle_0123_1320(float8_a()),
           make_vfloat8([0.1,0.2,0.3,0.4,0.6,0.8,0.7,0.5]));
        eq(shuffle_3(float8_a()),
           make_vfloat8([0.4,0.4,0.4,0.4,0.8,0.8,0.8,0.8]));
        eq(shuffle_3210(float8_a(), float8_b()),
           make_vfloat8([0.4,0.3,2.0,1.0,0.8,0.7,6.0,5.0]));
    }
}

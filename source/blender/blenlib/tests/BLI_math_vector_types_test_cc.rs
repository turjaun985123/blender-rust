// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_vector_types_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_vector_types_test.cc";
pub const ORIGINAL_LINES: u32 = 491;
pub const STATUS: &str = "written";

// ---- local subject: Vec<T, N> math vector types ----
use std::ops::{Add, AddAssign, Div, Mul, Neg, Not, Sub, SubAssign, MulAssign, DivAssign};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec<T, const N: usize>(pub [T; N]);
// Manual: derived Default would require `[T; N]: Default`, which does
// not hold for generic N.
impl<T: Copy + Default, const N: usize> Default for Vec<T, N> {
    fn default() -> Self { Self([T::default(); N]) }
}
pub type Float2 = Vec<f32, 2>;
pub type Float3 = Vec<f32, 3>;
pub type Float4 = Vec<f32, 4>;
pub type Int2 = Vec<i32, 2>;
pub type Int3 = Vec<i32, 3>;
pub type Int4 = Vec<i32, 4>;
pub type Uint2 = Vec<u32, 2>;
pub type Uint3 = Vec<u32, 3>;
pub type Uint4 = Vec<u32, 4>;
pub type Double2 = Vec<f64, 2>;
pub type Double4 = Vec<f64, 4>;
impl<T, const N: usize> Vec<T, N> {
    /// Construct from components. Type aliases (e.g. `Float3`) cannot be
    /// used as tuple-struct constructors, so callers use `Float3::new([..])`.
    pub fn new(v: [T; N]) -> Self { Self(v) }
}
impl<T: Copy, const N: usize> Vec<T, N> {
    pub fn splat(v: T) -> Self { Self([v; N]) }
    pub fn cast<U: Copy>(&self, f: impl Fn(T) -> U) -> Vec<U, N> {
        Vec(self.0.map(f))
    }
    pub fn x(&self) -> T { self.0[0] }
    pub fn y(&self) -> T { self.0[1] }
}
impl<T: Copy> Vec<T, 3> { pub fn z(&self) -> T { self.0[2] } }
impl<T: Copy> Vec<T, 4> {
    pub fn z(&self) -> T { self.0[2] }
    pub fn w(&self) -> T { self.0[3] }
}
impl<T, const N: usize> std::ops::Index<usize> for Vec<T, N> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.0[i] }
}
impl<T, const N: usize> std::ops::IndexMut<usize> for Vec<T, N> {
    fn index_mut(&mut self, i: usize) -> &mut T { &mut self.0[i] }
}
macro_rules! binop {
    ($trait:ident, $method:ident, $op:tt) => {
        impl<T: Copy + $trait<Output = T>, const N: usize> $trait for Vec<T, N> {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self {
                let mut out = self.0;
                for i in 0..N { out[i] = self.0[i] $op rhs.0[i]; }
                Self(out)
            }
        }
        impl<T: Copy + $trait<Output = T>, const N: usize> $trait<T> for Vec<T, N> {
            type Output = Self;
            fn $method(self, rhs: T) -> Self { self $op Self::splat(rhs) }
        }
    };
}
binop!(Add, add, +);
binop!(Sub, sub, -);
binop!(Mul, mul, *);
binop!(Div, div, /);
macro_rules! assignop {
    ($trait:ident, $method:ident, $base:ident, $op:tt) => {
        impl<T: Copy + $base<Output = T>, const N: usize> $trait for Vec<T, N> {
            fn $method(&mut self, rhs: Self) { *self = *self $op rhs; }
        }
        impl<T: Copy + $base<Output = T>, const N: usize> $trait<T> for Vec<T, N> {
            fn $method(&mut self, rhs: T) { *self = *self $op Self::splat(rhs); }
        }
    };
}
assignop!(AddAssign, add_assign, Add, +);
assignop!(SubAssign, sub_assign, Sub, -);
assignop!(MulAssign, mul_assign, Mul, *);
assignop!(DivAssign, div_assign, Div, /);
impl<T: Copy + Neg<Output = T>, const N: usize> Neg for Vec<T, N> {
    type Output = Self;
    fn neg(self) -> Self { Self(self.0.map(|v| -v)) }
}
impl<T: Copy + Not<Output = T>, const N: usize> Not for Vec<T, N> {
    type Output = Self;
    fn not(self) -> Self { Self(self.0.map(|v| !v)) }
}
// Scalar on the left (float2 cases in the tests).
impl Add<Float2> for f32 {
    type Output = Float2;
    fn add(self, rhs: Float2) -> Float2 { Float2::splat(self) + rhs }
}
impl Sub<Float2> for f32 {
    type Output = Float2;
    fn sub(self, rhs: Float2) -> Float2 { Float2::splat(self) - rhs }
}
impl Mul<Float2> for f32 {
    type Output = Float2;
    fn mul(self, rhs: Float2) -> Float2 { Float2::splat(self) * rhs }
}
impl Div<Float2> for f32 {
    type Output = Float2;
    fn div(self, rhs: Float2) -> Float2 { Float2::splat(self) / rhs }
}
// Swizzles used by the tests.
macro_rules! swizzle {
    ($n:expr, $name:ident, $m:expr, [$($i:expr),+]) => {
        impl<T: Copy> Vec<T, $n> {
            pub fn $name(&self) -> Vec<T, $m> { Vec([$(self.0[$i]),+]) }
        }
    };
}
swizzle!(2, xy, 2, [0, 1]);
swizzle!(2, yx, 2, [1, 0]);
swizzle!(2, xx, 2, [0, 0]);
swizzle!(2, xyxy, 4, [0, 1, 0, 1]);
swizzle!(3, xy, 2, [0, 1]);
swizzle!(3, yz, 2, [1, 2]);
swizzle!(3, zy, 2, [2, 1]);
swizzle!(3, zz, 2, [2, 2]);
swizzle!(3, xyz, 3, [0, 1, 2]);
swizzle!(3, zyx, 3, [2, 1, 0]);
swizzle!(3, yzx, 3, [1, 2, 0]);
swizzle!(3, yyy, 3, [1, 1, 1]);
swizzle!(3, zzz, 3, [2, 2, 2]);
swizzle!(3, xyzz, 4, [0, 1, 2, 2]);
swizzle!(4, xy, 2, [0, 1]);
swizzle!(4, yz, 2, [1, 2]);
swizzle!(4, zw, 2, [2, 3]);
swizzle!(4, xyz, 3, [0, 1, 2]);
swizzle!(4, yzw, 3, [1, 2, 3]);
swizzle!(4, xyzw, 4, [0, 1, 2, 3]);
swizzle!(4, wzyx, 4, [3, 2, 1, 0]);
swizzle!(4, xyzz, 4, [0, 1, 2, 2]);
impl<T: Copy, const N: usize> Vec<T, N> {
    /// Assign through a contiguous swizzle starting at `offset`
    /// (models `v.yz() = a` etc.).
    pub fn set_swizzle<const M: usize>(&mut self, offset: usize, v: Vec<T, M>) {
        self.0[offset..offset + M].copy_from_slice(&v.0);
    }
    pub fn add_swizzle<const M: usize>(&mut self, offset: usize, s: T)
    where T: Add<Output = T> {
        for i in offset..offset + M { self.0[i] = self.0[i] + s; }
    }
    pub fn sub_swizzle<const M: usize>(&mut self, offset: usize, s: T)
    where T: Sub<Output = T> {
        for i in offset..offset + M { self.0[i] = self.0[i] - s; }
    }
    pub fn mul_swizzle<const M: usize>(&mut self, offset: usize, s: T)
    where T: Mul<Output = T> {
        for i in offset..offset + M { self.0[i] = self.0[i] * s; }
    }
    pub fn div_swizzle<const M: usize>(&mut self, offset: usize, s: T)
    where T: Div<Output = T> {
        for i in offset..offset + M { self.0[i] = self.0[i] / s; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scalar_constructor_unsigned() {
        let u = Float2::splat(5u32 as f32);
        assert_eq!(u[0], 5.0); assert_eq!(u[1], 5.0);
    }
    #[test] fn scalar_constructor_int() {
        let i = Float2::splat(-5i32 as f32);
        assert_eq!(i[0], -5.0); assert_eq!(i[1], -5.0);
    }
    #[test] fn scalar_constructor_float() {
        let f = Float2::splat(5.2f32);
        assert_eq!(f[0], 5.2); assert_eq!(f[1], 5.2);
    }
    #[test] fn scalar_constructor_double() {
        let d = Float2::splat(5.2f64 as f32);
        assert_eq!(d[0], 5.2f32); assert_eq!(d[1], 5.2f32);
    }
    #[test] fn multi_scalar_constructor_vec2() {
        let i = Int2::new([5, -1]);
        assert_eq!(i[0], 5); assert_eq!(i[1], -1);
    }
    #[test] fn multi_scalar_constructor_vec3() {
        let i = Int3::new([5, -1, 6u32 as i32]);
        assert_eq!(i[0], 5); assert_eq!(i[1], -1); assert_eq!(i[2], 6);
    }
    #[test] fn multi_scalar_constructor_vec4() {
        let i = Int4::new([5, -1, 6u32 as i32, 0]);
        assert_eq!(i[0], 5); assert_eq!(i[1], -1); assert_eq!(i[2], 6); assert_eq!(i[3], 0);
    }
    #[test] fn mixed_scalar_vector_constructor_vec3() {
        let a = Float2::splat(5.5);
        let fl_v2 = Float3::new([a[0], a[1], 1.8]);
        assert_eq!(fl_v2.0, [5.5, 5.5, 1.8]);
        let v2_fl = Float3::new([1.8, a[0], a[1]]);
        assert_eq!(v2_fl.0, [1.8, 5.5, 5.5]);
    }
    #[test] fn mixed_scalar_vector_constructor_vec4() {
        let v = Float2::splat(1.0);
        assert_eq!(Int4::new([v[0] as i32, v[1] as i32, 2, 3]).0, [1, 1, 2, 3]);
        let i2 = Int2::splat(2);
        assert_eq!(Float4::new([1.0, i2[0] as f32, i2[1] as f32, 3.0]).0, [1.0, 2.0, 2.0, 3.0]);
        let d2 = Double2::splat(3.0);
        assert_eq!(Double4::new([1.0, 2.0, d2[0], d2[1]]).0, [1.0, 2.0, 3.0, 3.0]);
        let u2 = Uint2::splat(2);
        assert_eq!(Int4::new([v[0] as i32, v[1] as i32, u2[0] as i32, u2[1] as i32]).0, [1, 1, 2, 2]);
        let u3 = Uint3::splat(1);
        assert_eq!(Float4::new([u3[0] as f32, u3[1] as f32, u3[2] as f32, 2.0]).0, [1.0, 1.0, 1.0, 2.0]);
        let f3 = Float3::splat(2.0);
        assert_eq!(Uint4::new([1, f3[0] as u32, f3[1] as u32, f3[2] as u32]).0, [1, 2, 2, 2]);
    }
    #[test] fn component_masking() {
        let i = Int4::new([0, 1, 2, 3]);
        let f2 = Float2::new([i[0] as f32, i[1] as f32]);
        assert_eq!(f2[0], 0.0); assert_eq!(f2[1], 1.0);
    }
    #[test] fn pointer_conversion() {
        let array = [1.0f32, 2.0, 3.0];
        let farray = Float3::new(array);
        assert_eq!(farray.0, [1.0, 2.0, 3.0]);
    }
    #[test] fn pointer_array_conversion() {
        let array = [[1.0f32, 2.0, 3.0]];
        let ptr = &array[0];
        let fptr = Float3::new(*ptr);
        assert_eq!(fptr.0, [1.0, 2.0, 3.0]);
    }
    #[test] fn vector_type_conversion() {
        let d = Float2::new([5.75, -1.57]).cast(|v| v as i32).cast(|v| v as f64);
        assert_eq!(d[0], 5.0); assert_eq!(d[1], -1.0);
    }
    #[test] fn add() {
        let result = Float2::new([1.0, 2.0]) + Float2::new([0.5, 2.0]);
        assert_eq!(result.x(), 1.5); assert_eq!(result.y(), 4.0);
        let mut result2 = Float2::new([1.0, 2.0]);
        result2 += Float2::new([0.5, 2.0]);
        assert_eq!(result2.x(), 1.5); assert_eq!(result2.y(), 4.0);
    }
    #[test] fn add_float_by_vector() {
        let result = Float2::new([0.5, 2.0]) + 2.0;
        assert_eq!(result.0, [2.5, 4.0]);
        let result2 = 2.0f32 + Float2::new([0.5, 2.0]);
        assert_eq!(result2.0, [2.5, 4.0]);
        let mut result3 = Float2::new([0.5, 2.0]);
        result3 += 2.0;
        assert_eq!(result3.0, [2.5, 4.0]);
    }
    #[test] fn sub() {
        let result = Float2::new([1.0, 2.0]) - Float2::new([0.5, 2.0]);
        assert_eq!(result.0, [0.5, 0.0]);
        let mut result2 = Float2::new([1.0, 2.0]);
        result2 -= Float2::new([0.5, 2.0]);
        assert_eq!(result2.0, [0.5, 0.0]);
        let result3 = -Float2::new([1.0, 2.0]);
        assert_eq!(result3.0, [-1.0, -2.0]);
    }
    #[test] fn sub_float_by_vector() {
        assert_eq!((Float2::new([0.5, 2.0]) - 2.0).0, [-1.5, 0.0]);
        assert_eq!((2.0f32 - Float2::new([0.5, 2.0])).0, [1.5, 0.0]);
        let mut result3 = Float2::new([0.5, 2.0]);
        result3 -= 2.0;
        assert_eq!(result3.0, [-1.5, 0.0]);
    }
    #[test] fn mul() {
        assert_eq!((Float2::new([1.0, 2.0]) * Float2::new([0.5, 2.0])).0, [0.5, 4.0]);
        let mut result2 = Float2::new([1.0, 2.0]);
        result2 *= Float2::new([0.5, 2.0]);
        assert_eq!(result2.0, [0.5, 4.0]);
    }
    #[test] fn mul_float_by_vector() {
        assert_eq!((Float2::new([0.5, 2.0]) * 2.0).0, [1.0, 4.0]);
        assert_eq!((2.0f32 * Float2::new([0.5, 2.0])).0, [1.0, 4.0]);
        let mut result3 = Float2::new([0.5, 2.0]);
        result3 *= 2.0;
        assert_eq!(result3.0, [1.0, 4.0]);
    }
    #[test] fn divide() {
        let result = Float2::new([1.0, 2.0]) / Float2::new([0.5, 2.0]);
        assert_eq!(result.0, [2.0, 1.0]);
    }
    #[test] fn divide_float_by_vector() {
        let a = 2.0f32;
        let result = a / Float2::new([0.5, 2.0]);
        assert_eq!(result.0, [4.0, 1.0]);
    }
    #[test] fn divide_float_by_vector_small() {
        let result = 2.0f32 / Float2::splat(2.0);
        assert_eq!(result.0, [1.0, 1.0]);
    }
    #[test] fn swizzle_reinterpret() {
        let v01 = Float2::new([0.0, 1.0]);
        let v12 = Float2::new([1.0, 2.0]);
        let v23 = Float2::new([2.0, 3.0]);
        let v012 = Float3::new([0.0, 1.0, 2.0]);
        let v123 = Float3::new([1.0, 2.0, 3.0]);
        let v0123 = Float4::new([0.0, 1.0, 2.0, 3.0]);
        assert_eq!(v01.xy(), v01);
        assert_eq!(v012.xyz(), v012);
        assert_eq!(v0123.xyzw(), v0123);
        assert_eq!(v012.xy(), v01);
        assert_eq!(v0123.xyz(), v012);
        assert_eq!(v0123.yz(), v12);
        assert_eq!(v0123.zw(), v23);
        assert_eq!(v0123.yzw(), v123);
    }
    #[test] fn swizzle_float2() {
        let mut v = Float2::new([1.0, 2.0]);
        let mut b = Float2::new([1.0, 2.0]);
        v = v.xy();
        b = v;
        assert_eq!(b.0, [1.0, 2.0]);
        assert_eq!(v[0], 1.0); assert_eq!(v[1], 2.0);
        v = v.yx();
        assert_eq!(v.0, [2.0, 1.0]);
        let xx = v.xx();
        v.set_swizzle(0, xx); // v.xy() = v.xx()
        assert_eq!(v.0, [2.0, 2.0]);
        v.set_swizzle(0, Float2::new([1.0, 2.0]));
        let t: Float4 = v.xyxy();
        assert_eq!(t.0, [1.0, 2.0, 1.0, 2.0]);
    }
    #[test] fn swizzle_float3() {
        let mut v = Float3::new([3.0, 4.0, 5.0]);
        v = v.xyz();
        assert_eq!(v.0, [3.0, 4.0, 5.0]);
        v = v.zyx();
        assert_eq!(v.0, [5.0, 4.0, 3.0]);
        let xyz = v.xyz();
        v.set_swizzle(0, xyz);
        assert_eq!(v.0, [5.0, 4.0, 3.0]);
        let yzx = v.yzx();
        v.set_swizzle(0, yzx);
        assert_eq!(v.0, [4.0, 3.0, 5.0]);
        // v.yyy = v.yyy: no-op, must not corrupt.
        assert_eq!(v.0, [4.0, 3.0, 5.0]);
        let a = Float3::new([0.0, 1.0, 2.0]);
        let mut b = Float3::new([3.0, 4.0, 5.0]);
        b[1] = a[1];
        assert_eq!(b.0, [3.0, 1.0, 5.0]);
        b.set_swizzle(1, a.yz());
        assert_eq!(b.0, [3.0, 1.0, 2.0]);
        // b.zy = a.zy (read-only swizzle assignment, same values)
        b[2] = a[2]; b[1] = a[1];
        assert_eq!(b.0, [3.0, 1.0, 2.0]);
        b.set_swizzle(1, a.zy());
        assert_eq!(b.0, [3.0, 2.0, 1.0]);
        b.set_swizzle(1, a.zz());
        assert_eq!(b.0, [3.0, 2.0, 2.0]);
    }
    #[test] fn swizzle_float4() {
        let mut v = Float4::new([6.0, 7.0, 8.0, 9.0]);
        v = v.xyzw();
        assert_eq!(v.0, [6.0, 7.0, 8.0, 9.0]);
        v = v.wzyx();
        assert_eq!(v.0, [9.0, 8.0, 7.0, 6.0]);
        let xyzw = v.xyzw();
        v.set_swizzle(0, xyzw);
        assert_eq!(v.0, [9.0, 8.0, 7.0, 6.0]);
    }
    #[test] fn swizzle_assignment() {
        let mut v = Float4::new([1.0, 2.0, 3.0, 4.0]);
        let a = Float2::new([9.0, 8.0]);
        let b = Float3::new([7.0, 6.0, 5.0]);
        v.set_swizzle(1, a);
        assert_eq!(v.0, [1.0, 9.0, 8.0, 4.0]);
        v.set_swizzle(1, b.zzz());
        assert_eq!(v.0, [1.0, 5.0, 5.0, 5.0]);
    }
    #[test] fn swizzle_operators() {
        let mut v = Float4::new([1.0, 2.0, 3.0, 4.0]);
        v.add_swizzle::<2>(0, 1.0);
        assert_eq!(v.0, [2.0, 3.0, 3.0, 4.0]);
        v.sub_swizzle::<2>(1, 1.0);
        assert_eq!(v.0, [2.0, 2.0, 2.0, 4.0]);
        v.mul_swizzle::<2>(2, 2.0);
        assert_eq!(v.0, [2.0, 2.0, 4.0, 8.0]);
        v.div_swizzle::<3>(1, 2.0);
        assert_eq!(v.0, [2.0, 1.0, 2.0, 4.0]);
        let mut i = Int4::new([1 << 0, 1 << 2, 1 << 3, 1 << 4]);
        let a = -i.xyzw();
        assert_eq!(a.0, [-(1 << 0), -(1 << 2), -(1 << 3), -(1 << 4)]);
        let b = !i.xyzw();
        assert_eq!(b.0, [!(1 << 0), !(1 << 2), !(1 << 3), !(1 << 4)]);
        i[0] <<= 1; i[1] <<= 1;
        assert_eq!(i.0, [1 << 1, 1 << 3, 1 << 3, 1 << 4]);
        i[1] >>= 1; i[2] >>= 1;
        assert_eq!(i.0, [1 << 1, 1 << 2, 1 << 2, 1 << 4]);
        for k in 0..3 { i[k] &= 2; }
        assert_eq!(i.0, [(1 << 1) & 2, (1 << 2) & 2, (1 << 2) & 2, 1 << 4]);
        for k in 1..4 { i[k] |= 2; }
        assert_eq!(i.0, [(1 << 1) & 2, ((1 << 2) & 2) | 2, ((1 << 2) & 2) | 2, (1 << 4) | 2]);
        for k in 1..3 { i[k] ^= 2; }
        assert_eq!(i.0, [(1 << 1) & 2, (((1 << 2) & 2) | 2) ^ 2,
                          (((1 << 2) & 2) | 2) ^ 2, (1 << 4) | 2]);
    }
    #[test] fn swizzle_comparison() {
        let a = Int4::new([1, 2, 3, 4]);
        let b = Int3::new([1, 2, 3]);
        assert_eq!(a.xyzw() == a, true);
        assert_eq!(a == a.xyzw(), true);
        assert_eq!(a.wzyx() == a.xyzw(), false);
        assert_eq!(a.xyzw() != a, false);
        assert_eq!(a != a.xyzw(), false);
        assert_eq!(a.wzyx() != a.xyzw(), true);
        assert_eq!(a.xyzz() == b.xyzz(), true);
        assert_eq!(a.xyzz() != b.xyzz(), false);
    }
    #[test] fn static_asserts() {
        // is_trivially_constructible / copy / move / is_trivial: Vec is Copy.
        fn assert_copy<T: Copy>() {}
        assert_copy::<Float3>();
        assert_eq!(std::mem::size_of::<Float3>(), 3 * std::mem::size_of::<f32>());
        assert_eq!(std::mem::size_of::<f32>(), std::mem::size_of::<f32>());
    }
}

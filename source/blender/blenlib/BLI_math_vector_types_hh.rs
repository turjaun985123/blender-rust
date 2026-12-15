// Rust equivalent of upstream Blender `source/blender/blenlib/BLI_math_vector_types.hh` (commit 7d892b4e).
// Omissions: C++ anonymous-union swizzle *fields* (methods instead), implicit pointer
// conversion, UniqueHashBytes integration, and Blender's exact `get_default_hash`
// values (deterministic mixing is provided); SoA is `fetch_soa_component` only.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_vector_types.hh";
pub const ORIGINAL_LINES: u32 = 815;
pub const STATUS: &str = "written-partial";

use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign,
               Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Not, Rem, Shl, ShlAssign,
               Shr, ShrAssign, Sub, SubAssign};

/// Original: `blender::VecBase<T, Size>` / `vec_struct_base`.
/// Components are stored contiguously in `values` (x, y, z, w order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct VecBase<T, const N: usize> { pub values: [T; N] }

// Manual `Default`: `[T; N]` does not implement `Default` for arbitrary
// const `N`, so deriving it on `VecBase` fails (E0277).
impl<T: Default, const N: usize> Default for VecBase<T, N> {
    fn default() -> Self { Self { values: std::array::from_fn(|_| T::default()) } }
}

impl<T: Copy, const N: usize> VecBase<T, N> {
    pub const TYPE_LENGTH: usize = N;
    /// Original: explicit splat constructor `VecBase(T value)`.
    pub const fn splat(value: T) -> Self { Self { values: [value; N] } }
    pub const fn from_array(values: [T; N]) -> Self { Self { values } }
    pub const fn to_array(self) -> [T; N] { self.values }
    pub fn as_slice(&self) -> &[T] { &self.values }
    pub fn as_mut_slice(&mut self) -> &mut [T] { &mut self.values }
    /// Original: conversion from a larger vector (masking/truncation).
    pub fn truncated<const M: usize>(other: VecBase<T, M>) -> Self {
        assert!(M >= N, "cannot truncate a smaller vector");
        let mut values = [other.values[0]; N];
        values.copy_from_slice(&other.values[..N]);
        Self { values }
    }
    pub fn map<U: Copy>(self, mut f: impl FnMut(T) -> U) -> VecBase<U, N> {
        VecBase { values: self.values.map(|v| f(v)) }
    }
    pub fn zip_map<U: Copy, V: Copy>(self, other: VecBase<U, N>,
                                      mut f: impl FnMut(T, U) -> V) -> VecBase<V, N> {
        let mut out = [f(self.values[0], other.values[0]); N];
        for i in 1..N { out[i] = f(self.values[i], other.values[i]); }
        VecBase { values: out }
    }
    /// Original: `hash()` / `math::vector_hash` (values differ, see header note).
    pub fn hash_value(&self) -> u64 where T: Hash {
        use std::collections::hash_map::DefaultHasher;
        let mut h = DefaultHasher::new();
        self.values.hash(&mut h);
        h.finish()
    }
}
impl<T: Copy> VecBase<T, 1> { pub const fn new(x: T) -> Self { Self { values: [x] } }
    pub const fn x(self) -> T { self.values[0] } }
impl<T: Copy> VecBase<T, 2> {
    pub const fn new(x: T, y: T) -> Self { Self { values: [x, y] } }
    pub const fn x(self) -> T { self.values[0] } pub const fn y(self) -> T { self.values[1] }
    pub const fn yx(self) -> Self { Self::new(self.values[1], self.values[0]) }
    pub fn extend(self, z: T) -> VecBase<T, 3> { VecBase::<T, 3>::new(self.values[0], self.values[1], z) }
}
impl<T: Copy> VecBase<T, 3> {
    pub const fn new(x: T, y: T, z: T) -> Self { Self { values: [x, y, z] } }
    pub const fn x(self) -> T { self.values[0] } pub const fn y(self) -> T { self.values[1] }
    pub const fn z(self) -> T { self.values[2] }
    pub const fn xy(self) -> VecBase<T, 2> { VecBase::<T, 2>::new(self.values[0], self.values[1]) }
    pub const fn yz(self) -> VecBase<T, 2> { VecBase::<T, 2>::new(self.values[1], self.values[2]) }
    pub const fn xz(self) -> VecBase<T, 2> { VecBase::<T, 2>::new(self.values[0], self.values[2]) }
    pub const fn zyx(self) -> Self { Self::new(self.values[2], self.values[1], self.values[0]) }
    pub fn extend(self, w: T) -> VecBase<T, 4> {
        VecBase::<T, 4>::new(self.values[0], self.values[1], self.values[2], w) }
}
impl<T: Copy> VecBase<T, 4> {
    pub const fn new(x: T, y: T, z: T, w: T) -> Self { Self { values: [x, y, z, w] } }
    pub const fn x(self) -> T { self.values[0] } pub const fn y(self) -> T { self.values[1] }
    pub const fn z(self) -> T { self.values[2] } pub const fn w(self) -> T { self.values[3] }
    pub const fn xy(self) -> VecBase<T, 2> { VecBase::<T, 2>::new(self.values[0], self.values[1]) }
    pub const fn zw(self) -> VecBase<T, 2> { VecBase::<T, 2>::new(self.values[2], self.values[3]) }
    pub const fn xyz(self) -> VecBase<T, 3> {
        VecBase::<T, 3>::new(self.values[0], self.values[1], self.values[2]) }
    pub const fn wzyx(self) -> Self {
        Self::new(self.values[3], self.values[2], self.values[1], self.values[0]) }
}
impl<T, const N: usize> Index<usize> for VecBase<T, N> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.values[i] }
}
impl<T, const N: usize> IndexMut<usize> for VecBase<T, N> {
    fn index_mut(&mut self, i: usize) -> &mut T { &mut self.values[i] }
}
impl<T: fmt::Display, const N: usize> fmt::Display for VecBase<T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(")?;
        for (i, v) in self.values.iter().enumerate() {
            if i > 0 { write!(f, ", ")?; }
            write!(f, "{v}")?;
        }
        write!(f, ")")
    }
}
impl<T: Copy, const N: usize> From<[T; N]> for VecBase<T, N> {
    fn from(values: [T; N]) -> Self { Self { values } }
}
impl<T: Copy, const N: usize> From<VecBase<T, N>> for [T; N] {
    fn from(v: VecBase<T, N>) -> Self { v.values }
}

macro_rules! binop {
    ($trait:ident, $method:ident) => {
        impl<T: Copy + $trait<Output = T>, const N: usize> $trait for VecBase<T, N> {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self { self.zip_map(rhs, |a, b| a.$method(b)) }
        }
        impl<T: Copy + $trait<Output = T>, const N: usize> $trait<T> for VecBase<T, N> {
            type Output = Self;
            fn $method(self, rhs: T) -> Self { self.map(|a| a.$method(rhs)) }
        }
    };
}
binop!(Add, add); binop!(Sub, sub); binop!(Mul, mul); binop!(Div, div); binop!(Rem, rem);
binop!(BitAnd, bitand); binop!(BitOr, bitor); binop!(BitXor, bitxor);
binop!(Shl, shl); binop!(Shr, shr);
macro_rules! assignop {
    ($trait:ident, $method:ident, $op:tt) => {
        impl<T: Copy + $trait, const N: usize> $trait for VecBase<T, N> {
            fn $method(&mut self, rhs: Self) {
                for i in 0..N { self.values[i] $op rhs.values[i]; } }
        }
        impl<T: Copy + $trait, const N: usize> $trait<T> for VecBase<T, N> {
            fn $method(&mut self, rhs: T) {
                for v in &mut self.values { *v $op rhs; } }
        }
    };
}
assignop!(AddAssign, add_assign, +=); assignop!(SubAssign, sub_assign, -=);
assignop!(MulAssign, mul_assign, *=); assignop!(DivAssign, div_assign, /=);
assignop!(BitAndAssign, bitand_assign, &=); assignop!(BitOrAssign, bitor_assign, |=);
assignop!(BitXorAssign, bitxor_assign, ^=);
assignop!(ShlAssign, shl_assign, <<=); assignop!(ShrAssign, shr_assign, >>=);
impl<T: Copy + Neg<Output = T>, const N: usize> Neg for VecBase<T, N> {
    type Output = Self;
    fn neg(self) -> Self { self.map(|a| -a) }
}
impl<T: Copy + Not<Output = T>, const N: usize> Not for VecBase<T, N> {
    type Output = Self;
    fn not(self) -> Self { self.map(|a| !a) }
}

/// Original: `value_is_zero_memory(VecBase)`.
pub fn value_is_zero_memory<T: Copy + Default + PartialEq, const N: usize>(
    v: &VecBase<T, N>) -> bool { v.values.iter().all(|&x| x == T::default()) }
/// Original: `fetch_soa_component<I>(VecBase)`; component count is `N`.
pub fn fetch_soa_component<T: Copy, const N: usize, const I: usize>(v: &VecBase<T, N>) -> T {
    v.values[I]
}
/// Original: `math::AssertUnitEpsilon<T>::value` (0.0002).
pub const ASSERT_UNIT_EPSILON: f64 = 0.0002;

pub type Char2 = VecBase<i8, 2>; pub type Char3 = VecBase<i8, 3>; pub type Char4 = VecBase<i8, 4>;
pub type Uchar2 = VecBase<u8, 2>; pub type Uchar3 = VecBase<u8, 3>; pub type Uchar4 = VecBase<u8, 4>;
pub type Int2 = VecBase<i32, 2>; pub type Int3 = VecBase<i32, 3>; pub type Int4 = VecBase<i32, 4>;
pub type Uint2 = VecBase<u32, 2>; pub type Uint3 = VecBase<u32, 3>; pub type Uint4 = VecBase<u32, 4>;
pub type Short2 = VecBase<i16, 2>; pub type Short3 = VecBase<i16, 3>; pub type Short4 = VecBase<i16, 4>;
pub type Ushort2 = VecBase<u16, 2>; pub type Ushort3 = VecBase<u16, 3>; pub type Ushort4 = VecBase<u16, 4>;
pub type Float1 = VecBase<f32, 1>; pub type Float2 = VecBase<f32, 2>;
pub type Float3 = VecBase<f32, 3>; pub type Float4 = VecBase<f32, 4>;
pub type Double2 = VecBase<f64, 2>; pub type Double3 = VecBase<f64, 3>; pub type Double4 = VecBase<f64, 4>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arithmetic_and_swizzle() {
        let a = Float3::new(1.0, 2.0, 3.0);
        assert_eq!(a + Float3::splat(1.0), Float3::new(2.0, 3.0, 4.0));
        assert_eq!(a * 2.0, Float3::new(2.0, 4.0, 6.0));
        assert_eq!(a.xy(), Float2::new(1.0, 2.0));
        assert_eq!(-a, Float3::new(-1.0, -2.0, -3.0));
        assert_eq!(format!("{a}"), "(1, 2, 3)");
        assert!(value_is_zero_memory(&Float3::splat(0.0)));
        assert_eq!(fetch_soa_component::<f32, 3, 1>(&a), 2.0);
    }
    #[test] fn integer_ops() {
        let a = Int2::new(6, 3);
        assert_eq!(a & Int2::new(3, 1), Int2::new(2, 1));
        assert_eq!(a << 1, Int2::new(12, 6));
        assert_eq!(a % 4, Int2::new(2, 3));
    }
}

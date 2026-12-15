//! Rust port of upstream Blender file `source/blender/blenlib/BLI_fixed_width_int.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_fixed_width_int.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 573;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Fixed-width multi-limb integers (`UIntF`/`IntF`), little-endian
//! limbs. Deviation: limb width is fixed to `u32` (upstream templates
//! over u8/u16/u32/u64); the named aliases keep the same total widths,
//! so values and arithmetic are identical. String conversion lives in
//! the `BLI_fixed_width_int_str` port. Wrapping arithmetic throughout,
//! as upstream.

use std::cmp::Ordering;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UIntF<const S: usize> {
    pub v: [u32; S],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IntF<const S: usize> {
    pub v: [u32; S],
}

impl<const S: usize> Default for UIntF<S> {
    fn default() -> Self { Self { v: [0; S] } }
}
impl<const S: usize> Default for IntF<S> {
    fn default() -> Self { Self { v: [0; S] } }
}

impl<const S: usize> UIntF<S> {
    pub fn from_u64(value: u64) -> Self {
        let mut v = [0; S];
        if S > 0 { v[0] = value as u32; }
        if S > 1 { v[1] = (value >> 32) as u32; }
        Self { v }
    }
    pub fn to_u64(self) -> u64 {
        let lo = if S > 0 { u64::from(self.v[0]) } else { 0 };
        let hi = if S > 1 { u64::from(self.v[1]) << 32 } else { 0 };
        lo | hi
    }
    pub fn to_f64(self) -> f64 {
        let mut result = 0.0f64;
        for i in (0..S).rev() {
            result = result * 4_294_967_296.0 + f64::from(self.v[i]);
        }
        result
    }
    pub fn to_f32(self) -> f32 { self.to_f64() as f32 }
    pub fn is_zero(&self) -> bool { self.v.iter().all(|&x| x == 0) }
}

impl<const S: usize> IntF<S> {
    pub fn from_i64(value: i64) -> Self {
        let mut result = Self { v: UIntF::<S>::from_u64(value as u64).v };
        if value < 0 {
            for limb in result.v.iter_mut().skip(2) {
                *limb = u32::MAX;
            }
        }
        result
    }
    pub fn from_uint(value: UIntF<S>) -> Self { Self { v: value.v } }
    pub fn to_uint(self) -> UIntF<S> { UIntF { v: self.v } }
    pub fn to_i64(self) -> i64 { self.to_uint().to_u64() as i64 }
    pub fn is_negative(&self) -> bool {
        S > 0 && self.v[S - 1] & (1u32 << 31) != 0
    }
    pub fn is_zero(&self) -> bool { self.v.iter().all(|&x| x == 0) }
    pub fn to_f64(self) -> f64 {
        if self.is_negative() {
            -(-self).to_uint().to_f64()
        } else {
            self.to_uint().to_f64()
        }
    }
    pub fn to_f32(self) -> f32 { self.to_f64() as f32 }
}

fn add_limbs<const S: usize>(a: [u32; S], b: [u32; S]) -> [u32; S] {
    let mut v = [0; S];
    let mut carry = 0u64;
    for i in 0..S {
        let sum = u64::from(a[i]) + u64::from(b[i]) + carry;
        v[i] = sum as u32;
        carry = sum >> 32;
    }
    v
}
fn sub_limbs<const S: usize>(a: [u32; S], b: [u32; S]) -> [u32; S] {
    let mut v = [0; S];
    let mut borrow = 0i64;
    for i in 0..S {
        let diff = i64::from(a[i]) - i64::from(b[i]) - borrow;
        v[i] = diff as u32;
        borrow = i64::from(diff < 0);
    }
    v
}
fn mul_limbs<const S: usize>(a: [u32; S], b: [u32; S]) -> [u32; S] {
    let mut v = [0; S];
    for i in 0..S {
        let mut carry = 0u64;
        for j in 0..(S - i) {
            let cur = u64::from(v[i + j])
                + u64::from(a[i]) * u64::from(b[j])
                + carry;
            v[i + j] = cur as u32;
            carry = cur >> 32;
        }
    }
    v
}
fn compare_reversed<const S: usize>(a: &[u32; S], b: &[u32; S]) -> Ordering {
    for i in (0..S).rev() {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

macro_rules! arith_impl {
    ($t:ident) => {
        impl<const S: usize> Add for $t<S> {
            type Output = Self;
            fn add(self, rhs: Self) -> Self { Self { v: add_limbs(self.v, rhs.v) } }
        }
        impl<const S: usize> Sub for $t<S> {
            type Output = Self;
            fn sub(self, rhs: Self) -> Self { Self { v: sub_limbs(self.v, rhs.v) } }
        }
        impl<const S: usize> AddAssign for $t<S> {
            fn add_assign(&mut self, rhs: Self) { *self = *self + rhs; }
        }
        impl<const S: usize> SubAssign for $t<S> {
            fn sub_assign(&mut self, rhs: Self) { *self = *self - rhs; }
        }
        impl<const S: usize> MulAssign for $t<S> {
            fn mul_assign(&mut self, rhs: Self) { *self = *self * rhs; }
        }
    };
}
arith_impl!(UIntF);
arith_impl!(IntF);

impl<const S: usize> Mul for UIntF<S> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self { Self { v: mul_limbs(self.v, rhs.v) } }
}
impl<const S: usize> Mul for IntF<S> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        // Two's-complement low limbs are sign-agnostic, as upstream's
        // sign fix-ups also reduce to.
        Self { v: mul_limbs(self.v, rhs.v) }
    }
}
impl<const S: usize> Neg for IntF<S> {
    type Output = Self;
    fn neg(self) -> Self {
        let mut v = self.v;
        for limb in &mut v {
            *limb = !*limb;
        }
        Self { v } + Self::from_i64(1)
    }
}
impl<const S: usize> PartialOrd for UIntF<S> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(compare_reversed(&self.v, &other.v))
    }
}
impl<const S: usize> Ord for UIntF<S> {
    fn cmp(&self, other: &Self) -> Ordering { compare_reversed(&self.v, &other.v) }
}
impl<const S: usize> PartialOrd for IntF<S> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<const S: usize> Ord for IntF<S> {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.is_negative(), other.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            _ => compare_reversed(&self.v, &other.v),
        }
    }
}

pub type UInt64 = UIntF<2>;
pub type Int64 = IntF<2>;
pub type UInt128 = UIntF<4>;
pub type UInt256 = UIntF<8>;
pub type Int128 = IntF<4>;
pub type Int256 = IntF<8>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arithmetic() {
        let a = UInt128::from_u64(u64::MAX);
        let b = a + UInt128::from_u64(1);
        assert_eq!(b.v[2], 1);
        assert!(b > a);
        assert_eq!((b - UInt128::from_u64(1)).to_u64(), u64::MAX);
        let c = UInt128::from_u64(1 << 32) * UInt128::from_u64(1 << 32);
        assert_eq!(c.v[2], 1);
        let neg = Int128::from_i64(-5);
        assert!(neg.is_negative());
        assert_eq!((-neg).to_i64(), 5);
        assert!(neg < Int128::from_i64(0));
        assert_eq!(Int128::from_i64(-3) * Int128::from_i64(4), Int128::from_i64(-12));
        assert_eq!(UInt128::from_u64(3).to_f64(), 3.0);
        assert!(UInt128::default().is_zero());
    }
}

//! Rust equivalent of upstream Blender `source/blender/blenlib/BLI_math_angle_types.hh`
//! (commit 7d892b4e). Free `cos`/`sin`/`tan` overloads become methods plus
//! `cos_radian`/`cos_cartesian`/`cos_fraction` (Rust has no overloading).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_angle_types.hh";
pub const ORIGINAL_LINES: u32 = 726;
pub const STATUS: &str = "written";

use std::fmt;
use std::marker::PhantomData;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// Scalar usable by the angle types (original: template parameter `T`, float/double).
pub trait AngleScalar: Copy + PartialOrd + fmt::Display
    + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
    + Neg<Output = Self>
{
    const ZERO: Self; const ONE: Self; const PI: Self;
    fn from_f64(v: f64) -> Self;
    fn sqrt(self) -> Self; fn cos(self) -> Self; fn sin(self) -> Self; fn tan(self) -> Self;
    fn atan2(self, x: Self) -> Self; fn abs(self) -> Self;
    /// Original: `math::mod_periodic`.
    fn mod_periodic(self, period: Self) -> Self {
        let r = self - period * (self / period).floor();
        if r < Self::ZERO { r + period } else { r }
    }
    fn floor(self) -> Self;
}
macro_rules! scalar { ($t:ty) => {
    impl AngleScalar for $t {
        const ZERO: Self = 0.0; const ONE: Self = 1.0; const PI: Self = std::f64::consts::PI as $t;
        fn from_f64(v: f64) -> Self { v as $t }
        fn sqrt(self) -> Self { <$t>::sqrt(self) } fn cos(self) -> Self { <$t>::cos(self) }
        fn sin(self) -> Self { <$t>::sin(self) } fn tan(self) -> Self { <$t>::tan(self) }
        fn atan2(self, x: Self) -> Self { <$t>::atan2(self, x) }
        fn abs(self) -> Self { <$t>::abs(self) } fn floor(self) -> Self { <$t>::floor(self) }
    }
};}
scalar!(f32); scalar!(f64);
fn c<T: AngleScalar>(v: f64) -> T { T::from_f64(v) }

/// Original: `blender::math::AngleRadianBase<T>` — angle stored as radians.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct AngleRadianBase<T> { value: T }
impl<T: AngleScalar> AngleRadianBase<T> {
    pub fn new(radian: T) -> Self { Self { value: radian } }
    /// Original: `AngleRadianBase(cos, sin)`.
    pub fn from_cos_sin(cos: T, sin: T) -> Self { Self::new(sin.atan2(cos)) }
    pub fn identity() -> Self { Self::new(T::ZERO) }
    pub fn from_degree(degrees: T) -> Self { Self::new(degrees * c::<T>(std::f64::consts::PI / 180.0)) }
    pub fn degree(self) -> T { self.value * c::<T>(180.0 / std::f64::consts::PI) }
    pub fn radian(self) -> T { self.value }
    /// Wrapped into [-pi, pi].
    pub fn wrapped(self) -> Self {
        Self::new((self.value + T::PI).mod_periodic(c::<T>(2.0) * T::PI) - T::PI)
    }
    pub fn wrapped_around(self, reference: Self) -> Self { reference + (self - reference).wrapped() }
    pub fn cos(self) -> T { self.value.cos() }
    pub fn sin(self) -> T { self.value.sin() }
    pub fn tan(self) -> T { self.value.tan() }
}
macro_rules! angle_ops { ($t:ident) => {
    impl<T: AngleScalar> Add for $t<T> { type Output = Self;
        fn add(self, rhs: Self) -> Self { Self::new(self.value + rhs.value) } }
    impl<T: AngleScalar> Sub for $t<T> { type Output = Self;
        fn sub(self, rhs: Self) -> Self { Self::new(self.value - rhs.value) } }
    impl<T: AngleScalar> Mul for $t<T> { type Output = Self;
        fn mul(self, rhs: Self) -> Self { Self::new(self.value * rhs.value) } }
    impl<T: AngleScalar> Div for $t<T> { type Output = Self;
        fn div(self, rhs: Self) -> Self { Self::new(self.value / rhs.value) } }
    impl<T: AngleScalar> Neg for $t<T> { type Output = Self;
        fn neg(self) -> Self { Self::new(-self.value) } }
    impl<T: AngleScalar> AddAssign for $t<T> { fn add_assign(&mut self, r: Self) { *self = *self + r; } }
    impl<T: AngleScalar> SubAssign for $t<T> { fn sub_assign(&mut self, r: Self) { *self = *self - r; } }
    impl<T: AngleScalar> MulAssign for $t<T> { fn mul_assign(&mut self, r: Self) { *self = *self * r; } }
    impl<T: AngleScalar> DivAssign for $t<T> { fn div_assign(&mut self, r: Self) { *self = *self / r; } }
};}
angle_ops!(AngleRadianBase);
impl<T: AngleScalar> fmt::Display for AngleRadianBase<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "AngleRadian({})", self.value) }
}

/// Original: `blender::math::AngleCartesianBase<T>` — angle as (cos, sin) on the unit circle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AngleCartesianBase<T> { cos: T, sin: T }
impl<T: AngleScalar> AngleCartesianBase<T> {
    /// Original: `AngleCartesianBase(x, y)`; debug-asserts the point is on the unit circle.
    pub fn new(x: T, y: T) -> Self {
        debug_assert!((x * x + y * y - T::ONE).abs() < c::<T>(1e-4));
        Self { cos: x, sin: y }
    }
    pub fn from_radian(radian: T) -> Self { Self { cos: radian.cos(), sin: radian.sin() } }
    pub fn from_angle(angle: AngleRadianBase<T>) -> Self { Self::from_radian(angle.radian()) }
    pub fn identity() -> Self { Self { cos: T::ONE, sin: T::ZERO } }
    pub fn from_degree(degrees: T) -> Self {
        Self::from_radian(degrees * c::<T>(std::f64::consts::PI / 180.0)) }
    /// Original: `from_point` — identity at the origin.
    pub fn from_point(x: T, y: T) -> Self {
        let norm = (x * x + y * y).sqrt();
        if norm == T::ZERO { Self::identity() } else { Self::new(x / norm, y / norm) }
    }
    pub fn radian(self) -> T { self.sin.atan2(self.cos) }
    pub fn degree(self) -> T { self.radian() * c::<T>(180.0 / std::f64::consts::PI) }
    pub fn cos(self) -> T { self.cos }
    pub fn sin(self) -> T { self.sin }
    pub fn tan(self) -> T { self.sin / self.cos }
}
impl<T: AngleScalar> Default for AngleCartesianBase<T> { fn default() -> Self { Self::identity() } }
impl<T: AngleScalar> Add for AngleCartesianBase<T> { type Output = Self;
    fn add(self, b: Self) -> Self {
        Self { cos: self.cos * b.cos - self.sin * b.sin, sin: self.sin * b.cos + self.cos * b.sin } } }
impl<T: AngleScalar> Sub for AngleCartesianBase<T> { type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self { cos: self.cos * b.cos + self.sin * b.sin, sin: self.sin * b.cos - self.cos * b.sin } } }
/// Only multiplication by 2 or 3 is supported (original asserts otherwise).
impl<T: AngleScalar> Mul<T> for AngleCartesianBase<T> { type Output = Self;
    fn mul(self, b: T) -> Self {
        let (two, three) = (c::<T>(2.0), c::<T>(3.0));
        if b == two { Self { cos: self.cos * self.cos - self.sin * self.sin,
                             sin: two * self.sin * self.cos } }
        else if b == three { Self { cos: c::<T>(4.0) * self.cos * self.cos * self.cos - three * self.cos,
                                    sin: three * self.sin - c::<T>(4.0) * self.sin * self.sin * self.sin } }
        else { debug_assert!(false, "arbitrary AngleCartesian product unsupported"); Self::identity() }
    } }
/// Only division by 2 is supported (original asserts otherwise).
impl<T: AngleScalar> Div<T> for AngleCartesianBase<T> { type Output = Self;
    fn div(self, divisor: T) -> Self {
        if divisor == c::<T>(2.0) {
            let mut r = Self { cos: ((T::ONE + self.cos) / c::<T>(2.0)).sqrt(),
                               sin: ((T::ONE - self.cos) / c::<T>(2.0)).sqrt() };
            if self.sin < T::ZERO { r.sin = -r.sin; }
            r
        } else { debug_assert!(false, "arbitrary AngleCartesian quotient unsupported"); Self::identity() }
    } }
impl<T: AngleScalar> Neg for AngleCartesianBase<T> { type Output = Self;
    fn neg(self) -> Self { Self { cos: self.cos, sin: -self.sin } } }
impl<T: AngleScalar> AddAssign for AngleCartesianBase<T> {
    fn add_assign(&mut self, r: Self) { *self = *self + r; } }
impl<T: AngleScalar> SubAssign for AngleCartesianBase<T> {
    fn sub_assign(&mut self, r: Self) { *self = *self - r; } }
impl<T: AngleScalar> MulAssign<T> for AngleCartesianBase<T> {
    fn mul_assign(&mut self, r: T) { *self = *self * r; } }
impl<T: AngleScalar> DivAssign<T> for AngleCartesianBase<T> {
    fn div_assign(&mut self, r: T) { *self = *self / r; } }
impl<T: AngleScalar> fmt::Display for AngleCartesianBase<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AngleCartesian(x={}, y={})", self.cos, self.sin) }
}

/// Original: `blender::math::AngleFraction<T>` — exact fraction of pi.
/// Overflow of numerator/denominator is undefined upstream; wrapping is used here.
#[derive(Clone, Copy, Debug)]
pub struct AngleFraction<T = f32> { numerator: i64, denominator: i64, marker: PhantomData<T> }
impl<T: AngleScalar> AngleFraction<T> {
    fn new(numerator: i64, denominator: i64) -> Self {
        Self { numerator, denominator, marker: PhantomData } }
    pub fn identity() -> Self { Self::new(0, 1) }
    pub fn pi() -> Self { Self::new(1, 1) }
    pub fn tau() -> Self { Self::new(2, 1) }
    pub fn degree(self) -> T {
        c::<T>((self.numerator.wrapping_mul(180)) as f64) / c::<T>(self.denominator as f64) }
    pub fn radian(self) -> T {
        let (n, d) = (self.numerator, self.denominator);
        let neg = n < 0;
        let an = n.unsigned_abs() as i64;
        let pi = T::PI;
        let signed = |v: T| if neg { -v } else { v };
        if an == d.wrapping_mul(2) { return signed(c::<T>(2.0) * pi); }
        if an == d { return signed(pi); }
        if n == 0 { return T::ZERO; }
        if an.wrapping_mul(2) == d { return signed(c::<T>(0.5) * pi); }
        if an.wrapping_mul(4) == d { return signed(c::<T>(0.25) * pi); }
        let whole = n / d;
        let slice = n - whole * d;
        let slice_of_pi = if slice > 0xFFFF_FFFF || d > 0xFFFF_FFFF {
            pi * c::<T>(slice as f64) / c::<T>(d as f64)
        } else {
            c::<T>((slice.wrapping_mul(80_143_857)) as f64)
                / c::<T>((d.wrapping_mul(25_510_582)) as f64)
        };
        slice_of_pi + pi * c::<T>(whole as f64)
    }
    pub fn wrapped(self) -> Self {
        if self.numerator.unsigned_abs() as i64 <= self.denominator { return self; }
        let period = self.denominator.wrapping_mul(2);
        let m = (self.numerator + self.denominator).rem_euclid(period);
        Self::new(m - self.denominator, self.denominator)
    }
    pub fn wrapped_around(self, reference: Self) -> Self { reference + (self - reference).wrapped() }
    /// Original: conversion to `AngleCartesianBase<T>` with octant symmetry.
    pub fn to_cartesian(self) -> AngleCartesianBase<T> {
        let a = self.wrapped();
        let is_negative = a.numerator < 0;
        let num4 = (a.numerator.unsigned_abs() as i64).wrapping_mul(4);
        let octant = num4 / a.denominator;
        let rest = num4 - octant * a.denominator;
        let denom4 = a.denominator.wrapping_mul(4);
        let (mut x, mut y);
        if rest == 0 {
            match octant {
                0 | 4 => { x = T::ONE; y = T::ZERO; }
                2 => { x = T::ZERO; y = T::ONE; }
                1 | 3 => { x = T::ONE / c::<T>(std::f64::consts::SQRT_2); y = x; }
                _ => { debug_assert!(false); x = T::ONE; y = T::ZERO; }
            }
        } else {
            let mut num = num4;
            match octant {
                0 | 4 => {}
                1 => num = denom4 / 2 - num,
                2 => num -= denom4 / 2,
                3 => num = denom4 - num,
                _ => debug_assert!(false),
            }
            let angle = T::PI * (c::<T>(num as f64) / c::<T>(denom4 as f64));
            x = angle.cos(); y = angle.sin();
            if octant == 1 || octant == 2 { std::mem::swap(&mut x, &mut y); }
        }
        if octant >= 2 { x = -x; }
        if is_negative { y = -y; }
        AngleCartesianBase::new(x, y)
    }
    pub fn cos(self) -> T { self.to_cartesian().cos() }
    pub fn sin(self) -> T { self.to_cartesian().sin() }
    pub fn tan(self) -> T { self.to_cartesian().tan() }
}
impl<T: AngleScalar> Add for AngleFraction<T> { type Output = Self;
    fn add(self, b: Self) -> Self {
        if self.denominator == b.denominator {
            Self::new(self.numerator.wrapping_add(b.numerator), self.denominator)
        } else {
            Self::new(self.numerator.wrapping_mul(b.denominator)
                        .wrapping_add(b.numerator.wrapping_mul(self.denominator)),
                      self.denominator.wrapping_mul(b.denominator))
        } } }
impl<T: AngleScalar> Neg for AngleFraction<T> { type Output = Self;
    fn neg(self) -> Self { Self::new(self.numerator.wrapping_neg(), self.denominator) } }
impl<T: AngleScalar> Sub for AngleFraction<T> { type Output = Self;
    fn sub(self, b: Self) -> Self { self + (-b) } }
impl<T: AngleScalar> Mul for AngleFraction<T> { type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self::new(self.numerator.wrapping_mul(b.numerator),
                  self.denominator.wrapping_mul(b.denominator)) } }
impl<T: AngleScalar> Div for AngleFraction<T> { type Output = Self;
    fn div(self, b: Self) -> Self { self * Self::new(b.denominator, b.numerator) } }
impl<T: AngleScalar> Mul<i64> for AngleFraction<T> { type Output = Self;
    fn mul(self, b: i64) -> Self { self * Self::new(b, 1) } }
impl<T: AngleScalar> Div<i64> for AngleFraction<T> { type Output = Self;
    fn div(self, b: i64) -> Self { self / Self::new(b, 1) } }
impl<T: AngleScalar> AddAssign for AngleFraction<T> { fn add_assign(&mut self, r: Self) { *self = *self + r; } }
impl<T: AngleScalar> SubAssign for AngleFraction<T> { fn sub_assign(&mut self, r: Self) { *self = *self - r; } }
impl<T: AngleScalar> MulAssign for AngleFraction<T> { fn mul_assign(&mut self, r: Self) { *self = *self * r; } }
impl<T: AngleScalar> DivAssign for AngleFraction<T> { fn div_assign(&mut self, r: Self) { *self = *self / r; } }
impl<T: AngleScalar> MulAssign<i64> for AngleFraction<T> { fn mul_assign(&mut self, r: i64) { *self = *self * r; } }
impl<T: AngleScalar> DivAssign<i64> for AngleFraction<T> { fn div_assign(&mut self, r: i64) { *self = *self / r; } }
impl<T> PartialEq for AngleFraction<T> {
    fn eq(&self, b: &Self) -> bool {
        if self.numerator == 0 && b.numerator == 0 { return true; }
        if self.denominator == b.denominator { return self.numerator == b.numerator; }
        self.numerator.wrapping_mul(b.denominator) == b.numerator.wrapping_mul(self.denominator)
    }
}
impl<T: AngleScalar> fmt::Display for AngleFraction<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AngleFraction(num={}, denom={})", self.numerator, self.denominator) }
}

/// Original: free `cos`/`sin`/`tan` overloads.
pub fn cos_radian<T: AngleScalar>(a: AngleRadianBase<T>) -> T { a.cos() }
pub fn sin_radian<T: AngleScalar>(a: AngleRadianBase<T>) -> T { a.sin() }
pub fn tan_radian<T: AngleScalar>(a: AngleRadianBase<T>) -> T { a.tan() }
pub fn cos_cartesian<T: AngleScalar>(a: AngleCartesianBase<T>) -> T { a.cos() }
pub fn sin_cartesian<T: AngleScalar>(a: AngleCartesianBase<T>) -> T { a.sin() }
pub fn tan_cartesian<T: AngleScalar>(a: AngleCartesianBase<T>) -> T { a.tan() }
pub fn cos_fraction<T: AngleScalar>(a: AngleFraction<T>) -> T { a.cos() }
pub fn sin_fraction<T: AngleScalar>(a: AngleFraction<T>) -> T { a.sin() }
pub fn tan_fraction<T: AngleScalar>(a: AngleFraction<T>) -> T { a.tan() }

pub type AngleRadian = AngleRadianBase<f32>;
pub type AngleCartesian = AngleCartesianBase<f32>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn radian_wrap_and_degree() {
        assert!((AngleRadian::from_degree(180.0).radian() - std::f32::consts::PI).abs() < 1e-6);
        assert!((AngleRadian::new(3.0 * std::f32::consts::PI).wrapped().radian().abs()
                 - std::f32::consts::PI).abs() < 1e-5);
    }
    #[test] fn cartesian_identities() {
        let a = AngleCartesian::from_degree(30.0);
        assert!(((a * 2.0).radian()) - std::f32::consts::PI / 3.0 < 1e-5);
        assert!((a + a).cos() - (a * 2.0).cos() < 1e-6);
        assert_eq!(AngleCartesian::from_point(0.0, 0.0), AngleCartesian::identity());
    }
    #[test] fn fraction_exact() {
        let half_pi = AngleFraction::<f32>::pi() / 2;
        assert_eq!(half_pi.sin(), 1.0);
        assert_eq!(half_pi.cos(), 0.0);
        assert_eq!((AngleFraction::<f32>::tau() * 7 - half_pi).sin(), -1.0);
        assert_eq!(AngleFraction::<f32>::pi(), AngleFraction::tau() / 2);
    }
}

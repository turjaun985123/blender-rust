//! Minimal 3-component float vector for tangent-space math.
//!
//! Own-word Rust mirror of `intern/mikktspace/mikk_float3.hh`
//! (SPDX: Apache-2.0, 2020-2023 Blender Authors). Self-contained
//! stand-in duplicated by sibling files until module wiring exists.
//! Deliberate difference: the C++ default constructor leaves the
//! components uninitialized; Rust `Default` yields zero.

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

pub const ORIGINAL_PATH: &str = "intern/mikktspace/mikk_float3.hh";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    /// Splat constructors (`explicit float3(float)` / `(int)`).
    pub const fn splat(value: f32) -> Self {
        Self::new(value, value, value)
    }
    pub fn splat_int(value: i32) -> Self {
        Self::splat(value as f32)
    }
    /// Pointer constructors; panics on a short slice where C++
    /// would read out of bounds.
    pub fn from_slice(ptr: &[f32]) -> Self {
        Self::new(ptr[0], ptr[1], ptr[2])
    }
    pub const fn from_array(ptr: &[f32; 3]) -> Self {
        Self::new(ptr[0], ptr[1], ptr[2])
    }
    pub const fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }
    pub fn distance(a: Self, b: Self) -> f32 {
        (a - b).length()
    }
    /// Unit-length copy; zero is returned unchanged (original guard).
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len != 0.0 {
            self * (1.0 / len)
        } else {
            self
        }
    }
    pub fn reduce_add(self) -> f32 {
        self.x + self.y + self.z
    }
}

impl Add for Float3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl AddAssign for Float3 {
    fn add_assign(&mut self, b: Self) {
        self.x += b.x;
        self.y += b.y;
        self.z += b.z;
    }
}
impl Sub for Float3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Neg for Float3 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}
/// Scalar scale. C++ also allows `s * v`; that spelling needs a
/// foreign `f32` lhs impl and no caller requires it.
impl Mul<f32> for Float3 {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        Self::new(self.x * b, self.y * b, self.z * b)
    }
}
/// Component-wise product.
impl Mul for Float3 {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self::new(self.x * b.x, self.y * b.y, self.z * b.z)
    }
}

pub fn dot(a: Float3, b: Float3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub fn distance(a: Float3, b: Float3) -> f32 {
    Float3::distance(a, b)
}
/// Projects `v` onto the surface with (unit) normal `n`, normalized.
pub fn project(n: Float3, v: Float3) -> Float3 {
    (v - n * dot(n, v)).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let a = Float3::new(1.0, 2.0, 3.0);
        let b = Float3::new(4.0, -1.0, 0.5);
        assert_eq!(a + b, Float3::new(5.0, 1.0, 3.5));
        assert_eq!(a - b, Float3::new(-3.0, 3.0, 2.5));
        assert_eq!(-a, Float3::new(-1.0, -2.0, -3.0));
        assert_eq!(a * 2.0, Float3::new(2.0, 4.0, 6.0));
        assert_eq!(a * b, Float3::new(4.0, -2.0, 1.5));
        assert_eq!(dot(a, b), 3.5);
        assert_eq!(a.reduce_add(), 6.0);
        let mut c = a;
        c += b;
        assert_eq!(c, a + b);
    }

    #[test]
    fn length_normalize_project() {
        let v = Float3::new(3.0, 4.0, 0.0);
        assert_eq!(v.length_squared(), 25.0);
        assert_eq!(v.length(), 5.0);
        assert_eq!(v.normalize(), Float3::new(0.6, 0.8, 0.0));
        assert_eq!(Float3::zero().normalize(), Float3::zero());
        assert_eq!(distance(Float3::zero(), v), 5.0);
        let n = Float3::new(0.0, 0.0, 1.0);
        assert_eq!(project(n, Float3::new(2.0, 0.0, 5.0)), Float3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn constructors() {
        assert_eq!(Float3::splat(2.0), Float3::new(2.0, 2.0, 2.0));
        assert_eq!(Float3::splat_int(-1), Float3::new(-1.0, -1.0, -1.0));
        assert_eq!(Float3::from_slice(&[1.0, 2.0, 3.0, 4.0]), Float3::new(1.0, 2.0, 3.0));
        assert_eq!(Float3::from_array(&[1.0, 2.0, 3.0]), Float3::new(1.0, 2.0, 3.0));
    }
}

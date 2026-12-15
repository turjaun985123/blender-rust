//! Port of upstream Blender file `intern/sky/source/sky_math.h`.
//!
//! Minimal math for the sky models: `float2/3/4` vectors with the exact
//! operator set of the original (note the asymmetries: `float3` has no
//! component-wise division, only `float4` has `*=`), scalar helpers,
//! sun-direction and ray/sphere helpers, and a chunked parallel-for.
//!
//! Faithfulness note: the original `operator/(float, vec)` mistakenly
//! computes `vec / scalar` component-wise instead of `scalar / vec`;
//! that behaviour is preserved here (and flagged) rather than fixed.

pub const ORIGINAL_PATH: &str = "intern/sky/source/sky_math.h";
pub const ORIGINAL_LINES: u32 = 499;
pub const STATUS: &str = "written-partial: TBB parallel execution replaced by sequential chunking with identical grain semantics";

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub};

pub const M_PI_F: f32 = 3.1415926535897932;
pub const M_PI_2_F: f32 = 1.5707963267948966;
pub const M_2PI_F: f32 = 6.2831853071795864;
pub const M_1_PI_F: f32 = 0.3183098861837067;
pub const M_4PI_F: f32 = 12.566370614359172;
pub const M_1_4PI_F: f32 = 0.0795774715459476;


/// Original `float2`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }

impl Float2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    /// Explicit splat constructor `float2(float value)`.
    pub fn splat(value: f32) -> Self { Self { x: value, y: value } }
    pub fn splat_int(value: i32) -> Self { Self::splat(value as f32) }
    /// Constructor from a component slice (original: raw pointer).
    pub fn from_slice(ptr: &[f32]) -> Self { Self { x: ptr[0], y: ptr[1] } }
    pub fn to_array(self) -> [f32; 2] { [self.x, self.y] }
    pub fn length_squared(self) -> f32 { self.x * self.x + self.y * self.y }
    pub fn length(self) -> f32 { self.length_squared().sqrt() }
    pub fn distance(a: Self, b: Self) -> f32 { (a - b).length() }
    pub fn dot(a: Self, b: Self) -> f32 { a.x * b.x + a.y * b.y }
    pub fn reduce_add(self) -> f32 { self.x + self.y }
}

impl Add for Float2 {
    type Output = Self;
    fn add(self, b: Self) -> Self { Self { x: self.x + b.x, y: self.y + b.y } }
}
impl AddAssign for Float2 {
    fn add_assign(&mut self, b: Self) { *self = *self + b; }
}
impl Sub for Float2 {
    type Output = Self;
    fn sub(self, b: Self) -> Self { Self { x: self.x - b.x, y: self.y - b.y } }
}
impl Neg for Float2 {
    type Output = Self;
    fn neg(self) -> Self { Self { x: -self.x, y: -self.y } }
}
/// Component-wise multiplication.
impl Mul for Float2 {
    type Output = Self;
    fn mul(self, b: Self) -> Self { Self { x: self.x * b.x, y: self.y * b.y } }
}
impl Mul<f32> for Float2 {
    type Output = Self;
    fn mul(self, b: f32) -> Self { Self { x: self.x * b, y: self.y * b } }
}
impl Mul<Float2> for f32 {
    type Output = Float2;
    fn mul(self, a: Float2) -> Float2 { a * self }
}
impl Div<f32> for Float2 {
    type Output = Self;
    fn div(self, b: f32) -> Self { Self { x: self.x / b, y: self.y / b } }
}
/// Original quirk preserved: `scalar / vec` computes `vec / scalar`.
impl Div<Float2> for f32 {
    type Output = Float2;
    fn div(self, a: Float2) -> Float2 { a / self }
}

/// Component-wise division.
impl Div for Float2 {
    type Output = Self;
    fn div(self, b: Self) -> Self { Self { x: self.x / b.x, y: self.y / b.y } }
}


/// Original `float3`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }

impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    /// Explicit splat constructor `float3(float value)`.
    pub fn splat(value: f32) -> Self { Self { x: value, y: value, z: value } }
    pub fn splat_int(value: i32) -> Self { Self::splat(value as f32) }
    /// Constructor from a component slice (original: raw pointer).
    pub fn from_slice(ptr: &[f32]) -> Self { Self { x: ptr[0], y: ptr[1], z: ptr[2] } }
    pub fn to_array(self) -> [f32; 3] { [self.x, self.y, self.z] }
    pub fn length_squared(self) -> f32 { self.x * self.x + self.y * self.y + self.z * self.z }
    pub fn length(self) -> f32 { self.length_squared().sqrt() }
    pub fn distance(a: Self, b: Self) -> f32 { (a - b).length() }
    pub fn dot(a: Self, b: Self) -> f32 { a.x * b.x + a.y * b.y + a.z * b.z }
    pub fn reduce_add(self) -> f32 { self.x + self.y + self.z }
}

impl Add for Float3 {
    type Output = Self;
    fn add(self, b: Self) -> Self { Self { x: self.x + b.x, y: self.y + b.y, z: self.z + b.z } }
}
impl AddAssign for Float3 {
    fn add_assign(&mut self, b: Self) { *self = *self + b; }
}
impl Sub for Float3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self { Self { x: self.x - b.x, y: self.y - b.y, z: self.z - b.z } }
}
impl Neg for Float3 {
    type Output = Self;
    fn neg(self) -> Self { Self { x: -self.x, y: -self.y, z: -self.z } }
}
/// Component-wise multiplication.
impl Mul for Float3 {
    type Output = Self;
    fn mul(self, b: Self) -> Self { Self { x: self.x * b.x, y: self.y * b.y, z: self.z * b.z } }
}
impl Mul<f32> for Float3 {
    type Output = Self;
    fn mul(self, b: f32) -> Self { Self { x: self.x * b, y: self.y * b, z: self.z * b } }
}
impl Mul<Float3> for f32 {
    type Output = Float3;
    fn mul(self, a: Float3) -> Float3 { a * self }
}
impl Div<f32> for Float3 {
    type Output = Self;
    fn div(self, b: f32) -> Self { Self { x: self.x / b, y: self.y / b, z: self.z / b } }
}
/// Original quirk preserved: `scalar / vec` computes `vec / scalar`.
impl Div<Float3> for f32 {
    type Output = Float3;
    fn div(self, a: Float3) -> Float3 { a / self }
}


/// Original `float4`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    /// Explicit splat constructor `float4(float value)`.
    pub fn splat(value: f32) -> Self { Self { x: value, y: value, z: value, w: value } }
    pub fn splat_int(value: i32) -> Self { Self::splat(value as f32) }
    /// Constructor from a component slice (original: raw pointer).
    pub fn from_slice(ptr: &[f32]) -> Self { Self { x: ptr[0], y: ptr[1], z: ptr[2], w: ptr[3] } }
    pub fn to_array(self) -> [f32; 4] { [self.x, self.y, self.z, self.w] }
    pub fn length_squared(self) -> f32 { self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w }
    pub fn length(self) -> f32 { self.length_squared().sqrt() }
    pub fn distance(a: Self, b: Self) -> f32 { (a - b).length() }
    pub fn dot(a: Self, b: Self) -> f32 { a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w }
    pub fn reduce_add(self) -> f32 { self.x + self.y + self.z + self.w }
}

impl Add for Float4 {
    type Output = Self;
    fn add(self, b: Self) -> Self { Self { x: self.x + b.x, y: self.y + b.y, z: self.z + b.z, w: self.w + b.w } }
}
impl AddAssign for Float4 {
    fn add_assign(&mut self, b: Self) { *self = *self + b; }
}
impl Sub for Float4 {
    type Output = Self;
    fn sub(self, b: Self) -> Self { Self { x: self.x - b.x, y: self.y - b.y, z: self.z - b.z, w: self.w - b.w } }
}
impl Neg for Float4 {
    type Output = Self;
    fn neg(self) -> Self { Self { x: -self.x, y: -self.y, z: -self.z, w: -self.w } }
}
/// Component-wise multiplication.
impl Mul for Float4 {
    type Output = Self;
    fn mul(self, b: Self) -> Self { Self { x: self.x * b.x, y: self.y * b.y, z: self.z * b.z, w: self.w * b.w } }
}
impl Mul<f32> for Float4 {
    type Output = Self;
    fn mul(self, b: f32) -> Self { Self { x: self.x * b, y: self.y * b, z: self.z * b, w: self.w * b } }
}
impl Mul<Float4> for f32 {
    type Output = Float4;
    fn mul(self, a: Float4) -> Float4 { a * self }
}
impl Div<f32> for Float4 {
    type Output = Self;
    fn div(self, b: f32) -> Self { Self { x: self.x / b, y: self.y / b, z: self.z / b, w: self.w / b } }
}
/// Original quirk preserved: `scalar / vec` computes `vec / scalar`.
impl Div<Float4> for f32 {
    type Output = Float4;
    fn div(self, a: Float4) -> Float4 { a / self }
}

/// Component-wise division.
impl Div for Float4 {
    type Output = Self;
    fn div(self, b: Self) -> Self { Self { x: self.x / b.x, y: self.y / b.y, z: self.z / b.z, w: self.w / b.w } }
}

impl MulAssign for Float4 {
    fn mul_assign(&mut self, b: Self) { *self = *self * b; }
}


pub fn sqr(a: f32) -> f32 { a * a }

pub fn safe_sqrtf(f: f32) -> f32 { f.max(0.0).sqrt() }

pub fn make_float2(x: f32, y: f32) -> Float2 { Float2::new(x, y) }
pub fn make_float3(x: f32, y: f32, z: f32) -> Float3 { Float3::new(x, y, z) }
pub fn make_float4(x: f32, y: f32, z: f32, w: f32) -> Float4 { Float4::new(x, y, z, w) }

/// Overloaded `dot`/`distance`/`len`/`reduce_add` of the original,
/// suffixed by arity in Rust.
pub fn dot2(a: Float2, b: Float2) -> f32 { Float2::dot(a, b) }
pub fn dot3(a: Float3, b: Float3) -> f32 { Float3::dot(a, b) }
pub fn dot4(a: Float4, b: Float4) -> f32 { Float4::dot(a, b) }
pub fn distance2(a: Float2, b: Float2) -> f32 { Float2::distance(a, b) }
pub fn distance3(a: Float3, b: Float3) -> f32 { Float3::distance(a, b) }
pub fn distance4(a: Float4, b: Float4) -> f32 { Float4::distance(a, b) }
pub fn len_squared2(f: Float2) -> f32 { f.length_squared() }
pub fn len_squared3(f: Float3) -> f32 { f.length_squared() }
pub fn len_squared4(f: Float4) -> f32 { f.length_squared() }
pub fn len2(f: Float2) -> f32 { f.length() }
pub fn len3(f: Float3) -> f32 { f.length() }
pub fn len4(f: Float4) -> f32 { f.length() }
pub fn reduce_add2(f: Float2) -> f32 { f.reduce_add() }
pub fn reduce_add3(f: Float3) -> f32 { f.reduce_add() }
pub fn reduce_add4(f: Float4) -> f32 { f.reduce_add() }

/// Component-wise `exp(float4)`.
pub fn exp_float4(a: Float4) -> Float4 {
    make_float4(a.x.exp(), a.y.exp(), a.z.exp(), a.w.exp())
}

/// Component-wise `max(float4, float)`.
pub fn max_float4(a: Float4, b: f32) -> Float4 {
    make_float4(a.x.max(b), a.y.max(b), a.z.max(b), a.w.max(b))
}

pub fn clamp(x: f32, min: f32, max: f32) -> f32 {
    if x < min {
        min
    } else if x > max {
        max
    } else {
        x
    }
}

pub fn saturate(a: f32) -> f32 { clamp(a, 0.0, 1.0) }

/// Original `template<typename T> mix(x, y, a) = x + a * (y - x)`,
/// written as `x + (y - x) * a` (identical for scalars and vectors).
pub fn mix<T>(x: T, y: T, a: f32) -> T
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
{
    x + (y - x) * a
}

/// Sun direction in the XZ plane for a given cosine of the zenith angle:
/// `(-sqrt(1 - cos^2), 0, cos)`. No clamping, as in the original.
pub fn sun_direction(sun_cos_theta: f32) -> Float3 {
    make_float3(-(1.0 - sun_cos_theta * sun_cos_theta).sqrt(), 0.0, sun_cos_theta)
}

/// Nearest positive intersection distance of a ray with a sphere centred
/// at the origin, or -1 when there is none in front of the ray. Assumes
/// a unit direction, as in the original.
pub fn ray_sphere_intersection(pos: Float3, dir: Float3, radius: f32) -> f32 {
    let b = dot3(pos, dir);
    let c = dot3(pos, pos) - radius * radius;
    if c > 0.0 && b > 0.0 {
        return -1.0;
    }
    let d = b * b - c;
    if d < 0.0 {
        return -1.0;
    }
    if d >= b * b {
        -b + d.sqrt()
    } else {
        -b - d.sqrt()
    }
}

/// `SKY_parallel_for`: invoke `function(begin, end)` over
/// `[begin, end)` in chunks of `grainsize`. The original uses TBB when
/// available and this exact sequential chunking otherwise; only the
/// sequential form is ported (chunk boundaries are identical).
pub fn sky_parallel_for<F: FnMut(usize, usize)>(
    begin: usize,
    end: usize,
    grainsize: usize,
    mut function: F,
) {
    let grainsize = grainsize.max(1);
    let mut i = begin;
    while i < end {
        function(i, (i + grainsize).min(end));
        i += grainsize;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_ops_and_quirks() {
        let a = make_float3(1.0, 2.0, 3.0);
        assert_eq!(a.length_squared(), 14.0);
        assert_eq!(dot3(a, a), 14.0);
        assert_eq!(reduce_add3(a), 6.0);
        assert_eq!(2.0 * a, make_float3(2.0, 4.0, 6.0));
        // Preserved upstream quirk: scalar / vec == vec / scalar.
        assert_eq!(2.0 / a, a / 2.0);
        assert_eq!(Float2::splat_int(3), make_float2(3.0, 3.0));
        assert_eq!(Float4::from_slice(&[1.0, 2.0, 3.0, 4.0]).w, 4.0);
        let mut q = make_float4(1.0, 2.0, 3.0, 4.0);
        q *= make_float4(2.0, 2.0, 2.0, 2.0);
        assert_eq!(q, make_float4(2.0, 4.0, 6.0, 8.0));
    }

    #[test]
    fn helpers() {
        assert_eq!(clamp(2.0, 0.0, 1.0), 1.0);
        assert_eq!(saturate(-1.0), 0.0);
        assert_eq!(mix(0.0f32, 10.0, 0.25), 2.5);
        assert_eq!(mix(make_float4(0.0, 0.0, 0.0, 0.0), Float4::splat(4.0), 0.5),
                   Float4::splat(2.0));
        assert_eq!(sun_direction(1.0), make_float3(0.0, 0.0, 1.0));
        assert_eq!(safe_sqrtf(-4.0), 0.0);
        // Ray from inside the sphere hits the far side.
        assert_eq!(ray_sphere_intersection(make_float3(0.0, 0.0, 0.0),
                                           make_float3(0.0, 0.0, 1.0), 5.0), 5.0);
        // Ray pointing away from outside misses.
        assert_eq!(ray_sphere_intersection(make_float3(0.0, 0.0, 10.0),
                                           make_float3(0.0, 0.0, 1.0), 5.0), -1.0);
    }

    #[test]
    fn parallel_for_chunks() {
        let mut chunks = Vec::new();
        sky_parallel_for(0, 10, 4, |b, e| chunks.push((b, e)));
        assert_eq!(chunks, vec![(0, 4), (4, 8), (8, 10)]);
    }
}

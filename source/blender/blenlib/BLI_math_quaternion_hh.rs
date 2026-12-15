// Rust equivalent of upstream Blender `source/blender/blenlib/BLI_math_quaternion.hh`
// (commit 7d892b4e), namespace `blender::math`. Quaternion order is (w, x, y, z).
// Omissions: `to_dual_quaternion` scale extraction (orthonormal path only),
// crazy-space matrix output, and non-XYZ Euler orders (`to_euler` is XYZ).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_quaternion.hh";
pub const ORIGINAL_LINES: u32 = 709;
pub const STATUS: &str = "written-partial";

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub};

pub trait QuatScalar: Copy + PartialOrd + Add<Output = Self> + Sub<Output = Self>
    + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> {
    const ZERO: Self; const ONE: Self;
    fn from_f64(v: f64) -> Self;
    fn sqrt(self) -> Self; fn sin(self) -> Self; fn cos(self) -> Self;
    fn acos(self) -> Self; fn atan2(self, x: Self) -> Self; fn abs(self) -> Self;
    fn safe_acos(self) -> Self {
        let one = Self::ONE;
        self.max(-one).min(one).acos()
    }
    fn max(self, o: Self) -> Self; fn min(self, o: Self) -> Self;
}
macro_rules! qs { ($t:ty) => { impl QuatScalar for $t {
    const ZERO: Self = 0.0; const ONE: Self = 1.0;
    fn from_f64(v: f64) -> Self { v as $t }
    fn sqrt(self) -> Self { <$t>::sqrt(self) } fn sin(self) -> Self { <$t>::sin(self) }
    fn cos(self) -> Self { <$t>::cos(self) } fn acos(self) -> Self { <$t>::acos(self) }
    fn atan2(self, x: Self) -> Self { <$t>::atan2(self, x) }
    fn abs(self) -> Self { <$t>::abs(self) }
    fn max(self, o: Self) -> Self { <$t>::max(self, o) }
    fn min(self, o: Self) -> Self { <$t>::min(self, o) }
} } }
qs!(f32); qs!(f64);
fn c<T: QuatScalar>(v: f64) -> T { T::from_f64(v) }

/// Original: `blender::Axis` (as used by twist/swing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis { X, Y, Z }
impl Axis { pub fn as_int(self) -> usize { self as usize } }

/// Original: `QuaternionBase<T>` (type from BLI_math_quaternion_types.hh).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuaternionBase<T> { pub w: T, pub x: T, pub y: T, pub z: T }
pub type Quaternion = QuaternionBase<f32>;
impl<T: QuatScalar> QuaternionBase<T> {
    pub fn new(w: T, x: T, y: T, z: T) -> Self { Self { w, x, y, z } }
    pub fn identity() -> Self { Self::new(T::ONE, T::ZERO, T::ZERO, T::ZERO) }
    pub fn imaginary_part(self) -> [T; 3] { [self.x, self.y, self.z] }
    pub fn to_array(self) -> [T; 4] { [self.w, self.x, self.y, self.z] }
    /// Original: `QuaternionBase::twist_angle(axis)` in radians.
    pub fn twist_angle(self, axis: Axis) -> T {
        let q = canonicalize(self);
        c::<T>(2.0) * q.imaginary_part()[axis.as_int()].atan2(q.w)
    }
    /// Original: `QuaternionBase::twist(axis)`.
    pub fn twist(self, axis: Axis) -> Self {
        let q = canonicalize(self);
        let comp = q.imaginary_part()[axis.as_int()];
        let norm = (q.w * q.w + comp * comp).sqrt();
        let (cos, sin) = if norm == T::ZERO { (T::ONE, T::ZERO) }
                         else { (q.w / norm, comp / norm) };
        let mut v = [T::ZERO; 3];
        v[axis.as_int()] = sin;
        Self::new(cos, v[0], v[1], v[2])
    }
    /// Original: `QuaternionBase::swing(axis)`.
    pub fn swing(self, axis: Axis) -> Self {
        let input = canonicalize(self);
        input * invert_normalized(input.twist(axis))
    }
    /// Original: `QuaternionBase::wrapped_around(reference)`.
    pub fn wrapped_around(self, reference: Self) -> Self {
        let (ref_norm, len) = normalize_and_get_length(reference);
        if len < c::<T>(1e-4) { return self; }
        let result = reference * invert_normalized(ref_norm) * self;
        let dist2 = |a: Self, b: Self| {
            let d = a.to_array(); let e = b.to_array();
            (0..4).fold(T::ZERO, |acc, i| acc + (d[i] - e[i]) * (d[i] - e[i]))
        };
        if dist2(-result, reference) < dist2(result, reference) { -result } else { result }
    }
    /// Original: `QuaternionBase::expmap(expmap)` constructor.
    pub fn from_expmap(expmap: [T; 3]) -> Self {
        let angle = (expmap[0] * expmap[0] + expmap[1] * expmap[1]
                     + expmap[2] * expmap[2]).sqrt();
        if angle == T::ZERO { return Self::identity(); }
        let tau = c::<T>(2.0 * std::f64::consts::PI);
        let mut wrapped = angle;
        while wrapped > c::<T>(std::f64::consts::PI) { wrapped = wrapped - tau; }
        while wrapped < -c::<T>(std::f64::consts::PI) { wrapped = wrapped + tau; }
        let half = wrapped / c::<T>(2.0);
        let s = half.sin() / angle;
        Self::new(half.cos(), expmap[0] * s, expmap[1] * s, expmap[2] * s)
    }
    /// Original: `QuaternionBase::expmap()`.
    pub fn expmap(self) -> [T; 3] {
        let (axis, angle) = to_axis_angle(self);
        [axis[0] * angle, axis[1] * angle, axis[2] * angle]
    }
}
impl<T: QuatScalar> Default for QuaternionBase<T> { fn default() -> Self { Self::identity() } }
impl<T: QuatScalar> Add for QuaternionBase<T> { type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.w + b.w, self.x + b.x, self.y + b.y, self.z + b.z) } }
impl<T: QuatScalar> Sub for QuaternionBase<T> { type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.w - b.w, self.x - b.x, self.y - b.y, self.z - b.z) } }
impl<T: QuatScalar> Neg for QuaternionBase<T> { type Output = Self;
    fn neg(self) -> Self { Self::new(-self.w, -self.x, -self.y, -self.z) } }
/// Hamilton product.
impl<T: QuatScalar> Mul for QuaternionBase<T> { type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self::new(
            self.w * b.w - self.x * b.x - self.y * b.y - self.z * b.z,
            self.w * b.x + self.x * b.w + self.y * b.z - self.z * b.y,
            self.w * b.y - self.x * b.z + self.y * b.w + self.z * b.x,
            self.w * b.z + self.x * b.y - self.y * b.x + self.z * b.w)
    } }
impl<T: QuatScalar> Mul<T> for QuaternionBase<T> { type Output = Self;
    fn mul(self, s: T) -> Self { Self::new(self.w * s, self.x * s, self.y * s, self.z * s) } }
impl<T: QuatScalar> AddAssign for QuaternionBase<T> {
    fn add_assign(&mut self, b: Self) { *self = *self + b; } }
impl<T: QuatScalar> MulAssign<T> for QuaternionBase<T> {
    fn mul_assign(&mut self, s: T) { *self = *self * s; } }

/// Original: `math::dot(Quaternion, Quaternion)`.
pub fn dot<T: QuatScalar>(a: QuaternionBase<T>, b: QuaternionBase<T>) -> T {
    a.w * b.w + a.x * b.x + a.y * b.y + a.z * b.z
}
/// Original: `math::pow(q, y)` for unit q.
pub fn pow<T: QuatScalar>(q: QuaternionBase<T>, y: T) -> QuaternionBase<T> {
    let half_angle = y * q.w.safe_acos();
    let im = q.imaginary_part();
    let len = (im[0] * im[0] + im[1] * im[1] + im[2] * im[2]).sqrt();
    let s = if len == T::ZERO { T::ZERO } else { half_angle.sin() / len };
    QuaternionBase::new(half_angle.cos(), im[0] * s, im[1] * s, im[2] * s)
}
/// Original: `math::conjugate`.
pub fn conjugate<T: QuatScalar>(a: QuaternionBase<T>) -> QuaternionBase<T> {
    QuaternionBase::new(a.w, -a.x, -a.y, -a.z)
}
/// Original: `math::canonicalize`.
pub fn canonicalize<T: QuatScalar>(q: QuaternionBase<T>) -> QuaternionBase<T> {
    if q.w < T::ZERO { -q } else { q }
}
/// Original: `math::invert` (identity if ill-formed).
pub fn invert<T: QuatScalar>(q: QuaternionBase<T>) -> QuaternionBase<T> {
    let len2 = dot(q, q);
    if len2 == T::ZERO { QuaternionBase::identity() } else { conjugate(q) * (T::ONE / len2) }
}
/// Original: `math::invert_normalized`.
pub fn invert_normalized<T: QuatScalar>(q: QuaternionBase<T>) -> QuaternionBase<T> {
    debug_assert!(is_unit_scale(q));
    conjugate(q)
}
/// Original: `math::normalize_and_get_length`.
pub fn normalize_and_get_length<T: QuatScalar>(q: QuaternionBase<T>)
    -> (QuaternionBase<T>, T) {
    let len = dot(q, q).sqrt();
    if len != T::ZERO { (q * (T::ONE / len), len) } else { (QuaternionBase::identity(), len) }
}
/// Original: `math::normalize`.
pub fn normalize<T: QuatScalar>(q: QuaternionBase<T>) -> QuaternionBase<T> {
    normalize_and_get_length(q).0
}
/// Original: `math::interpolate_dot_slerp`.
pub fn interpolate_dot_slerp<T: QuatScalar>(t: T, cosom: T) -> [T; 2] {
    let eps = c::<T>(1e-4);
    let abs_cosom = cosom.abs();
    let mut w = if abs_cosom < T::ONE - eps {
        let omega = abs_cosom.acos();
        let sinom = omega.sin();
        [((T::ONE - t) * omega).sin() / sinom, (t * omega).sin() / sinom]
    } else { [T::ONE - t, t] };
    if cosom < T::ZERO { w[0] = -w[0]; }
    w
}
/// Original: `math::interpolate` (slerp, shortest path).
pub fn interpolate<T: QuatScalar>(a: QuaternionBase<T>, b: QuaternionBase<T>, t: T)
    -> QuaternionBase<T> {
    if dot(a, b) < T::ZERO { a * pow(-invert_normalized(a) * b, t) }
    else { a * pow(invert_normalized(a) * b, t) }
}
/// Original: `math::transform_point(Quaternion, Vec3)`.
pub fn transform_point<T: QuatScalar>(q: QuaternionBase<T>, v: [T; 3]) -> [T; 3] {
    let s = QuaternionBase::new(
        -q.x * v[0] - q.y * v[1] - q.z * v[2],
        q.w * v[0] + q.y * v[2] - q.z * v[1],
        q.w * v[1] + q.z * v[0] - q.x * v[2],
        q.w * v[2] + q.x * v[1] - q.y * v[0]);
    [s.w * -q.x + s.x * q.w - s.y * q.z + s.z * q.y,
     s.w * -q.y + s.y * q.w - s.z * q.x + s.x * q.z,
     s.w * -q.z + s.z * q.w - s.x * q.y + s.y * q.x]
}
/// Original: `math::is_zero`.
pub fn is_zero<T: QuatScalar>(q: QuaternionBase<T>) -> bool {
    q.w == T::ZERO && q.x == T::ZERO && q.y == T::ZERO && q.z == T::ZERO
}
/// Original: `math::is_equal`.
pub fn is_equal<T: QuatScalar>(a: QuaternionBase<T>, b: QuaternionBase<T>, epsilon: T) -> bool {
    (a.w - b.w).abs() <= epsilon && (a.x - b.x).abs() <= epsilon
        && (a.y - b.y).abs() <= epsilon && (a.z - b.z).abs() <= epsilon
}
/// Original: `math::is_unit_scale`.
pub fn is_unit_scale<T: QuatScalar>(q: QuaternionBase<T>) -> bool {
    let test = dot(q, q);
    let eps = c::<T>(0.0002);
    !((test - T::ONE).abs() >= eps) || !(test.abs() >= eps)
}
/// Original: `math::to_axis_angle` — returns (axis, angle in radians).
pub fn to_axis_angle<T: QuatScalar>(quat: QuaternionBase<T>) -> ([T; 3], T) {
    let axis = quat.imaginary_part();
    let sin_half = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if sin_half < c::<T>(0.0005) {
        let sign = if quat.w < T::ZERO { -T::ONE } else { T::ONE };
        return ([sign, T::ZERO, T::ZERO], T::ZERO);
    }
    let inv = T::ONE / sin_half;
    ([axis[0] * inv, axis[1] * inv, axis[2] * inv],
     c::<T>(2.0) * sin_half.atan2(quat.w))
}
/// Original: `math::to_quaternion(AxisAngle)` (prototype in this header).
pub fn to_quaternion<T: QuatScalar>(axis: [T; 3], angle_radian: T) -> QuaternionBase<T> {
    let half = angle_radian / c::<T>(2.0);
    let s = half.sin();
    QuaternionBase::new(half.cos(), axis[0] * s, axis[1] * s, axis[2] * s)
}
/// Original: `math::to_euler(Quaternion)` XYZ order, radians.
pub fn to_euler<T: QuatScalar>(q: QuaternionBase<T>) -> [T; 3] {
    let (w, x, y, z) = (q.w, q.x, q.y, q.z);
    let two = c::<T>(2.0);
    let m = [[T::ONE - two * (y * y + z * z), two * (x * y + w * z), two * (x * z - w * y)],
             [two * (x * y - w * z), T::ONE - two * (x * x + z * z), two * (y * z + w * x)],
             [two * (x * z + w * y), two * (y * z - w * x), T::ONE - two * (x * x + y * y)]];
    // Columns m[col][row]; XYZ euler extraction matching Blender's convention.
    let cy = (m[0][0] * m[0][0] + m[0][1] * m[0][1]).sqrt();
    if cy > c::<T>(1e-6) {
        [m[1][2].atan2(m[2][2]), (-m[0][2]).atan2(cy), m[0][1].atan2(m[0][0])]
    } else {
        [(-m[2][1]).atan2(m[1][1]), (-m[0][2]).atan2(cy), T::ZERO]
    }
}

/// Original: `DualQuaternionBase<T>` (scale matrix column-major `[[T;4];4]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DualQuaternionBase<T> {
    pub quat: QuaternionBase<T>,
    pub trans: QuaternionBase<T>,
    pub scale: [[T; 4]; 4],
    pub scale_weight: T,
    pub quat_weight: T,
}
pub type DualQuaternion = DualQuaternionBase<f32>;
impl<T: QuatScalar> DualQuaternionBase<T> {
    pub fn new(non_dual: QuaternionBase<T>, dual: QuaternionBase<T>) -> Self {
        Self { quat: non_dual, trans: dual, scale: [[T::ZERO; 4]; 4],
               scale_weight: T::ZERO, quat_weight: T::ONE }
    }
    pub fn with_scale(non_dual: QuaternionBase<T>, dual: QuaternionBase<T>,
                      scale_mat: [[T; 4]; 4]) -> Self {
        Self { quat: non_dual, trans: dual, scale: scale_mat,
               scale_weight: T::ONE, quat_weight: T::ONE }
    }
    pub fn identity() -> Self {
        Self::new(QuaternionBase::identity(),
                  QuaternionBase::new(T::ZERO, T::ZERO, T::ZERO, T::ZERO))
    }
}
impl<T: QuatScalar> AddAssign for DualQuaternionBase<T> {
    fn add_assign(&mut self, b: Self) {
        if dot(self.quat, b.quat) < T::ZERO {
            self.quat = self.quat - b.quat;
            self.trans = self.trans - b.trans;
        } else {
            self.quat = self.quat + b.quat;
            self.trans = self.trans + b.trans;
        }
        self.quat_weight = self.quat_weight + b.quat_weight;
        if b.scale_weight > T::ZERO {
            if self.scale_weight > T::ZERO {
                for c in 0..4 { for r in 0..4 {
                    self.scale[c][r] = self.scale[c][r] + b.scale[c][r]; } }
                self.scale_weight = self.scale_weight + b.scale_weight;
            } else {
                self.scale = b.scale;
                self.scale_weight = b.scale_weight;
            }
        }
    }
}
impl<T: QuatScalar> MulAssign<T> for DualQuaternionBase<T> {
    fn mul_assign(&mut self, t: T) {
        debug_assert!(t >= T::ZERO);
        self.quat *= t;
        self.trans *= t;
        self.quat_weight = self.quat_weight * t;
        if self.scale_weight > T::ZERO {
            for col in &mut self.scale { for v in col { *v = *v * t; } }
            self.scale_weight = self.scale_weight * t;
        }
    }
}
/// Original: `math::normalize(DualQuaternion)`.
pub fn normalize_dual<T: QuatScalar>(dual_quat: DualQuaternionBase<T>) -> DualQuaternionBase<T> {
    let norm = dot(dual_quat.quat, dual_quat.quat).sqrt();
    if norm == T::ZERO { return DualQuaternionBase::identity(); }
    let inv = T::ONE / norm;
    let mut dq = dual_quat;
    dq.quat = dq.quat * inv;
    dq.trans = dq.trans * inv;
    if dq.scale_weight > T::ZERO {
        let missing = dq.quat_weight - dq.scale_weight;
        if missing > T::ZERO {
            for i in 0..4 { dq.scale[i][i] = dq.scale[i][i] + missing; }
        }
        let s = T::ONE / dq.quat_weight;
        for col in &mut dq.scale { for v in col { *v = *v * s; } }
        dq.scale_weight = T::ONE;
    }
    dq.quat_weight = T::ONE;
    dq
}
/// Original: `math::transform_point(DualQuaternion, Vec3)` (no crazy-space output).
pub fn transform_point_dual<T: QuatScalar>(dq: &DualQuaternionBase<T>, point: [T; 3]) -> [T; 3] {
    let (w0, x0, y0, z0) = (dq.quat.w, dq.quat.x, dq.quat.y, dq.quat.z);
    let (we, xe, ye, ze) = (dq.trans.w, dq.trans.x, dq.trans.y, dq.trans.z);
    let two = c::<T>(2.0);
    let t = [two * (-we * x0 + xe * w0 - ye * z0 + ze * y0),
             two * (-we * y0 + xe * z0 + ye * w0 - ze * x0),
             two * (-we * z0 - xe * y0 + ye * x0 + ze * w0)];
    let mut result = point;
    if dq.scale_weight != T::ZERO {
        let mut out = [T::ZERO; 3];
        for c in 0..3 { for r in 0..3 {
            out[r] = out[r] + dq.scale[c][r] * result[c]; } }
        for r in 0..3 { out[r] = out[r] + dq.scale[3][r]; }
        result = out;
    }
    let rotated = transform_point(dq.quat, result);
    [rotated[0] + t[0], rotated[1] + t[1], rotated[2] + t[2]]
}
/// Original: `math::to_dual_quaternion(mat, basemat)` — orthonormal path only
/// (see header note); matrices are column-major `[[T;4];4]`, `mat * basemat` applied.
pub fn to_dual_quaternion<T: QuatScalar>(mat: [[T; 4]; 4], basemat: [[T; 4]; 4])
    -> DualQuaternionBase<T> {
    let mut base_rs = [[T::ZERO; 4]; 4];
    for c in 0..4 { for r in 0..4 {
        let mut acc = T::ZERO;
        for k in 0..4 { acc = acc + mat[k][r] * basemat[c][k]; }
        base_rs[c][r] = acc;
    } }
    let q = quat_from_mat3([[base_rs[0][0], base_rs[0][1], base_rs[0][2]],
                            [base_rs[1][0], base_rs[1][1], base_rs[1][2]],
                            [base_rs[2][0], base_rs[2][1], base_rs[2][2]]]);
    let t = [base_rs[3][0], base_rs[3][1], base_rs[3][2]];
    let half = c::<T>(0.5);
    let d = QuaternionBase::new(
        -half * (t[0] * q.x + t[1] * q.y + t[2] * q.z),
        half * (t[0] * q.w + t[1] * q.z - t[2] * q.y),
        half * (-t[0] * q.z + t[1] * q.w + t[2] * q.x),
        half * (t[0] * q.y - t[1] * q.x + t[2] * q.w));
    DualQuaternionBase::new(q, d)
}
fn quat_from_mat3<T: QuatScalar>(m: [[T; 3]; 3]) -> QuaternionBase<T> {
    // m[col][row]; trace-based conversion, normalized.
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > T::ZERO {
        let s = (trace + T::ONE).sqrt() * c::<T>(2.0);
        QuaternionBase::new(c::<T>(0.25) * s, (m[1][2] - m[2][1]) / s,
                            (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s)
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (T::ONE + m[0][0] - m[1][1] - m[2][2]).sqrt() * c::<T>(2.0);
        QuaternionBase::new((m[1][2] - m[2][1]) / s, c::<T>(0.25) * s,
                            (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s)
    } else if m[1][1] > m[2][2] {
        let s = (T::ONE + m[1][1] - m[0][0] - m[2][2]).sqrt() * c::<T>(2.0);
        QuaternionBase::new((m[2][0] - m[0][2]) / s, (m[1][0] + m[0][1]) / s,
                            c::<T>(0.25) * s, (m[2][1] + m[1][2]) / s)
    } else {
        let s = (T::ONE + m[2][2] - m[0][0] - m[1][1]).sqrt() * c::<T>(2.0);
        QuaternionBase::new((m[0][1] - m[1][0]) / s, (m[2][0] + m[0][2]) / s,
                            (m[2][1] + m[1][2]) / s, c::<T>(0.25) * s)
    };
    normalize(q)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rotation_and_slerp() {
        let q = to_quaternion([0.0, 0.0, 1.0], std::f32::consts::FRAC_PI_2);
        let v = transform_point(q, [1.0, 0.0, 0.0]);
        assert!(v[0].abs() < 1e-6 && (v[1] - 1.0).abs() < 1e-6);
        let half = interpolate(Quaternion::identity(), q, 0.5);
        assert!((half.twist_angle(Axis::Z) - std::f32::consts::FRAC_PI_4).abs() < 1e-6);
        assert!(is_equal(q * invert_normalized(q), Quaternion::identity(), 1e-6));
    }
    #[test] fn expmap_round_trip() {
        let e = [0.1, -0.2, 0.3];
        let back = Quaternion::from_expmap(e).expmap();
        for i in 0..3 { assert!((back[i] - e[i]).abs() < 1e-6); }
    }
    #[test] fn dual_translation() {
        let mut mat = [[0.0; 4]; 4];
        for i in 0..4 { mat[i][i] = 1.0; }
        mat[3] = [1.0, 2.0, 3.0, 1.0];
        let mut ident = [[0.0; 4]; 4];
        for i in 0..4 { ident[i][i] = 1.0; }
        let dq = normalize_dual(to_dual_quaternion(mat, ident));
        assert_eq!(transform_point_dual(&dq, [0.0, 0.0, 0.0]), [1.0, 2.0, 3.0]);
    }
}

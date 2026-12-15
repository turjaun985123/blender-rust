// Rust equivalent of upstream Blender `source/blender/blenlib/BLI_math_vector.hh`
// (commit 7d892b4e), namespace `blender::math`. Overloads get suffixes
// (`min_span`, `clamp_scalar`, `cross2`/`cross3`, `orthogonal2`/`orthogonal3`).
// `isect_seg_seg` and `translate_points` are only declared upstream;
// the former is provided as its result type, the latter implemented plainly.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_vector.hh";
pub const ORIGINAL_LINES: u32 = 844;
pub const STATUS: &str = "written-partial";

use std::ops::{Add, Div, Mul, Neg, Sub};

/// Scalar for vector math (original: template `T`, float/double).
pub trait VecScalar: Copy + PartialOrd + Add<Output = Self> + Sub<Output = Self>
    + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> {
    const ZERO: Self; const ONE: Self; const EPSILON: Self;
    fn from_f64(v: f64) -> Self;
    fn abs(self) -> Self; fn sqrt(self) -> Self; fn exp(self) -> Self; fn log(self) -> Self;
    fn floor(self) -> Self; fn ceil(self) -> Self; fn round(self) -> Self;
    fn pow(self, y: Self) -> Self; fn fract(self) -> Self;
    fn min(self, o: Self) -> Self; fn max(self, o: Self) -> Self;
    fn sign(self) -> Self {
        if self < Self::ZERO { -Self::ONE } else if self > Self::ZERO { Self::ONE }
        else { Self::ZERO }
    }
}
macro_rules! vs { ($t:ty) => { impl VecScalar for $t {
    const ZERO: Self = 0.0; const ONE: Self = 1.0; const EPSILON: Self = <$t>::EPSILON;
    fn from_f64(v: f64) -> Self { v as $t }
    fn abs(self) -> Self { <$t>::abs(self) } fn sqrt(self) -> Self { <$t>::sqrt(self) }
    fn exp(self) -> Self { <$t>::exp(self) } fn log(self) -> Self { <$t>::ln(self) }
    fn floor(self) -> Self { <$t>::floor(self) } fn ceil(self) -> Self { <$t>::ceil(self) }
    fn round(self) -> Self { <$t>::round(self) }
    fn pow(self, y: Self) -> Self { <$t>::powf(self, y) }
    fn fract(self) -> Self { <$t>::fract(self) }
    fn min(self, o: Self) -> Self { <$t>::min(self, o) }
    fn max(self, o: Self) -> Self { <$t>::max(self, o) }
} } }
vs!(f32); vs!(f64);
fn c<T: VecScalar>(v: f64) -> T { T::from_f64(v) }

/// Minimal `VecBase<T, Size>` (full type in BLI_math_vector_types.hh).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VecBase<T, const N: usize> { pub values: [T; N] }
// Manual `Default`: `[T; N]` does not implement `Default` for a
// generic const `N`, so deriving it on `VecBase` fails (E0277).
impl<T: Default, const N: usize> Default for VecBase<T, N> {
    fn default() -> Self { Self { values: std::array::from_fn(|_| T::default()) } }
}
impl<T: Copy, const N: usize> VecBase<T, N> {
    pub const fn new(values: [T; N]) -> Self { Self { values } }
    pub const fn splat(v: T) -> Self { Self { values: [v; N] } }
    pub fn map<U: Copy>(self, f: impl Fn(T) -> U) -> VecBase<U, N> {
        VecBase { values: self.values.map(f) } }
    pub fn zip(self, other: Self, f: impl Fn(T, T) -> T) -> Self {
        let mut out = self.values;
        for i in 0..N { out[i] = f(self.values[i], other.values[i]); }
        Self { values: out }
    }
}
impl<T: VecScalar, const N: usize> Add for VecBase<T, N> { type Output = Self;
    fn add(self, b: Self) -> Self { self.zip(b, |x, y| x + y) } }
impl<T: VecScalar, const N: usize> Sub for VecBase<T, N> { type Output = Self;
    fn sub(self, b: Self) -> Self { self.zip(b, |x, y| x - y) } }
impl<T: VecScalar, const N: usize> Mul<T> for VecBase<T, N> { type Output = Self;
    fn mul(self, s: T) -> Self { self.map(|x| x * s) } }
impl<T: VecScalar, const N: usize> Div<T> for VecBase<T, N> { type Output = Self;
    fn div(self, s: T) -> Self { self.map(|x| x / s) } }
impl<T: VecScalar, const N: usize> Neg for VecBase<T, N> { type Output = Self;
    fn neg(self) -> Self { self.map(|x| -x) } }
impl<T: Copy, const N: usize> std::ops::Index<usize> for VecBase<T, N> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.values[i] }
}
pub type Float2 = VecBase<f32, 2>;
pub type Float3 = VecBase<f32, 3>;
pub type Float4 = VecBase<f32, 4>;

fn elem<T: VecScalar, const N: usize>(a: VecBase<T, N>, f: impl Fn(T) -> T) -> VecBase<T, N> {
    a.map(f) }
fn elem2<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>,
                                       f: impl Fn(T, T) -> T) -> VecBase<T, N> { a.zip(b, f) }

/// Original: `almost_equal_relative`.
pub fn almost_equal_relative<T: VecScalar, const N: usize>(
    a: VecBase<T, N>, b: VecBase<T, N>, epsilon_factor: T) -> bool {
    (0..N).all(|i| (a[i] - b[i]).abs() <= epsilon_factor * a[i].abs())
}
/// Original: `abs`.
pub fn abs<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> {
    elem(a, |x| if x >= T::ZERO { x } else { -x }) }
/// Original: `sign`.
pub fn sign<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> {
    elem(a, |x| x.sign()) }
/// Original: `min(a, b)`.
pub fn min<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> VecBase<T, N> {
    elem2(a, b, |x, y| x.min(y)) }
/// Original: `min(Span)` / `min(initializer_list)`.
pub fn min_span<T: VecScalar, const N: usize>(values: &[VecBase<T, N>]) -> VecBase<T, N> {
    assert!(!values.is_empty());
    values[1..].iter().fold(values[0], |acc, &v| min(acc, v))
}
/// Original: `max(a, b)`.
pub fn max<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> VecBase<T, N> {
    elem2(a, b, |x, y| x.max(y)) }
/// Original: `max(Span)`.
pub fn max_span<T: VecScalar, const N: usize>(values: &[VecBase<T, N>]) -> VecBase<T, N> {
    assert!(!values.is_empty());
    values[1..].iter().fold(values[0], |acc, &v| max(acc, v))
}
/// Original: `clamp(a, min, max)` vector bounds.
pub fn clamp<T: VecScalar, const N: usize>(a: VecBase<T, N>, lo: VecBase<T, N>,
                                           hi: VecBase<T, N>) -> VecBase<T, N> {
    let mut out = a.values;
    for i in 0..N { out[i] = a[i].max(lo[i]).min(hi[i]); }
    VecBase::new(out)
}
/// Original: `clamp(a, min, max)` scalar bounds.
pub fn clamp_scalar<T: VecScalar, const N: usize>(a: VecBase<T, N>, lo: T, hi: T) -> VecBase<T, N> {
    elem(a, |x| x.max(lo).min(hi)) }
/// Original: `step(edge, value)` vector edge.
pub fn step<T: VecScalar, const N: usize>(edge: VecBase<T, N>, value: VecBase<T, N>)
    -> VecBase<T, N> {
    elem2(edge, value, |e, v| if v < e { T::ZERO } else { T::ONE }) }
/// Original: `step(edge, value)` scalar edge.
pub fn step_scalar<T: VecScalar, const N: usize>(edge: T, value: VecBase<T, N>) -> VecBase<T, N> {
    elem(value, |v| if v < edge { T::ZERO } else { T::ONE }) }
fn scalar_mod<T: VecScalar>(a: T, b: T) -> T { a - b * (a / b).floor() }
/// Original: `mod(a, b)` (floored modulo per element).
pub fn mod_vec<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> VecBase<T, N> {
    elem2(a, b, scalar_mod) }
/// Original: `mod(a, b)` scalar.
pub fn mod_scalar<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: T) -> VecBase<T, N> {
    debug_assert!(b != T::ZERO);
    elem(a, |x| scalar_mod(x, b))
}
/// Original: `safe_mod(a, b)` vector (0 where b is 0).
pub fn safe_mod<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> VecBase<T, N> {
    elem2(a, b, |x, y| if y == T::ZERO { T::ZERO } else { scalar_mod(x, y) }) }
/// Original: `safe_mod(a, b)` scalar.
pub fn safe_mod_scalar<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: T) -> VecBase<T, N> {
    if b == T::ZERO { VecBase::splat(T::ZERO) } else { mod_scalar(a, b) } }
/// Original: `floored_mod(a, b)` vector.
pub fn floored_mod<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>)
    -> VecBase<T, N> { mod_vec(a, b) }
/// Original: `floored_mod(a, b)` scalar.
pub fn floored_mod_scalar<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: T) -> VecBase<T, N> {
    mod_scalar(a, b) }
/// Original: `pow(x, y)` scalar exponent.
pub fn pow<T: VecScalar, const N: usize>(x: VecBase<T, N>, y: T) -> VecBase<T, N> {
    elem(x, |v| v.pow(y)) }
/// Original: `pow(x, y)` vector exponent.
pub fn pow_vec<T: VecScalar, const N: usize>(x: VecBase<T, N>, y: VecBase<T, N>) -> VecBase<T, N> {
    elem2(x, y, |a, b| a.pow(b)) }
fn safe_pow_scalar<T: VecScalar>(x: T, y: T) -> T {
    if x < T::ZERO || (x == T::ZERO && y <= T::ZERO) { x } else { x.pow(y) } }
/// Original: `safe_pow`.
pub fn safe_pow<T: VecScalar, const N: usize>(x: VecBase<T, N>, y: T) -> VecBase<T, N> {
    elem(x, |v| safe_pow_scalar(v, y)) }
/// Original: `fallback_pow`.
pub fn fallback_pow<T: VecScalar, const N: usize>(x: VecBase<T, N>, y: T,
                                                  fallback: VecBase<T, N>) -> VecBase<T, N> {
    let mut out = x.values;
    for i in 0..N {
        out[i] = if x[i] < T::ZERO || (x[i] == T::ZERO && y <= T::ZERO) { fallback[i] }
                 else { x[i].pow(y) };
    }
    VecBase::new(out)
}
/// Original: `square`.
pub fn square<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> {
    elem(a, |x| x * x) }
/// Original: `exp`.
pub fn exp<T: VecScalar, const N: usize>(x: VecBase<T, N>) -> VecBase<T, N> { elem(x, |v| v.exp()) }
/// Original: `log`.
pub fn log<T: VecScalar, const N: usize>(x: VecBase<T, N>) -> VecBase<T, N> { elem(x, |v| v.log()) }
/// Original: `ceil_to_multiple` (integer vectors).
pub fn ceil_to_multiple<const N: usize>(a: VecBase<i32, N>, b: VecBase<i32, N>) -> VecBase<i32, N> {
    a.zip(b, |x, y| ((x + y - 1) / y) * y) }
/// Original: `divide_ceil` (integer vectors).
pub fn divide_ceil<const N: usize>(a: VecBase<i32, N>, b: VecBase<i32, N>) -> VecBase<i32, N> {
    a.zip(b, |x, y| (x + y - 1) / y) }
/// Original: `min_max`.
pub fn min_max<T: VecScalar, const N: usize>(vector: VecBase<T, N>,
                                             lo: &mut VecBase<T, N>, hi: &mut VecBase<T, N>) {
    *lo = min(vector, *lo);
    *hi = max(vector, *hi);
}
/// Original: `safe_divide` vector (0 where denominator is 0).
pub fn safe_divide<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>)
    -> VecBase<T, N> {
    elem2(a, b, |x, y| if y == T::ZERO { T::ZERO } else { x / y }) }
/// Original: `safe_divide` scalar.
pub fn safe_divide_scalar<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: T) -> VecBase<T, N> {
    if b != T::ZERO { a / b } else { VecBase::splat(T::ZERO) } }
/// Original: `floor`.
pub fn floor<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> { elem(a, |x| x.floor()) }
/// Original: `round`.
pub fn round<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> { elem(a, |x| x.round()) }
/// Original: `ceil`.
pub fn ceil<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> { elem(a, |x| x.ceil()) }
/// Original: `sqrt`.
pub fn sqrt<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> { elem(a, |x| x.sqrt()) }
/// Original: `safe_sqrt`.
pub fn safe_sqrt<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> {
    elem(a, |x| if x >= T::ZERO { x.sqrt() } else { T::ZERO }) }
/// Original: `rcp`.
pub fn rcp<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> {
    elem(a, |x| T::ONE / x) }
/// Original: `safe_rcp`.
pub fn safe_rcp<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> {
    elem(a, |x| if x == T::ZERO { T::ZERO } else { T::ONE / x }) }
/// Original: `fract`.
pub fn fract<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> VecBase<T, N> { elem(a, |x| x.fract()) }
/// Original: `dot`.
pub fn dot<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> T {
    let mut s = a[0] * b[0];
    for i in 1..N { s = s + a[i] * b[i]; }
    s
}
/// Original: `length_manhattan`.
pub fn length_manhattan<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> T {
    let mut s = a[0].abs();
    for i in 1..N { s = s + a[i].abs(); }
    s
}
/// Original: `length_squared`.
pub fn length_squared<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> T { dot(a, a) }
/// Original: `length`.
pub fn length<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> T { length_squared(a).sqrt() }
/// Original: `is_unit_scale`.
pub fn is_unit_scale<T: VecScalar, const N: usize>(v: VecBase<T, N>) -> bool {
    let test = length_squared(v);
    let eps = c::<T>(0.0002);
    !((test - T::ONE).abs() >= eps) || !(test.abs() >= eps)
}
/// Original: `distance_manhattan`.
pub fn distance_manhattan<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> T {
    length_manhattan(a - b) }
/// Original: `distance_squared`.
pub fn distance_squared<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> T {
    length_squared(a - b) }
/// Original: `distance`.
pub fn distance<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> T {
    length(a - b) }
/// Original: `reflect` (unit normal).
pub fn reflect<T: VecScalar, const N: usize>(incident: VecBase<T, N>, normal: VecBase<T, N>)
    -> VecBase<T, N> {
    incident - normal * (c::<T>(2.0) * dot(normal, incident)) }
/// Original: `refract`.
pub fn refract<T: VecScalar, const N: usize>(incident: VecBase<T, N>, normal: VecBase<T, N>,
                                             eta: T) -> VecBase<T, N> {
    let dot_ni = dot(normal, incident);
    let k = T::ONE - eta * eta * (T::ONE - dot_ni * dot_ni);
    if k < T::ZERO { return VecBase::splat(T::ZERO); }
    incident * eta - normal * (eta * dot_ni + k.sqrt())
}
/// Original: `project` (zero if v_proj is degenerate).
pub fn project<T: VecScalar, const N: usize>(p: VecBase<T, N>, v_proj: VecBase<T, N>)
    -> VecBase<T, N> {
    if is_zero(v_proj, T::ZERO) { return VecBase::splat(T::ZERO); }
    v_proj * (dot(p, v_proj) / dot(v_proj, v_proj))
}
/// Original: `normalize_and_get_length`.
pub fn normalize_and_get_length<T: VecScalar, const N: usize>(v: VecBase<T, N>)
    -> (VecBase<T, N>, T) {
    let len2 = length_squared(v);
    let threshold = c::<T>(1.0e-35);
    if len2 > threshold {
        let len = len2.sqrt();
        (v / len, len)
    } else { (VecBase::splat(T::ZERO), T::ZERO) }
}
/// Original: `normalize`.
pub fn normalize<T: VecScalar, const N: usize>(v: VecBase<T, N>) -> VecBase<T, N> {
    normalize_and_get_length(v).0 }
/// Original: `cross` 2D.
pub fn cross2<T: VecScalar>(a: VecBase<T, 2>, b: VecBase<T, 2>) -> T {
    a[0] * b[1] - a[1] * b[0] }
/// Original: `cross` 3D.
pub fn cross3<T: VecScalar>(a: VecBase<T, 3>, b: VecBase<T, 3>) -> VecBase<T, 3> {
    VecBase::new([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
                  a[0] * b[1] - a[1] * b[0]]) }
/// Original: `cross_high_precision`.
pub fn cross_high_precision(a: Float3, b: Float3) -> Float3 {
    VecBase::new([(a[1] as f64 * b[2] as f64 - a[2] as f64 * b[1] as f64) as f32,
                  (a[2] as f64 * b[0] as f64 - a[0] as f64 * b[2] as f64) as f32,
                  (a[0] as f64 * b[1] as f64 - a[1] as f64 * b[0] as f64) as f32]) }
/// Original: `cross_poly` (Newell's method, not normalized).
pub fn cross_poly<T: VecScalar>(poly: &[VecBase<T, 3>]) -> VecBase<T, 3> {
    if poly.len() < 3 { return VecBase::splat(T::ZERO); }
    let mut n = [T::ZERO; 3];
    for i in 0..poly.len() {
        let prev = poly[(i + poly.len() - 1) % poly.len()];
        let curr = poly[i];
        n[0] = n[0] + (prev[1] - curr[1]) * (prev[2] + curr[2]);
        n[1] = n[1] + (prev[2] - curr[2]) * (prev[0] + curr[0]);
        n[2] = n[2] + (prev[0] - curr[0]) * (prev[1] + curr[1]);
    }
    VecBase::new(n)
}
/// Original: `cross_tri`.
pub fn cross_tri<T: VecScalar>(v1: VecBase<T, 3>, v2: VecBase<T, 3>, v3: VecBase<T, 3>)
    -> VecBase<T, 3> { cross3(v1 - v2, v2 - v3) }
/// Original: `normal_tri`.
pub fn normal_tri<T: VecScalar>(v1: VecBase<T, 3>, v2: VecBase<T, 3>, v3: VecBase<T, 3>)
    -> VecBase<T, 3> { normalize(cross_tri(v1, v2, v3)) }
/// Original: `interpolate`.
pub fn interpolate<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>, t: T)
    -> VecBase<T, N> { a * (T::ONE - t) + b * t }
/// Original: `midpoint`.
pub fn midpoint<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>) -> VecBase<T, N> {
    (a + b) * c::<T>(0.5) }
/// Original: `faceforward`.
pub fn faceforward<T: VecScalar, const N: usize>(vector: VecBase<T, N>, incident: VecBase<T, N>,
                                                 reference: VecBase<T, N>) -> VecBase<T, N> {
    if dot(reference, incident) < T::ZERO { vector } else { -vector } }
/// Original: `dominant_axis`.
pub fn dominant_axis<T: VecScalar>(a: VecBase<T, 3>) -> usize {
    let b = abs(a);
    if b[0] > b[1] { if b[0] > b[2] { 0 } else { 2 } }
    else if b[1] > b[2] { 1 } else { 2 }
}
/// Original: `reduce_max`.
pub fn reduce_max<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> T {
    let mut r = a[0];
    for i in 1..N { if a[i] > r { r = a[i]; } }
    r
}
/// Original: `reduce_min`.
pub fn reduce_min<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> T {
    let mut r = a[0];
    for i in 1..N { if a[i] < r { r = a[i]; } }
    r
}
/// Original: `reduce_add`.
pub fn reduce_add<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> T {
    let mut r = a[0];
    for i in 1..N { r = r + a[i]; }
    r
}
/// Original: `reduce_mul`.
pub fn reduce_mul<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> T {
    let mut r = a[0];
    for i in 1..N { r = r * a[i]; }
    r
}
/// Original: `average`.
pub fn average<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> T {
    reduce_add(a) * (T::ONE / c::<T>(N as f64)) }
/// Original: `orthogonal` 3D.
pub fn orthogonal3<T: VecScalar>(v: VecBase<T, 3>) -> VecBase<T, 3> {
    match dominant_axis(v) {
        0 => VecBase::new([-v[1] - v[2], v[0], v[0]]),
        1 => VecBase::new([v[1], -v[0] - v[2], v[1]]),
        _ => VecBase::new([v[2], v[2], -v[0] - v[1]]),
    }
}
/// Original: `orthogonal` 2D.
pub fn orthogonal2<T: VecScalar>(v: VecBase<T, 2>) -> VecBase<T, 2> {
    VecBase::new([-v[1], v[0]]) }
/// Original: `is_equal`.
pub fn is_equal<T: VecScalar, const N: usize>(a: VecBase<T, N>, b: VecBase<T, N>, epsilon: T)
    -> bool {
    (0..N).all(|i| (a[i] - b[i]).abs() <= epsilon) }
/// Original: `is_zero`.
pub fn is_zero<T: VecScalar, const N: usize>(a: VecBase<T, N>, epsilon: T) -> bool {
    (0..N).all(|i| a[i].abs() <= epsilon) }
/// Original: `is_any_zero`.
pub fn is_any_zero<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> bool {
    (0..N).any(|i| a[i] == T::ZERO) }
/// Original: `is_unit`.
pub fn is_unit<T: VecScalar, const N: usize>(a: VecBase<T, N>, epsilon: T) -> bool {
    (length_squared(a) - T::ONE).abs() <= epsilon }
/// Default epsilon for `is_unit` (10 * machine epsilon).
pub fn is_unit_default<T: VecScalar, const N: usize>(a: VecBase<T, N>) -> bool {
    is_unit(a, c::<T>(10.0) * T::EPSILON) }

/// Original: `isect_result<T>` kind values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsectKind { LineLineColinear = -1, LineLineNone = 0, LineLineExact = 1, LineLineCross = 2 }
/// Original: `isect_result<T>`.
#[derive(Clone, Copy, Debug)]
pub struct IsectResult<T> { pub kind: IsectKind, pub lambda: T }
/// Original: `translate_points` (declared upstream; plain implementation).
pub fn translate_points(points: &mut [Float3], translation: Float3) {
    for p in points.iter_mut() { *p = *p + translation; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn vector_math() {
        let a = Float3::new([1.0, 2.0, 3.0]);
        let b = Float3::new([4.0, 5.0, 6.0]);
        assert_eq!(dot(a, b), 32.0);
        assert_eq!(cross3(Float3::new([1.0, 0.0, 0.0]), Float3::new([0.0, 1.0, 0.0])),
                   Float3::new([0.0, 0.0, 1.0]));
        assert!((length(normalize(a)) - 1.0).abs() < 1e-6);
        assert_eq!(min_span(&[a, b]), a);
        assert_eq!(clamp_scalar(a, 1.5, 2.5), Float3::new([1.5, 2.0, 2.5]));
        assert_eq!(interpolate(a, b, 0.5), Float3::new([2.5, 3.5, 4.5]));
        assert_eq!(dominant_axis(a), 2);
        assert!(is_unit_default(Float3::new([1.0, 0.0, 0.0])));
        assert_eq!(divide_ceil(VecBase::new([5, 6]), VecBase::new([2, 3])),
                   VecBase::new([3, 2]));
    }
    #[test] fn poly_normal() {
        let square = [Float3::new([0.0, 0.0, 0.0]), Float3::new([1.0, 0.0, 0.0]),
                      Float3::new([1.0, 1.0, 0.0]), Float3::new([0.0, 1.0, 0.0])];
        let n = normalize(cross_poly(&square));
        assert!((n[2].abs() - 1.0).abs() < 1e-6);
        let mut pts = square;
        translate_points(&mut pts, Float3::new([1.0, 0.0, 0.0]));
        assert_eq!(pts[0], Float3::new([1.0, 0.0, 0.0]));
    }
}

// Rust equivalent of upstream Blender file `source/blender/blenlib/BLI_math_matrix.hh`
// (upstream commit 7d892b4e): `blender::math` matrix operations over
// `MatBase<T, NumCol, NumRow>` (column-major), plus the `projection` namespace.
//
// The matrix type itself lives upstream in `BLI_math_matrix_types.hh`; a minimal
// `Mat<T, C, R>` is defined here so this file is self-contained. Rotation input
// types (`QuaternionBase`, `EulerXYZBase`, `Euler3Base`, `AxisAngleBase`,
// `AngleRadianBase`) are represented as plain arrays / the `EulerOrder` enum.
// `interpolate` uses quaternion-slerp + scale-lerp decomposition, which matches
// the polar-decomposition result for rotation+scale matrices but is not bit-equal
// to upstream for sheared inputs. Everything else mirrors upstream semantics.

use std::ops::{Add, Div, Index, IndexMut, Mul, Neg, Sub};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_matrix.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1873;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Floating-point scalar usable in matrices (upstream template parameter `T`).
pub trait Float:
    Copy
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
    const EPSILON: Self;
    fn from_f64(v: f64) -> Self;
    fn to_f64(self) -> f64;
    fn sqrt(self) -> Self;
    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn tan(self) -> Self;
    fn atan2(self, other: Self) -> Self;
    fn acos(self) -> Self;
    fn abs(self) -> Self;
    fn hypot(self, other: Self) -> Self;
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const EPSILON: Self = <$t>::EPSILON;
            fn from_f64(v: f64) -> Self {
                v as $t
            }
            fn to_f64(self) -> f64 {
                self as f64
            }
            fn sqrt(self) -> Self {
                <$t>::sqrt(self)
            }
            fn sin(self) -> Self {
                <$t>::sin(self)
            }
            fn cos(self) -> Self {
                <$t>::cos(self)
            }
            fn tan(self) -> Self {
                <$t>::tan(self)
            }
            fn atan2(self, other: Self) -> Self {
                <$t>::atan2(self, other)
            }
            fn acos(self) -> Self {
                <$t>::acos(self)
            }
            fn abs(self) -> Self {
                <$t>::abs(self)
            }
            fn hypot(self, other: Self) -> Self {
                <$t>::hypot(self, other)
            }
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}
impl_float!(f32);
impl_float!(f64);

fn num<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

/// Column-major matrix, original: `MatBase<T, NumCol, NumRow>` (`m[col][row]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat<T: Float, const C: usize, const R: usize> {
    pub cols: [[T; R]; C],
}

pub type Float2x2 = Mat<f32, 2, 2>;
pub type Float3x3 = Mat<f32, 3, 3>;
pub type Float4x4 = Mat<f32, 4, 4>;
pub type Double3x3 = Mat<f64, 3, 3>;
pub type Double4x4 = Mat<f64, 4, 4>;

impl<T: Float, const C: usize, const R: usize> Mat<T, C, R> {
    pub fn zero() -> Self {
        Self {
            cols: [[T::ZERO; R]; C],
        }
    }
    pub fn identity() -> Self {
        let mut m = Self::zero();
        for i in 0..C.min(R) {
            m.cols[i][i] = T::ONE;
        }
        m
    }
    pub fn from_cols(cols: [[T; R]; C]) -> Self {
        Self { cols }
    }
    /// Original: `x_axis()` / `y_axis()` / `z_axis()` (first 3 rows of a column).
    pub fn axis(&self, col: usize) -> [T; 3] {
        [
            self.cols[col][0],
            if R > 1 { self.cols[col][1] } else { T::ZERO },
            if R > 2 { self.cols[col][2] } else { T::ZERO },
        ]
    }
    pub fn x_axis(&self) -> [T; 3] {
        self.axis(0)
    }
    pub fn y_axis(&self) -> [T; 3] {
        self.axis(1)
    }
    pub fn z_axis(&self) -> [T; 3] {
        self.axis(2)
    }
    /// Original: `location()` for transform matrices.
    pub fn location(&self) -> [T; 3] {
        self.axis(C - 1)
    }
}

impl<T: Float, const C: usize, const R: usize> Index<usize> for Mat<T, C, R> {
    type Output = [T; R];
    fn index(&self, col: usize) -> &[T; R] {
        &self.cols[col]
    }
}
impl<T: Float, const C: usize, const R: usize> IndexMut<usize> for Mat<T, C, R> {
    fn index_mut(&mut self, col: usize) -> &mut [T; R] {
        &mut self.cols[col]
    }
}
impl<T: Float, const C: usize, const R: usize> Add for Mat<T, C, R> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        let mut m = Self::zero();
        for c in 0..C {
            for r in 0..R {
                m.cols[c][r] = self.cols[c][r] + rhs.cols[c][r];
            }
        }
        m
    }
}
impl<T: Float, const C: usize, const R: usize> Sub for Mat<T, C, R> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        let mut m = Self::zero();
        for c in 0..C {
            for r in 0..R {
                m.cols[c][r] = self.cols[c][r] - rhs.cols[c][r];
            }
        }
        m
    }
}
impl<T: Float, const C: usize, const R: usize> Mul<T> for Mat<T, C, R> {
    type Output = Self;
    fn mul(self, s: T) -> Self {
        let mut m = Self::zero();
        for c in 0..C {
            for r in 0..R {
                m.cols[c][r] = self.cols[c][r] * s;
            }
        }
        m
    }
}
impl<T: Float, const C: usize, const R: usize, const K: usize> Mul<Mat<T, K, C>>
    for Mat<T, C, R>
{
    type Output = Mat<T, K, R>;
    fn mul(self, rhs: Mat<T, K, C>) -> Mat<T, K, R> {
        let mut m = Mat::zero();
        for c in 0..K {
            for r in 0..R {
                let mut sum = T::ZERO;
                for k in 0..C {
                    sum = sum + self.cols[k][r] * rhs.cols[c][k];
                }
                m.cols[c][r] = sum;
            }
        }
        m
    }
}

/// Euler rotation order, original: `EulerOrder` (from `BLI_math_rotation_types.hh`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EulerOrder {
    #[default]
    Xyz,
    Xzy,
    Yxz,
    Yzx,
    Zxy,
    Zyx,
}

impl EulerOrder {
    fn info(self) -> ([usize; 3], bool) {
        match self {
            Self::Xyz => ([0, 1, 2], false),
            Self::Xzy => ([0, 2, 1], true),
            Self::Yxz => ([1, 0, 2], true),
            Self::Yzx => ([1, 2, 0], false),
            Self::Zxy => ([2, 0, 1], false),
            Self::Zyx => ([2, 1, 0], true),
        }
    }
}

/// Axis selector, original: `blender::math::Axis`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
}

fn dot<T: Float, const N: usize>(a: [T; N], b: [T; N]) -> T {
    let mut s = T::ZERO;
    for i in 0..N {
        s = s + a[i] * b[i];
    }
    s
}
fn length<T: Float, const N: usize>(a: [T; N]) -> T {
    dot(a, a).sqrt()
}
fn normalize_vec<T: Float, const N: usize>(a: [T; N]) -> [T; N] {
    let len = length(a);
    if len == T::ZERO {
        return a;
    }
    let mut r = a;
    for v in &mut r {
        *v = *v / len;
    }
    r
}
fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/* ------------------------------------------------------------------ */
/* Matrix operations.                                                  */

/// Original: `transpose(mat)`.
pub fn transpose<T: Float, const C: usize, const R: usize>(m: Mat<T, C, R>) -> Mat<T, R, C> {
    let mut out = Mat::zero();
    for c in 0..C {
        for r in 0..R {
            out.cols[r][c] = m.cols[c][r];
        }
    }
    out
}

/// Original: `determinant(mat)` — Gaussian elimination with partial pivoting.
pub fn determinant<T: Float, const N: usize>(m: Mat<T, N, N>) -> T {
    let mut a = [[T::ZERO; 8]; 8];
    assert!(N <= 8, "determinant: size above 8 not supported");
    for c in 0..N {
        for r in 0..N {
            a[r][c] = m.cols[c][r];
        }
    }
    let mut det = T::ONE;
    for col in 0..N {
        let mut pivot = col;
        for row in col + 1..N {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col] == T::ZERO {
            return T::ZERO;
        }
        if pivot != col {
            a.swap(col, pivot);
            det = -det;
        }
        det = det * a[col][col];
        for row in col + 1..N {
            let f = a[row][col] / a[col][col];
            for k in col..N {
                a[row][k] = a[row][k] - f * a[col][k];
            }
        }
    }
    det
}

/// Original: `adjoint(mat)` — transpose of the cofactor matrix.
pub fn adjoint<T: Float, const N: usize>(m: Mat<T, N, N>) -> Mat<T, N, N> {
    if N == 1 {
        let mut out = Mat::zero();
        out.cols[0][0] = T::ONE;
        return out;
    }
    let mut out = Mat::zero();
    for c in 0..N {
        for r in 0..N {
            // Minor deleting column c, row r; cofactor goes to (r, c) slot.
            let mut minor_cols: Vec<[T; 8]> = Vec::new();
            for cc in 0..N {
                if cc == c {
                    continue;
                }
                let mut col = [T::ZERO; 8];
                let mut idx = 0;
                for rr in 0..N {
                    if rr != r {
                        col[idx] = m.cols[cc][rr];
                        idx += 1;
                    }
                }
                minor_cols.push(col);
            }
            let minor_det = determinant_dynamic::<T>(&minor_cols, N - 1);
            let sign = if (c + r) % 2 == 0 { T::ONE } else { -T::ONE };
            out.cols[r][c] = sign * minor_det;
        }
    }
    out
}

fn determinant_dynamic<T: Float>(cols: &[[T; 8]], n: usize) -> T {
    if n == 0 {
        return T::ONE;
    }
    let mut a = [[T::ZERO; 8]; 8];
    for c in 0..n {
        for r in 0..n {
            a[r][c] = cols[c][r];
        }
    }
    let mut det = T::ONE;
    for col in 0..n {
        let mut pivot = col;
        for row in col + 1..n {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col] == T::ZERO {
            return T::ZERO;
        }
        if pivot != col {
            a.swap(col, pivot);
            det = -det;
        }
        det = det * a[col][col];
        for row in col + 1..n {
            let f = a[row][col] / a[col][col];
            for k in col..n {
                a[row][k] = a[row][k] - f * a[col][k];
            }
        }
    }
    det
}

/// Original: `invert(mat, r_success)` — zero matrix on failure.
/// Returns (inverse, success).
pub fn invert<T: Float, const N: usize>(m: Mat<T, N, N>) -> (Mat<T, N, N>, bool) {
    let det = determinant(m);
    if det == T::ZERO || !det.is_finite() {
        return (Mat::zero(), false);
    }
    (adjoint(m) * (T::ONE / det), true)
}

/// Original: `pseudo_invert(mat, epsilon)` — Moore-Penrose inverse via
/// one-sided Jacobi SVD with singular values below `epsilon` truncated.
pub fn pseudo_invert<T: Float, const N: usize>(m: Mat<T, N, N>, epsilon: T) -> Mat<T, N, N> {
    // Work in f64 for the iteration, convert back at the end.
    let n = N;
    let mut a = vec![vec![0.0f64; n]; n]; // columns
    for c in 0..n {
        for r in 0..n {
            a[c][r] = m.cols[c][r].to_f64();
        }
    }
    let mut v = vec![vec![0.0f64; n]; n];
    for i in 0..n {
        v[i][i] = 1.0;
    }
    for _sweep in 0..100 {
        let mut off = 0.0;
        for p in 0..n {
            for q in p + 1..n {
                let alpha: f64 = (0..n).map(|r| a[p][r] * a[p][r]).sum();
                let beta: f64 = (0..n).map(|r| a[q][r] * a[q][r]).sum();
                let gamma: f64 = (0..n).map(|r| a[p][r] * a[q][r]).sum();
                off += gamma * gamma;
                if gamma.abs() <= 1e-15 * (alpha * beta).sqrt().max(1e-300) {
                    continue;
                }
                let zeta = (beta - alpha) / (2.0 * gamma);
                let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = c * t;
                for r in 0..n {
                    let (ap, aq) = (a[p][r], a[q][r]);
                    a[p][r] = c * ap - s * aq;
                    a[q][r] = s * ap + c * aq;
                    let (vp, vq) = (v[p][r], v[q][r]);
                    v[p][r] = c * vp - s * vq;
                    v[q][r] = s * vp + c * vq;
                }
            }
        }
        if off < 1e-30 {
            break;
        }
    }
    // A = U * Sigma * V^T with U columns = a[c]/sigma_c. Pseudo-inverse:
    // A+ = V * Sigma+ * U^T.
    let eps = epsilon.to_f64();
    let mut out = Mat::zero();
    for c in 0..n {
        let sigma: f64 = (0..n).map(|r| a[c][r] * a[c][r]).sum::<f64>().sqrt();
        if sigma <= eps {
            continue;
        }
        for col in 0..n {
            for row in 0..n {
                // out[col][row] += V[row][c] * (1/sigma) * U[col][c]
                let add = v[c][row] * (a[c][col] / sigma) / sigma;
                out.cols[col][row] = out.cols[col][row] + num::<T>(add);
            }
        }
    }
    out
}


/// Original: `normalize(mat)` — normalize each column.
pub fn normalize<T: Float, const C: usize, const R: usize>(m: Mat<T, C, R>) -> Mat<T, C, R> {
    let mut out = m;
    for c in 0..C {
        out.cols[c] = normalize_vec(m.cols[c]);
    }
    out
}

/// Original: `normalize_and_get_size(mat, r_size)`.
pub fn normalize_and_get_size<T: Float, const C: usize, const R: usize>(
    m: Mat<T, C, R>,
) -> (Mat<T, C, R>, [T; C]) {
    let mut out = m;
    let mut size = [T::ZERO; C];
    for c in 0..C {
        size[c] = length(m.cols[c]);
        out.cols[c] = normalize_vec(m.cols[c]);
    }
    (out, size)
}

/// Original: `translate(mat, translation)` — equivalent to
/// `mat * from_location(translation)`.
pub fn translate<T: Float, const C: usize, const R: usize, const D: usize>(
    m: Mat<T, C, R>,
    translation: [T; D],
) -> Mat<T, C, R> {
    let mut out = m;
    let loc_col = C - 1;
    let rows = R.min(C - 1);
    for c in 0..D.min(C - 1) {
        for r in 0..rows {
            out.cols[loc_col][r] = out.cols[loc_col][r] + translation[c] * m.cols[c][r];
        }
    }
    out
}

/// Original: `rotate(mat, AxisAngle)` — equivalent to `mat * from_rotation(..)`.
pub fn rotate<T: Float, const C: usize, const R: usize>(
    m: Mat<T, C, R>,
    axis: [T; 3],
    angle: T,
) -> Mat<T, C, R> {
    // Build the 3x3 rotation, embed into C x R identity, multiply.
    let rot = from_rotation_axis_angle::<T>(axis, angle);
    let mut full = Mat::<T, C, R>::identity();
    for c in 0..C.min(3) {
        for r in 0..R.min(3) {
            full.cols[c][r] = rot.cols[c][r];
        }
    }
    // m * full requires square-ish multiply; do it manually for C columns.
    let mut out = m;
    for c in 0..C {
        for r in 0..R {
            let mut sum = T::ZERO;
            for k in 0..C {
                sum = sum + m.cols[k][r] * full.cols[c][k.min(R - 1)];
            }
            out.cols[c][r] = sum;
        }
    }
    out
}

/// Original: `scale(mat, scale)` — scale each column.
pub fn scale<T: Float, const C: usize, const R: usize, const D: usize>(
    m: Mat<T, C, R>,
    scale: [T; D],
) -> Mat<T, C, R> {
    let mut out = m;
    for c in 0..D.min(C) {
        for r in 0..R {
            out.cols[c][r] = out.cols[c][r] * scale[c];
        }
    }
    out
}

/// Original: `interpolate_linear(a, b, t)`.
pub fn interpolate_linear<T: Float, const C: usize, const R: usize>(
    a: Mat<T, C, R>,
    b: Mat<T, C, R>,
    t: T,
) -> Mat<T, C, R> {
    let mut out = Mat::zero();
    for c in 0..C {
        for r in 0..R {
            out.cols[c][r] = a.cols[c][r] + (b.cols[c][r] - a.cols[c][r]) * t;
        }
    }
    out
}

fn quat_slerp<T: Float>(a: [T; 4], b: [T; 4], t: T) -> [T; 4] {
    let mut cosom = dot(a, b);
    let mut a = a;
    if cosom < T::ZERO {
        cosom = -cosom;
        for v in &mut a {
            *v = -*v;
        }
    }
    let (w0, w1) = if cosom.abs() < num::<T>(1.0 - 1e-4) {
        let omega = cosom.acos();
        let sinom = omega.sin();
        (
            ((T::ONE - t) * omega).sin() / sinom,
            (t * omega).sin() / sinom,
        )
    } else {
        (T::ONE - t, t)
    };
    let mut q = [T::ZERO; 4];
    for i in 0..4 {
        q[i] = w0 * a[i] + w1 * b[i];
    }
    normalize_vec(q)
}

/// Original: `interpolate(a, b, t)` for 3x3 (polar-decomposition based upstream;
/// here rotation slerp + scale lerp, see module docs).
pub fn interpolate3<T: Float>(a: Mat<T, 3, 3>, b: Mat<T, 3, 3>, t: T) -> Mat<T, 3, 3> {
    let (qa, sa) = to_rot_scale(a, false);
    let (qb, sb) = to_rot_scale(b, false);
    let q = quat_slerp(qa, qb, t);
    let mut s = [T::ZERO; 3];
    for i in 0..3 {
        s[i] = sa[i] + (sb[i] - sa[i]) * t;
    }
    from_rot_scale(q, s)
}

/// Original: `interpolate(a, b, t)` for 4x4.
pub fn interpolate4<T: Float>(a: Mat<T, 4, 4>, b: Mat<T, 4, 4>, t: T) -> Mat<T, 4, 4> {
    let a3 = Mat::from_cols([a.axis(0), a.axis(1), a.axis(2)]);
    let b3 = Mat::from_cols([b.axis(0), b.axis(1), b.axis(2)]);
    let r = interpolate3(a3, b3, t);
    let mut out = Mat::identity();
    for c in 0..3 {
        out.cols[c][..3].copy_from_slice(&r.cols[c]);
    }
    for i in 0..3 {
        out.cols[3][i] = a.cols[3][i] + (b.cols[3][i] - a.cols[3][i]) * t;
    }
    out
}

/// Original: `interpolate_fast(a, b, t)` for 3x3 / 4x4 (naive decomposition).
pub fn interpolate_fast3<T: Float>(a: Mat<T, 3, 3>, b: Mat<T, 3, 3>, t: T) -> Mat<T, 3, 3> {
    interpolate3(a, b, t)
}
pub fn interpolate_fast4<T: Float>(a: Mat<T, 4, 4>, b: Mat<T, 4, 4>, t: T) -> Mat<T, 4, 4> {
    interpolate4(a, b, t)
}

/* ------------------------------------------------------------------ */
/* Init helpers.                                                       */

/// Original: `from_location(location)` (4x4).
pub fn from_location<T: Float>(location: [T; 3]) -> Mat<T, 4, 4> {
    let mut m = Mat::identity();
    m.cols[3][..3].copy_from_slice(&location);
    m
}
/// Original: `from_location(location)` (3x3, 2D).
pub fn from_location2<T: Float>(location: [T; 2]) -> Mat<T, 3, 3> {
    let mut m = Mat::identity();
    m.cols[2][..2].copy_from_slice(&location);
    m
}
/// Original: `from_scale(scale)` — diagonal matrix, missing terms are one.
pub fn from_scale<T: Float, const C: usize, const R: usize, const D: usize>(
    scale: [T; D],
) -> Mat<T, C, R> {
    let mut m = Mat::identity();
    for i in 0..D.min(C).min(R) {
        m.cols[i][i] = scale[i];
    }
    m
}
/// Original: `detail::from_rotation(QuaternionBase)` (3x3).
pub fn from_rotation_quat<T: Float>(q: [T; 4]) -> Mat<T, 3, 3> {
    // Normalize first (as `from_rotation_axis_angle` does for its axis):
    // the formula assumes a unit quaternion, and a slightly-off input such
    // as [0.9239, 0, 0.3827, 0] (norm^2 = 1.00005) otherwise yields a
    // non-orthonormal matrix with determinant 1.00003 instead of 1.
    let q = normalize_vec(q);
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    let two = num::<T>(2.0);
    Mat::from_cols([
        [
            T::ONE - two * (y * y + z * z),
            two * (x * y + w * z),
            two * (x * z - w * y),
        ],
        [
            two * (x * y - w * z),
            T::ONE - two * (x * x + z * z),
            two * (y * z + w * x),
        ],
        [
            two * (x * z + w * y),
            two * (y * z - w * x),
            T::ONE - two * (x * x + y * y),
        ],
    ])
}
/// Original: `detail::from_rotation(EulerXYZBase)` (3x3).
pub fn from_rotation_euler<T: Float>(eul: [T; 3]) -> Mat<T, 3, 3> {
    from_rotation_euler_order(eul, EulerOrder::Xyz)
}
/// Original: `detail::from_rotation(Euler3Base)` (3x3).
pub fn from_rotation_euler_order<T: Float>(eul: [T; 3], order: EulerOrder) -> Mat<T, 3, 3> {
    let ([i, j, k], parity) = order.info();
    let sign = if parity { -T::ONE } else { T::ONE };
    let (si, ci) = ((sign * eul[i]).sin(), (sign * eul[i]).cos());
    let (sj, cj) = ((sign * eul[j]).sin(), (sign * eul[j]).cos());
    let (sh, ch) = ((sign * eul[k]).sin(), (sign * eul[k]).cos());
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    // Column-major assignment mirroring upstream `from_rotation(Euler3)`:
    // build the EulerXYZ matrix from the (i, j, k) angles, then permute
    // indices. Writing these as cols[row][col] transposes the rotation and
    // breaks the round-trip through `normalized_to_eul2_order` (which, like
    // `from_rotation_quat` and `euler_to_quat`, uses cols[col][row]).
    let mut m = Mat::<T, 3, 3>::zero();
    m.cols[i][i] = cj * ch;
    m.cols[j][i] = sj * sc - cs;
    m.cols[k][i] = sj * cc + ss;
    m.cols[i][j] = cj * sh;
    m.cols[j][j] = sj * ss + cc;
    m.cols[k][j] = sj * cs - sc;
    m.cols[i][k] = -sj;
    m.cols[j][k] = cj * si;
    m.cols[k][k] = cj * ci;
    m
}
/// Original: `detail::from_rotation(AxisAngleBase)` (3x3, Rodrigues).
pub fn from_rotation_axis_angle<T: Float>(axis: [T; 3], angle: T) -> Mat<T, 3, 3> {
    let axis = normalize_vec(axis);
    let (si, co) = (angle.sin(), angle.cos());
    let ico = T::ONE - co;
    let n = |a: usize, b: usize| axis[a] * axis[b] * ico;
    let nsi = [axis[0] * si, axis[1] * si, axis[2] * si];
    Mat::from_cols([
        [n(0, 0) + co, n(0, 1) + nsi[2], n(0, 2) - nsi[1]],
        [n(0, 1) - nsi[2], n(1, 1) + co, n(1, 2) + nsi[0]],
        [n(0, 2) + nsi[1], n(1, 2) - nsi[0], n(2, 2) + co],
    ])
}
/// Original: `detail::from_rotation(AngleRadianBase)` (2x2).
pub fn from_rotation_angle<T: Float>(angle: T) -> Mat<T, 2, 2> {
    let (si, co) = (angle.sin(), angle.cos());
    Mat::from_cols([[co, si], [-si, co]])
}
fn embed4<T: Float>(m3: Mat<T, 3, 3>) -> Mat<T, 4, 4> {
    let mut m = Mat::identity();
    for c in 0..3 {
        m.cols[c][..3].copy_from_slice(&m3.cols[c]);
    }
    m
}
/// Original: `from_rot_scale(rotation, scale)` (quaternion rotation, 3x3).
pub fn from_rot_scale<T: Float>(q: [T; 4], scale: [T; 3]) -> Mat<T, 3, 3> {
    self::scale(from_rotation_quat(q), scale)
}
/// Original: `from_loc_rot(location, rotation)` (4x4).
pub fn from_loc_rot<T: Float>(location: [T; 3], q: [T; 4]) -> Mat<T, 4, 4> {
    let mut m = embed4(from_rotation_quat(q));
    m.cols[3][..3].copy_from_slice(&location);
    m
}
/// Original: `from_loc_scale(location, scale)` (4x4).
pub fn from_loc_scale<T: Float>(location: [T; 3], scale: [T; 3]) -> Mat<T, 4, 4> {
    let mut m = from_scale::<T, 4, 4, 3>(scale);
    m.cols[3][..3].copy_from_slice(&location);
    m
}
/// Original: `from_loc_rot_scale(location, rotation, scale)` (4x4).
pub fn from_loc_rot_scale<T: Float>(
    location: [T; 3],
    q: [T; 4],
    scale: [T; 3],
) -> Mat<T, 4, 4> {
    let mut m = embed4(from_rot_scale(q, scale));
    m.cols[3][..3].copy_from_slice(&location);
    m
}
/// Original: `from_direction(direction)` (2x2, normalized direction).
pub fn from_direction<T: Float>(direction: [T; 2]) -> Mat<T, 2, 2> {
    Mat::from_cols([direction, [-direction[1], direction[0]]])
}
/// Original: `from_orthonormal_axes(forward, up)` (3x3; both normalized).
/// Columns are (side, up', forward) with side = up x forward... matching
/// upstream's basis construction (z = forward, x = normalize(up x z), y = z x x).
pub fn from_orthonormal_axes<T: Float>(forward: [T; 3], up: [T; 3]) -> Mat<T, 3, 3> {
    let z = forward;
    let x = normalize_vec(cross(up, z));
    let y = cross(z, x);
    Mat::from_cols([x, y, z])
}
/// Original: `from_orthonormal_axes(location, forward, up)` (4x4).
pub fn from_orthonormal_axes_loc<T: Float>(
    location: [T; 3],
    forward: [T; 3],
    up: [T; 3],
) -> Mat<T, 4, 4> {
    let mut m = embed4(from_orthonormal_axes(forward, up));
    m.cols[3][..3].copy_from_slice(&location);
    m
}
/// Original: `from_up_axis(up)` (3x3) — tangent basis around a normalized axis.
pub fn from_up_axis<T: Float>(up: [T; 3]) -> Mat<T, 3, 3> {
    // Pick the world axis least aligned with up as the reference.
    let mut ref_axis = [T::ZERO; 3];
    let mut smallest = 0;
    for i in 1..3 {
        if up[i].abs() < up[smallest].abs() {
            smallest = i;
        }
    }
    ref_axis[smallest] = T::ONE;
    let x = normalize_vec(cross(ref_axis, up));
    let z = cross(x, up);
    Mat::from_cols([x, up, z])
}
/// Original: `orthogonalize(mat, axis)` — orthonormal basis, `axis` column kept,
/// column lengths preserved.
pub fn orthogonalize<T: Float>(m: Mat<T, 3, 3>, axis: Axis) -> Mat<T, 3, 3> {
    let (unit, sizes) = normalize_and_get_size(m);
    let a = axis as usize;
    let next = (a + 1) % 3;
    let prev = (a + 2) % 3;
    let mut cols = unit.cols;
    // third = axis x next (cyclic), then next = third x axis.
    cols[prev] = normalize_vec(cross(cols[a], cols[next]));
    cols[next] = cross(cols[prev], cols[a]);
    let mut out = Mat::from_cols(cols);
    out = self::scale(out, sizes);
    out
}
/// Original: `from_origin_transform(transform, origin)` (4x4).
pub fn from_origin_transform<T: Float>(transform: Mat<T, 4, 4>, origin: [T; 3]) -> Mat<T, 4, 4> {
    let to_origin = from_location([-origin[0], -origin[1], -origin[2]]);
    let back = from_location(origin);
    back * transform * to_origin
}

/* ------------------------------------------------------------------ */
/* Conversions.                                                        */

/// Original: `detail::normalized_to_angle(mat)` / `to_angle(mat)` (2x2).
pub fn to_angle<T: Float>(m: Mat<T, 2, 2>) -> T {
    m.cols[0][1].atan2(m.cols[0][0])
}
/// Original: `detail::normalized_to_eul2(mat, eul1, eul2)` — both XYZ solutions.
pub fn normalized_to_eul2<T: Float>(m: Mat<T, 3, 3>) -> ([T; 3], [T; 3]) {
    normalized_to_eul2_order(m, EulerOrder::Xyz)
}
/// Original: `detail::normalized_to_eul2` for `Euler3Base` orders.
pub fn normalized_to_eul2_order<T: Float>(m: Mat<T, 3, 3>, order: EulerOrder) -> ([T; 3], [T; 3]) {
    let ([i, j, k], parity) = order.info();
    let cy = m.cols[i][i].hypot(m.cols[i][j]);
    let (mut eul1, mut eul2);
    if cy > num::<T>(16.0) * T::EPSILON {
        eul1 = [T::ZERO; 3];
        eul2 = [T::ZERO; 3];
        eul1[i] = m.cols[j][k].atan2(m.cols[k][k]);
        eul1[j] = (-m.cols[i][k]).atan2(cy);
        eul1[k] = m.cols[i][j].atan2(m.cols[i][i]);
        eul2[i] = (-m.cols[j][k]).atan2(-m.cols[k][k]);
        eul2[j] = (-m.cols[i][k]).atan2(-cy);
        eul2[k] = (-m.cols[i][j]).atan2(-m.cols[i][i]);
    } else {
        eul1 = [T::ZERO; 3];
        eul1[i] = (-m.cols[k][j]).atan2(m.cols[j][j]);
        eul1[j] = (-m.cols[i][k]).atan2(cy);
        eul1[k] = T::ZERO;
        eul2 = eul1;
    }
    if parity {
        for v in eul1.iter_mut().chain(eul2.iter_mut()) {
            *v = -*v;
        }
    }
    (eul1, eul2)
}
fn pick_smaller<T: Float>(e1: [T; 3], e2: [T; 3]) -> [T; 3] {
    let sum = |e: [T; 3]| e[0].abs() + e[1].abs() + e[2].abs();
    if sum(e1) > sum(e2) {
        e2
    } else {
        e1
    }
}
/// Original: `to_euler(mat)` (3x3, XYZ).
pub fn to_euler<T: Float>(m: Mat<T, 3, 3>) -> [T; 3] {
    let (e1, e2) = normalized_to_eul2(normalize(m));
    pick_smaller(e1, e2)
}
/// Original: `to_euler(mat)` (4x4, XYZ).
pub fn to_euler4<T: Float>(m: Mat<T, 4, 4>) -> [T; 3] {
    to_euler(Mat::from_cols([m.axis(0), m.axis(1), m.axis(2)]))
}
/// Original: `to_euler(mat, order)` (3x3).
pub fn to_euler_order<T: Float>(m: Mat<T, 3, 3>, order: EulerOrder) -> [T; 3] {
    let (e1, e2) = normalized_to_eul2_order(normalize(m), order);
    pick_smaller(e1, e2)
}
fn compatible_euler<T: Float>(mut eul: [T; 3], reference: [T; 3]) -> [T; 3] {
    let pi = num::<T>(std::f64::consts::PI);
    let two_pi = pi + pi;
    for i in 0..3 {
        let d = eul[i] - reference[i];
        if d > pi {
            eul[i] = eul[i] - two_pi * num::<T>(((d / two_pi).to_f64() + 0.5).floor());
        } else if d < -pi {
            eul[i] = eul[i] + two_pi * num::<T>(((-d / two_pi).to_f64() + 0.5).floor());
        }
    }
    eul
}
/// Original: `to_nearest_euler(mat, reference)` (3x3, XYZ).
pub fn to_nearest_euler<T: Float>(m: Mat<T, 3, 3>, reference: [T; 3]) -> [T; 3] {
    to_nearest_euler_order(m, reference, EulerOrder::Xyz)
}
/// Original: `to_nearest_euler(mat, reference)` with order (3x3).
pub fn to_nearest_euler_order<T: Float>(
    m: Mat<T, 3, 3>,
    reference: [T; 3],
    order: EulerOrder,
) -> [T; 3] {
    let (e1, e2) = normalized_to_eul2_order(normalize(m), order);
    let e1 = compatible_euler(e1, reference);
    let e2 = compatible_euler(e2, reference);
    let dist = |e: [T; 3]| {
        (e[0] - reference[0]).abs() + (e[1] - reference[1]).abs() + (e[2] - reference[2]).abs()
    };
    if dist(e1) > dist(e2) {
        e2
    } else {
        e1
    }
}
/// Original: `detail::normalized_to_quat_fast(mat)` — unit, positive-det assumed.
pub fn normalized_to_quat_fast<T: Float>(m: Mat<T, 3, 3>) -> [T; 4] {
    let mut q = [T::ZERO; 4];
    let two = num::<T>(2.0);
    let quarter = num::<T>(0.25);
    if m.cols[2][2] < T::ZERO {
        if m.cols[0][0] > m.cols[1][1] {
            let trace = T::ONE + m.cols[0][0] - m.cols[1][1] - m.cols[2][2];
            let mut s = two * trace.sqrt();
            if m.cols[1][2] < m.cols[2][1] {
                s = -s;
            }
            q[1] = quarter * s;
            let inv = T::ONE / s;
            q[0] = (m.cols[1][2] - m.cols[2][1]) * inv;
            q[2] = (m.cols[0][1] + m.cols[1][0]) * inv;
            q[3] = (m.cols[2][0] + m.cols[0][2]) * inv;
        } else {
            let trace = T::ONE - m.cols[0][0] + m.cols[1][1] - m.cols[2][2];
            let mut s = two * trace.sqrt();
            if m.cols[2][0] < m.cols[0][2] {
                s = -s;
            }
            q[2] = quarter * s;
            let inv = T::ONE / s;
            q[0] = (m.cols[2][0] - m.cols[0][2]) * inv;
            q[1] = (m.cols[0][1] + m.cols[1][0]) * inv;
            q[3] = (m.cols[1][2] + m.cols[2][1]) * inv;
        }
    } else if m.cols[0][0] < -m.cols[1][1] {
        let trace = T::ONE - m.cols[0][0] - m.cols[1][1] + m.cols[2][2];
        let mut s = two * trace.sqrt();
        if m.cols[0][1] < m.cols[1][0] {
            s = -s;
        }
        q[3] = quarter * s;
        let inv = T::ONE / s;
        q[0] = (m.cols[0][1] - m.cols[1][0]) * inv;
        q[1] = (m.cols[2][0] + m.cols[0][2]) * inv;
        q[2] = (m.cols[1][2] + m.cols[2][1]) * inv;
    } else {
        let trace = T::ONE + m.cols[0][0] + m.cols[1][1] + m.cols[2][2];
        let s = two * trace.sqrt();
        q[0] = quarter * s;
        let inv = T::ONE / s;
        q[1] = (m.cols[1][2] - m.cols[2][1]) * inv;
        q[2] = (m.cols[2][0] - m.cols[0][2]) * inv;
        q[3] = (m.cols[0][1] - m.cols[1][0]) * inv;
    }
    normalize_vec(q)
}
/// Original: `detail::normalized_to_quat_with_checks(mat)`.
pub fn normalized_to_quat_with_checks<T: Float>(mut m: Mat<T, 3, 3>) -> [T; 4] {
    let det = determinant(m);
    if !det.is_finite() {
        m = Mat::identity();
    } else if det < T::ZERO {
        m = m * (-T::ONE);
    }
    normalized_to_quat_fast(m)
}
/// Original: `to_quaternion(mat)` (3x3).
pub fn to_quaternion<T: Float>(m: Mat<T, 3, 3>) -> [T; 4] {
    normalized_to_quat_with_checks(normalize(m))
}
/// Original: `to_quaternion(mat)` (4x4).
pub fn to_quaternion4<T: Float>(m: Mat<T, 4, 4>) -> [T; 4] {
    to_quaternion(Mat::from_cols([m.axis(0), m.axis(1), m.axis(2)]))
}
/// Original: `to_quaternion_legacy(float3x3)` — particle/boid parity variant.
pub fn to_quaternion_legacy(m: Float3x3) -> [f32; 4] {
    let mat = normalize(m);
    let nor = normalize_vec([mat.cols[2][1], -mat.cols[2][0], 0.0]);
    let half = 0.5 * mat.cols[2][2].clamp(-1.0, 1.0).acos();
    let (si, co) = half.sin_cos();
    let q1 = [co, -nor[0] * si, -nor[1] * si, -nor[2] * si];
    let (imat, _) = invert(from_rotation_quat(q1));
    let x_axis = transform_direction(imat, mat.cols[0]);
    let half = 0.5 * x_axis[1].atan2(x_axis[0]);
    let (si, co) = half.sin_cos();
    let q2 = [co, 0.0, 0.0, si];
    [
        q1[0] * q2[0] - q1[1] * q2[1] - q1[2] * q2[2] - q1[3] * q2[3],
        q1[0] * q2[1] + q1[1] * q2[0] + q1[2] * q2[3] - q1[3] * q2[2],
        q1[0] * q2[2] + q1[2] * q2[0] + q1[3] * q2[1] - q1[1] * q2[3],
        q1[0] * q2[3] + q1[3] * q2[0] + q1[1] * q2[2] - q1[2] * q2[1],
    ]
}
/// Original: `to_scale<AllowNegativeScale>(mat)` (3D).
pub fn to_scale<T: Float, const C: usize, const R: usize>(
    m: Mat<T, C, R>,
    allow_negative: bool,
) -> [T; 3] {
    let mut s = [length(m.axis(0)), length(m.axis(1)), length(m.axis(2))];
    if allow_negative {
        let m3 = Mat::from_cols([m.axis(0), m.axis(1), m.axis(2)]);
        if determinant(m3) < T::ZERO {
            s = [-s[0], -s[1], -s[2]];
        }
    }
    s
}
/// Original: `to_rot_scale(mat, r_rotation, r_scale)` (3x3, quaternion rotation).
/// Returns (rotation quat, scale).
pub fn to_rot_scale<T: Float>(m: Mat<T, 3, 3>, allow_negative: bool) -> ([T; 4], [T; 3]) {
    let scale = to_scale(m, allow_negative);
    let mut unit = m;
    for c in 0..3 {
        if scale[c] != T::ZERO {
            for r in 0..3 {
                unit.cols[c][r] = unit.cols[c][r] / scale[c];
            }
        }
    }
    (normalized_to_quat_with_checks(unit), scale)
}
/// Original: `to_rot_scale(mat, r_rotation, r_scale)` (2x2, angle rotation).
pub fn to_rot_scale2<T: Float>(m: Mat<T, 2, 2>, allow_negative: bool) -> (T, [T; 2]) {
    let mut s = [length(m.cols[0]), length(m.cols[1])];
    if allow_negative && determinant(m) < T::ZERO {
        s = [-s[0], -s[1]];
    }
    let unit = Mat::from_cols([
        [m.cols[0][0] / s[0], m.cols[0][1] / s[0]],
        [m.cols[1][0] / s[1], m.cols[1][1] / s[1]],
    ]);
    (to_angle(unit), s)
}
/// Original: `to_loc_rot_scale(mat, ...)` (4x4). Returns (location, quat, scale).
pub fn to_loc_rot_scale<T: Float>(
    m: Mat<T, 4, 4>,
    allow_negative: bool,
) -> ([T; 3], [T; 4], [T; 3]) {
    let m3 = Mat::from_cols([m.axis(0), m.axis(1), m.axis(2)]);
    let (q, s) = to_rot_scale(m3, allow_negative);
    (m.location(), q, s)
}
/// Original: `to_loc_rot_scale_safe(mat, ...)` — Euler-mediated decomposition,
/// more graceful under skew. Returns (location, quat, scale).
pub fn to_loc_rot_scale_safe<T: Float>(
    m: Mat<T, 4, 4>,
    allow_negative: bool,
) -> ([T; 3], [T; 4], [T; 3]) {
    let (loc, _, s) = to_loc_rot_scale(m, allow_negative);
    let eul = to_euler4(m);
    let q = euler_to_quat(eul);
    (loc, q, s)
}
fn euler_to_quat<T: Float>(eul: [T; 3]) -> [T; 4] {
    let half = num::<T>(0.5);
    let (si, ci) = ((half * eul[0]).sin(), (half * eul[0]).cos());
    let (sj, cj) = ((half * eul[1]).sin(), (half * eul[1]).cos());
    let (sh, ch) = ((half * eul[2]).sin(), (half * eul[2]).cos());
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    [
        cj * cc + sj * ss,
        cj * sc - sj * cs,
        cj * ss + sj * cc,
        cj * cs - sj * sc,
    ]
}

/* ------------------------------------------------------------------ */
/* Transform functions.                                                */

/// Original: `transform_point(mat, point)` (2x2 / 3x3-with-2D / 3x3 / 4x4).
pub fn transform_point2<T: Float>(m: Mat<T, 2, 2>, p: [T; 2]) -> [T; 2] {
    [
        m.cols[0][0] * p[0] + m.cols[1][0] * p[1],
        m.cols[0][1] * p[0] + m.cols[1][1] * p[1],
    ]
}
pub fn transform_point3x3_2d<T: Float>(m: Mat<T, 3, 3>, p: [T; 2]) -> [T; 2] {
    [
        m.cols[0][0] * p[0] + m.cols[1][0] * p[1] + m.cols[2][0],
        m.cols[0][1] * p[0] + m.cols[1][1] * p[1] + m.cols[2][1],
    ]
}
pub fn transform_point<T: Float>(m: Mat<T, 3, 3>, p: [T; 3]) -> [T; 3] {
    transform_direction(m, p)
}
pub fn transform_point4<T: Float>(m: Mat<T, 4, 4>, p: [T; 3]) -> [T; 3] {
    let d = transform_direction4(m, p);
    [d[0] + m.cols[3][0], d[1] + m.cols[3][1], d[2] + m.cols[3][2]]
}
/// Original: `transform_direction(mat, direction)` (3x3 / 4x4).
pub fn transform_direction<T: Float>(m: Mat<T, 3, 3>, d: [T; 3]) -> [T; 3] {
    [
        m.cols[0][0] * d[0] + m.cols[1][0] * d[1] + m.cols[2][0] * d[2],
        m.cols[0][1] * d[0] + m.cols[1][1] * d[1] + m.cols[2][1] * d[2],
        m.cols[0][2] * d[0] + m.cols[1][2] * d[1] + m.cols[2][2] * d[2],
    ]
}
pub fn transform_direction4<T: Float>(m: Mat<T, 4, 4>, d: [T; 3]) -> [T; 3] {
    transform_direction(Mat::from_cols([m.axis(0), m.axis(1), m.axis(2)]), d)
}
/// Original: `transform_direction_transposed(mat, direction)` (3x3 / 4x4) —
/// for normals under inverse-transpose conventions.
pub fn transform_direction_transposed<T: Float>(m: Mat<T, 3, 3>, d: [T; 3]) -> [T; 3] {
    [
        d[0] * m.cols[0][0] + d[1] * m.cols[0][1] + d[2] * m.cols[0][2],
        d[0] * m.cols[1][0] + d[1] * m.cols[1][1] + d[2] * m.cols[1][2],
        d[0] * m.cols[2][0] + d[1] * m.cols[2][1] + d[2] * m.cols[2][2],
    ]
}
pub fn transform_direction_transposed4<T: Float>(m: Mat<T, 4, 4>, d: [T; 3]) -> [T; 3] {
    transform_direction_transposed(Mat::from_cols([m.axis(0), m.axis(1), m.axis(2)]), d)
}
/// Original: `project_point(mat, point)` (4x4) — perspective divide by |w|.
pub fn project_point<T: Float>(m: Mat<T, 4, 4>, p: [T; 3]) -> [T; 3] {
    let mut tmp = [T::ZERO; 4];
    for r in 0..4 {
        tmp[r] = m.cols[0][r] * p[0] + m.cols[1][r] * p[1] + m.cols[2][r] * p[2] + m.cols[3][r];
    }
    let w = tmp[3].abs();
    [tmp[0] / w, tmp[1] / w, tmp[2] / w]
}
/// Original: `project_point_safe(mat, point)` — zero when w is zero.
pub fn project_point_safe<T: Float>(m: Mat<T, 4, 4>, p: [T; 3]) -> [T; 3] {
    let mut tmp = [T::ZERO; 4];
    for r in 0..4 {
        tmp[r] = m.cols[0][r] * p[0] + m.cols[1][r] * p[1] + m.cols[2][r] * p[2] + m.cols[3][r];
    }
    let w = tmp[3].abs();
    if w == T::ZERO {
        [T::ZERO; 3]
    } else {
        [tmp[0] / w, tmp[1] / w, tmp[2] / w]
    }
}
/// Original: `transform_normals(transform, normals)` — in place, unit length kept.
pub fn transform_normals(transform: Float3x3, normals: &mut [[f32; 3]]) {
    if is_identity(transform) {
        return;
    }
    let (inv, ok) = invert(transform);
    if !ok {
        return;
    }
    for n in normals.iter_mut() {
        *n = normalize_vec(transform_direction_transposed(inv, *n));
    }
}
/// Original: `transform_points(transform, points, use_threading)` — in place
/// (single-threaded here; threading is a performance detail upstream).
pub fn transform_points(transform: Float4x4, points: &mut [[f32; 3]]) {
    for p in points.iter_mut() {
        *p = transform_point4(transform, *p);
    }
}

/* ------------------------------------------------------------------ */
/* Projection matrices, original: blender::math::projection.           */

pub mod projection {
    use super::*;

    /// Original: `projection::orthographic(left, right, bottom, top, near, far)`.
    pub fn orthographic<T: Float>(
        left: T,
        right: T,
        bottom: T,
        top: T,
        near_clip: T,
        far_clip: T,
    ) -> Mat<T, 4, 4> {
        let (xd, yd, zd) = (right - left, top - bottom, far_clip - near_clip);
        let mut m = Mat::identity();
        if xd != T::ZERO && yd != T::ZERO && zd != T::ZERO {
            let two = num::<T>(2.0);
            m.cols[0][0] = two / xd;
            m.cols[3][0] = -(right + left) / xd;
            m.cols[1][1] = two / yd;
            m.cols[3][1] = -(top + bottom) / yd;
            m.cols[2][2] = -two / zd;
            m.cols[3][2] = -(far_clip + near_clip) / zd;
        }
        m
    }
    /// Original: `projection::orthographic_infinite(left, right, bottom, top, near)`.
    pub fn orthographic_infinite<T: Float>(
        left: T,
        right: T,
        bottom: T,
        top: T,
        near_clip: T,
    ) -> Mat<T, 4, 4> {
        let (xd, yd) = (right - left, top - bottom);
        let mut m = Mat::identity();
        if xd != T::ZERO && yd != T::ZERO {
            let two = num::<T>(2.0);
            let eps = num::<T>(2.4e-7);
            m.cols[0][0] = two / xd;
            m.cols[3][0] = -(right + left) / xd;
            m.cols[1][1] = two / yd;
            m.cols[3][1] = -(top + bottom) / yd;
            m.cols[2][2] = -eps;
            m.cols[3][2] = -T::ONE - eps * near_clip;
        }
        m
    }
    /// Original: `projection::perspective(left, right, bottom, top, near, far)`.
    pub fn perspective<T: Float>(
        left: T,
        right: T,
        bottom: T,
        top: T,
        near_clip: T,
        far_clip: T,
    ) -> Mat<T, 4, 4> {
        let (xd, yd, zd) = (right - left, top - bottom, far_clip - near_clip);
        let mut m = Mat::identity();
        if xd != T::ZERO && yd != T::ZERO && zd != T::ZERO {
            let two = num::<T>(2.0);
            m.cols[0][0] = near_clip * two / xd;
            m.cols[1][1] = near_clip * two / yd;
            m.cols[2][0] = (right + left) / xd;
            m.cols[2][1] = (top + bottom) / yd;
            m.cols[2][2] = -(far_clip + near_clip) / zd;
            m.cols[2][3] = -T::ONE;
            // Algebraically (-2 * near * far) / zd, but derived from the
            // rounded cols[2][2] via the identity cols[3][2] ==
            // far * (cols[2][2] + 1) so the far plane survives rounding of
            // cols[2][2] (in f32 at near=0.1/far=100 the direct form shifts
            // the recovered far plane by ~6e-5; this form shifts the near
            // plane by only ~6e-8). Same construction as `perspective_m4`
            // in BLI_math_geom_c_hh.rs.
            m.cols[3][2] = far_clip * (m.cols[2][2] + T::ONE);
            m.cols[3][3] = T::ZERO;
        }
        m
    }
    /// Original: `projection::perspective_infinite(left, right, bottom, top, near)`.
    pub fn perspective_infinite<T: Float>(
        left: T,
        right: T,
        bottom: T,
        top: T,
        near_clip: T,
    ) -> Mat<T, 4, 4> {
        let (xd, yd) = (right - left, top - bottom);
        let mut m = Mat::identity();
        if xd != T::ZERO && yd != T::ZERO {
            let two = num::<T>(2.0);
            let eps = num::<T>(2.4e-7);
            m.cols[0][0] = near_clip * two / xd;
            m.cols[1][1] = near_clip * two / yd;
            m.cols[2][0] = (right + left) / xd;
            m.cols[2][1] = (top + bottom) / yd;
            m.cols[2][2] = -T::ONE;
            m.cols[2][3] = eps - T::ONE;
            m.cols[3][2] = (eps - two) * near_clip;
            m.cols[3][3] = T::ZERO;
        }
        m
    }
    /// Original: `projection::perspective_fov(angles..., near, far)`.
    pub fn perspective_fov<T: Float>(
        angle_left: T,
        angle_right: T,
        angle_bottom: T,
        angle_top: T,
        near_clip: T,
        far_clip: T,
    ) -> Mat<T, 4, 4> {
        let mut m = perspective(
            angle_left.tan(),
            angle_right.tan(),
            angle_bottom.tan(),
            angle_top.tan(),
            near_clip,
            far_clip,
        );
        m.cols[0][0] = m.cols[0][0] / near_clip;
        m.cols[1][1] = m.cols[1][1] / near_clip;
        m
    }
    /// Original: `projection::translate(mat, offset)` — screen-plane jitter.
    pub fn translate<T: Float>(m: Mat<T, 4, 4>, offset: [T; 2]) -> Mat<T, 4, 4> {
        let mut result = m;
        let is_perspective = m.cols[2][3] == -T::ONE;
        let is_perspective_infinite = m.cols[2][2] == -T::ONE;
        if is_perspective || is_perspective_infinite {
            let row0 = length([m.cols[0][0], m.cols[1][0], m.cols[2][0]]);
            let row1 = length([m.cols[0][1], m.cols[1][1], m.cols[2][1]]);
            result.cols[2][0] = result.cols[2][0] - m.cols[0][0] * offset[0] / row0;
            result.cols[2][1] = result.cols[2][1] - m.cols[1][1] * offset[1] / row1;
        } else {
            result.cols[3][0] = result.cols[3][0] + offset[0];
            result.cols[3][1] = result.cols[3][1] + offset[1];
        }
        result
    }
}

/* ------------------------------------------------------------------ */
/* Compare / test.                                                     */

/// Original: `is_negative(mat)` (3x3 / 4x4) — inverted handedness.
pub fn is_negative<T: Float>(m: Mat<T, 3, 3>) -> bool {
    determinant(m) < T::ZERO
}
pub fn is_negative4<T: Float>(m: Mat<T, 4, 4>) -> bool {
    is_negative(Mat::from_cols([m.axis(0), m.axis(1), m.axis(2)]))
}
/// Original: `is_equal(a, b, epsilon)`.
pub fn is_equal<T: Float, const C: usize, const R: usize>(
    a: Mat<T, C, R>,
    b: Mat<T, C, R>,
    epsilon: T,
) -> bool {
    (0..C).all(|c| (0..R).all(|r| (a.cols[c][r] - b.cols[c][r]).abs() <= epsilon))
}
/// Original: `is_identity(mat)`.
pub fn is_identity<T: Float, const C: usize, const R: usize>(m: Mat<T, C, R>) -> bool {
    (0..C).all(|c| {
        (0..R).all(|r| m.cols[c][r] == if c == r { T::ONE } else { T::ZERO })
    })
}
/// Original: `is_orthogonal(mat)`.
pub fn is_orthogonal<T: Float>(m: Mat<T, 3, 3>) -> bool {
    let eps = num::<T>(1e-5);
    dot(m.x_axis(), m.y_axis()).abs() <= eps
        && dot(m.y_axis(), m.z_axis()).abs() <= eps
        && dot(m.z_axis(), m.x_axis()).abs() <= eps
}
/// Original: `is_orthonormal(mat)`.
pub fn is_orthonormal<T: Float>(m: Mat<T, 3, 3>) -> bool {
    let eps = num::<T>(1e-5);
    is_orthogonal(m)
        && (dot(m.x_axis(), m.x_axis()) - T::ONE).abs() <= eps
        && (dot(m.y_axis(), m.y_axis()) - T::ONE).abs() <= eps
        && (dot(m.z_axis(), m.z_axis()) - T::ONE).abs() <= eps
}
/// Original: `is_uniformly_scaled(mat)`.
pub fn is_uniformly_scaled<T: Float>(m: Mat<T, 3, 3>) -> bool {
    if !is_orthogonal(m) {
        return false;
    }
    let eps = num::<T>(1e-7);
    let (x, y, z) = (
        dot(m.x_axis(), m.x_axis()),
        dot(m.y_axis(), m.y_axis()),
        dot(m.z_axis(), m.z_axis()),
    );
    (x - y).abs() < eps && (x - z).abs() < eps
}
/// Original: `is_zero(mat)`.
pub fn is_zero<T: Float, const C: usize, const R: usize>(m: Mat<T, C, R>) -> bool {
    (0..C).all(|c| (0..R).all(|r| m.cols[c][r] == T::ZERO))
}
/// Original: `is_unit_scale(mat)` (detail).
pub fn is_unit_scale<T: Float, const C: usize, const R: usize>(m: Mat<T, C, R>) -> bool {
    (0..C).all(|c| (length(m.cols[c]) - T::ONE).abs() <= num::<T>(1e-5))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn invert_determinant_adjoint() {
        let m = from_loc_rot_scale([1.0, 2.0, 3.0], [0.9239, 0.0, 0.3827, 0.0], [2.0, 1.0, 0.5]);
        let (inv, ok) = invert(m);
        assert!(ok);
        assert!(is_equal(m * inv, Mat::identity(), 1e-4));
        assert!(approx(determinant(m), 1.0));
        let (zero_inv, ok) = invert(Mat::<f32, 3, 3>::zero());
        assert!(!ok && is_zero(zero_inv));
    }

    #[test]
    fn decompose_roundtrip() {
        let q = normalize_vec([0.9, 0.1, -0.2, 0.3]);
        let m = from_loc_rot_scale([1.0, -2.0, 0.5], q, [2.0, 3.0, 0.5]);
        let (loc, q2, s) = to_loc_rot_scale(m, false);
        assert_eq!(loc, [1.0, -2.0, 0.5]);
        for i in 0..3 {
            assert!(approx(s[i], [2.0, 3.0, 0.5][i]));
        }
        let rebuilt = from_loc_rot_scale(loc, q2, s);
        assert!(is_equal(m, rebuilt, 1e-4));
    }

    #[test]
    fn euler_and_quat_conversions() {
        let eul = [0.4, -0.3, 0.9];
        for order in [
            EulerOrder::Xyz,
            EulerOrder::Xzy,
            EulerOrder::Yxz,
            EulerOrder::Yzx,
            EulerOrder::Zxy,
            EulerOrder::Zyx,
        ] {
            let m = from_rotation_euler_order(eul, order);
            let back = from_rotation_euler_order(to_euler_order(m, order), order);
            assert!(is_equal(m, back, 1e-5), "{order:?}");
            assert!(is_orthonormal(m));
        }
        let m = from_rotation_euler(eul);
        assert!(is_equal(from_rotation_quat(to_quaternion(m)), m, 1e-5));
    }

    #[test]
    fn projection_maps_near_far() {
        let p = projection::perspective(-1.0f32, 1.0, -1.0, 1.0, 0.1, 100.0);
        let near = project_point(p, [0.0, 0.0, -0.1]);
        let far = project_point(p, [0.0, 0.0, -100.0]);
        assert!(approx(near[2], -1.0));
        assert!(approx(far[2], 1.0));
        let o = projection::orthographic(-2.0f32, 2.0, -1.0, 1.0, 0.1, 10.0);
        assert!(approx(transform_point4(o, [2.0, 1.0, -0.1])[0], 1.0));
    }

    #[test]
    fn pseudo_invert_singular() {
        // Rank-1 matrix: A * A+ * A == A.
        let a = Mat::<f64, 3, 3>::from_cols([
            [1.0, 2.0, 3.0],
            [2.0, 4.0, 6.0],
            [3.0, 6.0, 9.0],
        ]);
        let pinv = pseudo_invert(a, 1e-8);
        assert!(is_equal(a * pinv * a, a, 1e-8));
    }

    #[test]
    fn interpolate_endpoints() {
        let a = from_rotation_axis_angle([0.0, 0.0, 1.0], 0.0);
        let b = from_rotation_axis_angle([0.0, 0.0, 1.0], std::f32::consts::PI / 2.0);
        assert!(is_equal(interpolate3(a, b, 0.0), a, 1e-5));
        assert!(is_equal(interpolate3(a, b, 1.0), b, 1e-5));
        let mid = interpolate3(a, b, 0.5);
        let p = transform_direction(mid, [1.0, 0.0, 0.0]);
        assert!(approx(p[0], std::f32::consts::FRAC_1_SQRT_2));
    }
}

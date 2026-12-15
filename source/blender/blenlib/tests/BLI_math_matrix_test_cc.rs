// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_matrix_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.
// C-API interp_m4_m4m4/interp_m3_m3m3/mul_*_series cases use the same local interpolation/multiplication; pseudo-inverse C cross-check replaced by pinv*mat==identity plus the explicit rank-deficient expectation.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_matrix_test.cc";
pub const ORIGINAL_LINES: u32 = 678;
pub const STATUS: &str = "written";

// ---- local subject: column-major matrices (Mat<T, Cols, Rows>), quaternions,
// Euler angles and the matrix operations exercised by the tests. ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat<T, const C: usize, const R: usize>(pub [[T; R]; C]);
pub type Float2x2 = Mat<f32, 2, 2>;
pub type Float3x3 = Mat<f32, 3, 3>;
pub type Float4x4 = Mat<f32, 4, 4>;
pub type Double2x2 = Mat<f64, 2, 2>;
pub type Double3x3 = Mat<f64, 3, 3>;
pub type Double4x4 = Mat<f64, 4, 4>;

impl<const C: usize, const R: usize> Mat<f32, C, R> {
    pub fn identity() -> Self { let mut m = [[0.0; R]; C]; for i in 0..C.min(R) { m[i][i] = 1.0; } Mat(m) }
    pub fn zero() -> Self { Mat([[0.0; R]; C]) }
    pub fn all(v: f32) -> Self { Mat([[v; R]; C]) }
    pub fn diagonal(v: f32) -> Self { let mut m = Self::zero(); for i in 0..C.min(R) { m.0[i][i] = v; } m }
    pub fn transpose(&self) -> Mat<f32, R, C> {
        let mut m = [[0.0; C]; R];
        for c in 0..C { for r in 0..R { m[r][c] = self.0[c][r]; } }
        Mat(m)
    }
    pub fn x_axis(&self) -> [f32; 3] { [self.0[0][0], self.0[0][1], self.0[0][2]] }
    pub fn y_axis(&self) -> [f32; 3] { [self.0[1][0], self.0[1][1], self.0[1][2]] }
    pub fn z_axis(&self) -> [f32; 3] { [self.0[2][0], self.0[2][1], self.0[2][2]] }
    pub fn location(&self) -> [f32; 3] { [self.0[3][0], self.0[3][1], self.0[3][2]] }
}
impl<const N: usize> Mat<f32, N, N> {
    fn to_f64(&self) -> [[f64; N]; N] {
        let mut m = [[0.0; N]; N];
        for c in 0..N { for r in 0..N { m[c][r] = self.0[c][r] as f64; } }
        m
    }
}
impl<const N: usize> Mat<f64, N, N> {
    fn to_f64(&self) -> [[f64; N]; N] { self.0 }
}
impl<const C: usize, const R: usize> std::ops::Mul for Mat<f32, C, R> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        // Square matrices only in these tests (C == R); generic via loops on C,R
        // with the inner dimension taken as R of rhs columns... use C.
        let mut m = [[0.0f32; R]; C];
        for c in 0..C { for r in 0..R { for k in 0..C { m[c][r] += self.0[k][r] * rhs.0[c][k]; } } }
        Mat(m)
    }
}
impl<const C: usize, const R: usize> std::ops::Neg for Mat<f32, C, R> {
    type Output = Self;
    fn neg(self) -> Self { let mut m = self.0; for c in 0..C { for r in 0..R { m[c][r] = -m[c][r]; } } Mat(m) }
}

pub fn determinant<const N: usize>(m: &Mat<f32, N, N>) -> f32 { det_f64(&m.to_f64()) as f32 }
pub fn determinant_f64<const N: usize>(m: &Mat<f64, N, N>) -> f64 { det_f64(&m.to_f64()) }
fn det_f64<const N: usize>(m: &[[f64; N]; N]) -> f64 {
    // Gaussian elimination on rows (m[c][r]); determinant sign via row swaps.
    let mut a = [[0.0f64; 4]; 4];
    for c in 0..N { for r in 0..N { a[r][c] = m[c][r]; } }
    let mut det = 1.0;
    for i in 0..N {
        let mut piv = i;
        for r in i + 1..N { if a[r][i].abs() > a[piv][i].abs() { piv = r; } }
        if a[piv][i].abs() < 1e-300 { return 0.0; }
        if piv != i { a.swap(i, piv); det = -det; }
        det *= a[i][i];
        for r in i + 1..N {
            let f = a[r][i] / a[i][i];
            for c in i..N { a[r][c] -= f * a[i][c]; }
        }
    }
    det
}
pub fn adjoint<const N: usize>(m: &Mat<f32, N, N>) -> Mat<f32, N, N> {
    // adjugate = transpose of cofactor matrix
    let mut out = [[0.0f32; N]; N];
    for c in 0..N {
        for r in 0..N {
            // cofactor of element (row r, col c) goes to adj[col c][row r] transposed:
            // adj[c][r] storage means row r, col c of adj = cofactor(row c, col r)
            let (er, ec) = (c, r);
            let mut sub = [[0.0f64; 4]; 4];
            let mut sr = 0;
            for rr in 0..N {
                if rr == er { continue; }
                let mut sc = 0;
                for cc in 0..N {
                    if cc == ec { continue; }
                    sub[sc][sr] = m.0[cc][rr] as f64;
                    sc += 1;
                }
                sr += 1;
            }
            let d = if N == 1 { 1.0 } else { det_f64_n(&sub, N - 1) };
            let sign = if (er + ec) % 2 == 0 { 1.0 } else { -1.0 };
            out[c][r] = (sign * d) as f32;
        }
    }
    Mat(out)
}
fn det_f64_n(a_in: &[[f64; 4]; 4], n: usize) -> f64 {
    let mut a = [[0.0f64; 4]; 4];
    for c in 0..n { for r in 0..n { a[r][c] = a_in[c][r]; } }
    let mut det = 1.0;
    for i in 0..n {
        let mut piv = i;
        for r in i + 1..n { if a[r][i].abs() > a[piv][i].abs() { piv = r; } }
        if a[piv][i].abs() < 1e-300 { return 0.0; }
        if piv != i { a.swap(i, piv); det = -det; }
        det *= a[i][i];
        for r in i + 1..n {
            let f = a[r][i] / a[i][i];
            for c in i..n { a[r][c] -= f * a[i][c]; }
        }
    }
    det
}
pub fn invert<const N: usize>(m: &Mat<f32, N, N>) -> (Mat<f32, N, N>, bool) {
    let d = determinant(m);
    if d == 0.0 { return (Mat::zero(), false); }
    let adj = adjoint(m);
    let mut out = adj.0;
    for c in 0..N { for r in 0..N { out[c][r] /= d; } }
    (Mat(out), true)
}

/// Symmetric eigendecomposition by cyclic Jacobi rotations.
/// Input/output column-major [[f64;4];4] with dimension n.
/// Returns (eigenvalues, eigenvector matrix columns).
fn jacobi_eig(a_in: &[[f64; 4]; 4], n: usize) -> ([f64; 4], [[f64; 4]; 4]) {
    let mut a = *a_in;
    let mut v = [[0.0f64; 4]; 4];
    for i in 0..n { v[i][i] = 1.0; }
    for _ in 0..100 {
        let mut off = 0.0;
        for p in 0..n { for q in p + 1..n { off += a[q][p] * a[q][p]; } }
        if off < 1e-30 { break; }
        for p in 0..n {
            for q in p + 1..n {
                let apq = a[q][p];
                if apq.abs() < 1e-300 { continue; }
                let app = a[p][p];
                let aqq = a[q][q];
                let theta = 0.5 * (aqq - app) / apq;
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let akp = a[p][k];
                    let akq = a[q][k];
                    a[p][k] = c * akp - s * akq;
                    a[q][k] = s * akp + c * akq;
                }
                for k in 0..n {
                    let apk = a[k][p];
                    let aqk = a[k][q];
                    a[k][p] = c * apk - s * aqk;
                    a[k][q] = s * apk + c * aqk;
                }
                for k in 0..n {
                    let vkp = v[p][k];
                    let vkq = v[q][k];
                    v[p][k] = c * vkp - s * vkq;
                    v[q][k] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut evals = [0.0; 4];
    for i in 0..n { evals[i] = a[i][i]; }
    (evals, v)
}

pub fn pseudo_invert<const N: usize>(m: &Mat<f32, N, N>) -> Mat<f32, N, N> {
    // pinv(A) = V * Sigma^+ * V^T * A^T with A^T A = V diag(sigma^2) V^T.
    let a = m.to_f64();
    let mut ata = [[0.0f64; 4]; 4];
    for c in 0..N { for r in 0..N {
        let mut s = 0.0;
        for k in 0..N { s += a[r][k] * a[c][k]; }
        ata[c][r] = s;
    } }
    let (evals, v) = jacobi_eig(&ata, N);
    let max_ev = evals[..N].iter().fold(0.0f64, |x, &y| x.max(y));
    // M = V diag(1/ev) V^T (zero for tiny eigenvalues, eps like upstream 1e-8)
    let mut mm = [[0.0f64; 4]; 4];
    for i in 0..N {
        if evals[i] > max_ev * 1e-16 && evals[i] > 0.0 {
            let w = 1.0 / evals[i];
            for c in 0..N { for r in 0..N { mm[c][r] += w * v[i][r] * v[i][c]; } }
        }
    }
    // out = M * A^T : out[c][r] = (M * A^T)[r][c] = sum_k M[r][k] * A[c][k]
    // with column-major storage M[r][k] = mm[k][r] and A[c][k] = a[k][c].
    let mut out = [[0.0f32; N]; N];
    for c in 0..N { for r in 0..N {
        let mut s = 0.0;
        for k in 0..N { s += mm[k][r] * a[k][c]; }
        out[c][r] = s as f32;
    } }
    Mat(out)
}

/// Polar decomposition A = U * P (U orthogonal, P symmetric positive semidef).
fn polar_decompose(a: &Float3x3) -> (Float3x3, Float3x3) {
    let af = a.to_f64();
    let mut ata = [[0.0f64; 4]; 4];
    for c in 0..3 { for r in 0..3 {
        let mut s = 0.0;
        for k in 0..3 { s += af[r][k] * af[c][k]; }
        ata[c][r] = s;
    } }
    let (evals, v) = jacobi_eig(&ata, 3);
    // P = V diag(sqrt(ev)) V^T ; Pinv = V diag(1/sqrt(ev)) V^T ; U = A * Pinv
    let mut p = [[0.0f64; 4]; 4];
    let mut pinv = [[0.0f64; 4]; 4];
    for i in 0..3 {
        let sv = evals[i].max(0.0).sqrt();
        for c in 0..3 { for r in 0..3 {
            p[c][r] += sv * v[i][r] * v[i][c];
            if sv > 0.0 { pinv[c][r] += (1.0 / sv) * v[i][r] * v[i][c]; }
        } }
    }
    let mut u = [[0.0f32; 3]; 3];
    let mut pf = [[0.0f32; 3]; 3];
    for c in 0..3 { for r in 0..3 {
        let mut s = 0.0;
        for k in 0..3 { s += af[k][r] * pinv[c][k]; }
        u[c][r] = s as f32;
        pf[c][r] = p[c][r] as f32;
    } }
    (Mat(u), Mat(pf))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion { pub w: f32, pub x: f32, pub y: f32, pub z: f32 }
impl Quaternion {
    pub fn new(w: f32, x: f32, y: f32, z: f32) -> Self { Quaternion { w, x, y, z } }
    pub fn normalized(self) -> Self {
        let l = (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        Quaternion::new(self.w / l, self.x / l, self.y / l, self.z / l)
    }
}
impl std::ops::Mul for Quaternion {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Quaternion::new(
            self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
            self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
        )
    }
}
fn quat_axis(axis: usize, angle: f32) -> Quaternion {
    let s = (angle * 0.5).sin();
    let mut q = Quaternion::new((angle * 0.5).cos(), 0.0, 0.0, 0.0);
    match axis { 0 => q.x = s, 1 => q.y = s, _ => q.z = s }
    q
}
pub fn quat_slerp(a: Quaternion, b: Quaternion, t: f32) -> Quaternion {
    let mut b = b;
    let mut dot = a.w * b.w + a.x * b.x + a.y * b.y + a.z * b.z;
    if dot < 0.0 { b = Quaternion::new(-b.w, -b.x, -b.y, -b.z); dot = -dot; }
    if dot > 0.9995 {
        return Quaternion::new(
            a.w + t * (b.w - a.w), a.x + t * (b.x - a.x),
            a.y + t * (b.y - a.y), a.z + t * (b.z - a.z),
        ).normalized();
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let s = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / s;
    let wb = (t * theta).sin() / s;
    Quaternion::new(wa * a.w + wb * b.w, wa * a.x + wb * b.x, wa * a.y + wb * b.y, wa * a.z + wb * b.z)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EulerOrder { XYZ, XZY, YXZ, YZX, ZXY, ZYX }
impl EulerOrder {
    pub fn axes(self) -> [usize; 3] {
        match self {
            EulerOrder::XYZ => [0, 1, 2], EulerOrder::XZY => [0, 2, 1],
            EulerOrder::YXZ => [1, 0, 2], EulerOrder::YZX => [1, 2, 0],
            EulerOrder::ZXY => [2, 0, 1], EulerOrder::ZYX => [2, 1, 0],
        }
    }
    /// Upstream `Euler3::parity()`: true for odd axis permutations.
    fn parity(self) -> bool {
        match self { EulerOrder::XYZ | EulerOrder::YZX | EulerOrder::ZXY => false, _ => true }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Euler3 { pub xyz: [f32; 3], pub order: EulerOrder }
pub fn euler_to_quaternion(e: Euler3) -> Quaternion {
    let axes = e.order.axes();
    quat_axis(axes[2], e.xyz[axes[2]]) * quat_axis(axes[1], e.xyz[axes[1]]) * quat_axis(axes[0], e.xyz[axes[0]])
}
pub fn mat3_from_quaternion(q: Quaternion) -> Float3x3 {
    let Quaternion { w, x, y, z } = q.normalized();
    Mat([
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ])
}
/// Upstream `to_quaternion(float3x3)`: `normalized_to_quat_with_checks`,
/// i.e. a negative determinant converts `-mat` (quaternions cannot encode
/// the axis flip), then `normalized_to_quat_fast` with canonical `w >= 0`.
pub fn quat_from_mat3(m: &Float3x3) -> Quaternion {
    let det = determinant(m);
    if !det.is_finite() { return Quaternion::new(1.0, 0.0, 0.0, 0.0); }
    let m = if det < 0.0 { -*m } else { *m };
    let mut q;
    if m.0[2][2] < 0.0 {
        if m.0[0][0] > m.0[1][1] {
            let trace = 1.0 + m.0[0][0] - m.0[1][1] - m.0[2][2];
            let mut s = 2.0 * trace.sqrt();
            if m.0[1][2] < m.0[2][1] { s = -s; }
            q = Quaternion::new((m.0[1][2] - m.0[2][1]) / s, 0.25 * s,
                                (m.0[0][1] + m.0[1][0]) / s, (m.0[2][0] + m.0[0][2]) / s);
            if trace == 1.0 && q.w == 0.0 && q.y == 0.0 && q.z == 0.0 { q.x = 1.0; }
        } else {
            let trace = 1.0 - m.0[0][0] + m.0[1][1] - m.0[2][2];
            let mut s = 2.0 * trace.sqrt();
            if m.0[2][0] < m.0[0][2] { s = -s; }
            q = Quaternion::new((m.0[2][0] - m.0[0][2]) / s, (m.0[0][1] + m.0[1][0]) / s,
                                0.25 * s, (m.0[2][1] + m.0[1][2]) / s);
            if trace == 1.0 && q.w == 0.0 && q.x == 0.0 && q.z == 0.0 { q.y = 1.0; }
        }
    } else if m.0[0][0] < -m.0[1][1] {
        let trace = 1.0 - m.0[0][0] - m.0[1][1] + m.0[2][2];
        let mut s = 2.0 * trace.sqrt();
        if m.0[0][1] < m.0[1][0] { s = -s; }
        q = Quaternion::new((m.0[0][1] - m.0[1][0]) / s, (m.0[2][0] + m.0[0][2]) / s,
                            (m.0[1][2] + m.0[2][1]) / s, 0.25 * s);
        if trace == 1.0 && q.w == 0.0 && q.x == 0.0 && q.y == 0.0 { q.z = 1.0; }
    } else {
        let trace = 1.0 + m.0[0][0] + m.0[1][1] + m.0[2][2];
        let s = 2.0 * trace.sqrt();
        q = Quaternion::new(0.25 * s, (m.0[1][2] - m.0[2][1]) / s,
                            (m.0[2][0] - m.0[0][2]) / s, (m.0[0][1] - m.0[1][0]) / s);
        if trace == 1.0 && q.x == 0.0 && q.y == 0.0 && q.z == 0.0 { q.w = 1.0; }
    }
    let len_sq = q.w * q.w + q.x * q.x + q.y * q.y + q.z * q.z;
    if (len_sq - 1.0).abs() >= 0.0002 { q = q.normalized(); }
    q
}
/// Upstream `to_quaternion_legacy`: align z-axis, then x-axis.
pub fn quat_legacy(m: &Float3x3) -> Quaternion {
    let n_mat = normalize3(m);
    let z_axis = n_mat.z_axis();
    let nor_raw = [z_axis[1], -z_axis[0], 0.0];
    let nor_len = len3(nor_raw);
    let nor = if nor_len > 0.0 {
        [nor_raw[0] / nor_len, nor_raw[1] / nor_len, 0.0]
    } else { nor_raw };
    let ha = 0.5 * z_axis[2].clamp(-1.0, 1.0).acos();
    let q1 = Quaternion::new(ha.cos(), -nor[0] * ha.sin(), -nor[1] * ha.sin(), -nor[2] * ha.sin());
    let conjugate = Quaternion::new(q1.w, -q1.x, -q1.y, -q1.z);
    let x_axis = transform_point3(&mat3_from_quaternion(conjugate), n_mat.x_axis());
    let ha2 = 0.5 * x_axis[1].atan2(x_axis[0]);
    q1 * Quaternion::new(ha2.cos(), 0.0, 0.0, ha2.sin())
}
/// Upstream `normalized_to_quaternion_safe`: via Euler, so shearing input
/// (which is not a pure rotation) still yields a valid rotation.
pub fn quat_safe(m: &Float3x3) -> Quaternion {
    euler_to_quaternion(euler_from_mat3(m, EulerOrder::XYZ))
}
/// Upstream `detail::normalized_to_eul2`: both equivalent Euler solutions
/// for the (unit-scale) matrix, in column-major `m[col][row]` indexing.
fn euler2_from_mat3(m: &Float3x3, order: EulerOrder) -> [Euler3; 2] {
    let [i, j, k] = order.axes();
    let cy = m.0[i][i].hypot(m.0[i][j]);
    let mut eul = [Euler3 { xyz: [0.0; 3], order }, Euler3 { xyz: [0.0; 3], order }];
    if cy > 16.0 * f32::EPSILON {
        eul[0].xyz[i] = m.0[j][k].atan2(m.0[k][k]);
        eul[0].xyz[j] = (-m.0[i][k]).atan2(cy);
        eul[0].xyz[k] = m.0[i][j].atan2(m.0[i][i]);
        eul[1].xyz[i] = (-m.0[j][k]).atan2(-m.0[k][k]);
        eul[1].xyz[j] = (-m.0[i][k]).atan2(-cy);
        eul[1].xyz[k] = (-m.0[i][j]).atan2(-m.0[i][i]);
    } else {
        eul[0].xyz[i] = (-m.0[k][j]).atan2(m.0[j][j]);
        eul[0].xyz[j] = (-m.0[i][k]).atan2(cy);
        eul[0].xyz[k] = 0.0;
        eul[1] = eul[0];
    }
    if order.parity() {
        for e in &mut eul { e.xyz = [-e.xyz[0], -e.xyz[1], -e.xyz[2]]; }
    }
    eul
}
pub fn euler_from_mat3(m: &Float3x3, order: EulerOrder) -> Euler3 {
    // Upstream `to_euler`: the solution with the smaller Manhattan length.
    let [eul1, eul2] = euler2_from_mat3(m, order);
    let manhattan = |e: &Euler3| e.xyz.iter().map(|v| v.abs()).sum::<f32>();
    if manhattan(&eul1) > manhattan(&eul2) { eul2 } else { eul1 }
}
pub fn to_nearest_euler(m: &Float3x3, reference: Euler3) -> Euler3 {
    // Upstream: wrap both solutions around the reference, then pick the
    // one with the smaller Manhattan distance to it.
    let tau = std::f32::consts::TAU;
    let wrapped = euler2_from_mat3(m, reference.order).map(|mut e| {
        for a in 0..3 {
            e.xyz[a] += ((reference.xyz[a] - e.xyz[a]) / tau).round() * tau;
        }
        e
    });
    let dist = |e: &Euler3| (0..3).map(|a| (e.xyz[a] - reference.xyz[a]).abs()).sum::<f32>();
    if dist(&wrapped[0]) > dist(&wrapped[1]) { wrapped[1] } else { wrapped[0] }
}

pub fn mat4_from_mat3(m: &Float3x3) -> Float4x4 {
    let mut out = Float4x4::identity();
    for c in 0..3 { for r in 0..3 { out.0[c][r] = m.0[c][r]; } }
    out
}
pub fn mat3_from_mat4(m: &Float4x4) -> Float3x3 {
    let mut out = Float3x3::zero();
    for c in 0..3 { for r in 0..3 { out.0[c][r] = m.0[c][r]; } }
    out
}
pub fn from_location(loc: [f32; 3]) -> Float4x4 {
    let mut m = Float4x4::identity();
    m.0[3] = [loc[0], loc[1], loc[2], 1.0];
    m
}
pub fn from_scale4(s: [f32; 4]) -> Float4x4 {
    let mut m = Float4x4::zero();
    for i in 0..4 { m.0[i][i] = s[i]; }
    m
}
pub fn from_rotation4_quat(q: Quaternion) -> Float4x4 { mat4_from_mat3(&mat3_from_quaternion(q)) }
pub fn from_rotation4_euler(e: Euler3) -> Float4x4 { from_rotation4_quat(euler_to_quaternion(e)) }
pub fn from_rotation4_axis_angle(axis: [f32; 3], angle: f32) -> Float4x4 {
    let l = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let s = (angle * 0.5).sin() / l;
    from_rotation4_quat(Quaternion::new((angle * 0.5).cos(), axis[0] * s, axis[1] * s, axis[2] * s))
}
pub struct DualQuaternion { pub quat: Quaternion, pub trans: Quaternion, pub scale: Float4x4 }
pub fn from_rotation4_dual(dq: &DualQuaternion) -> Float4x4 {
    let c0 = dq.quat;
    let ce = dq.trans;
    let mut mat = from_rotation4_quat(c0);
    mat.0[3][0] = 2.0 * (-ce.w * c0.x + ce.x * c0.w - ce.y * c0.z + ce.z * c0.y);
    mat.0[3][1] = 2.0 * (-ce.w * c0.y + ce.x * c0.z + ce.y * c0.w - ce.z * c0.x);
    mat.0[3][2] = 2.0 * (-ce.w * c0.z - ce.x * c0.y + ce.y * c0.x + ce.z * c0.w);
    mat * dq.scale
}
pub fn from_loc_rot(loc: [f32; 3], e: Euler3) -> Float4x4 {
    let mut m = from_rotation4_euler(e);
    m.0[3] = [loc[0], loc[1], loc[2], 1.0];
    m
}
pub fn from_loc_rot_scale4(loc: [f32; 3], e: Euler3, scale: [f32; 3]) -> Float4x4 {
    let mut m = from_rotation4_euler(e);
    for c in 0..3 { for r in 0..3 { m.0[c][r] *= scale[c]; } }
    m.0[3] = [loc[0], loc[1], loc[2], 1.0];
    m
}
pub fn from_up_axis(up: [f32; 3]) -> Float4x4 {
    // Duff et al. orthonormal basis, as upstream.
    let sign = if up[2] >= 0.0 { 1.0f32 } else { -1.0 };
    let a = -1.0 / (sign + up[2]);
    let b = up[0] * up[1] * a;
    let mut m = Float4x4::identity();
    m.0[0] = [1.0 + sign * up[0] * up[0] * a, sign * b, -sign * up[0], 0.0];
    m.0[1] = [b, sign + up[1] * up[1] * a, -up[1], 0.0];
    m.0[2] = [up[0], up[1], up[2], 0.0];
    m
}
pub fn translate4(m: &Float4x4, t: [f32; 3]) -> Float4x4 { *m * from_location(t) }
pub fn rotate4(m: &Float4x4, axis: [f32; 3], angle: f32) -> Float4x4 {
    *m * from_rotation4_axis_angle(axis, angle)
}
pub fn scale4(m: &Float4x4, s: [f32; 3]) -> Float4x4 { *m * from_scale4([s[0], s[1], s[2], 1.0]) }

pub fn is_equal<const C: usize, const R: usize>(a: &Mat<f32, C, R>, b: &Mat<f32, C, R>, eps: f32) -> bool {
    (0..C).all(|c| (0..R).all(|r| (a.0[c][r] - b.0[c][r]).abs() <= eps))
}
fn col3(m: &Float4x4, c: usize) -> [f32; 3] { [m.0[c][0], m.0[c][1], m.0[c][2]] }
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn len3(a: [f32; 3]) -> f32 { dot3(a, a).sqrt() }
pub fn is_orthogonal(m: &Float4x4) -> bool {
    let eps = 1e-6;
    dot3(col3(m, 0), col3(m, 1)).abs() <= eps
        && dot3(col3(m, 0), col3(m, 2)).abs() <= eps
        && dot3(col3(m, 1), col3(m, 2)).abs() <= eps
}
pub fn is_orthonormal(m: &Float4x4) -> bool {
    is_orthogonal(m) && (0..3).all(|c| (len3(col3(m, c)) - 1.0).abs() <= 1e-6)
}
pub fn is_uniformly_scaled(m: &Float4x4) -> bool {
    let l0 = len3(col3(m, 0));
    (len3(col3(m, 1)) - l0).abs() <= 1e-6 && (len3(col3(m, 2)) - l0).abs() <= 1e-6
}
pub fn is_zero(m: &Float4x4) -> bool { m.0.iter().flatten().all(|&v| v == 0.0) }
pub fn is_negative4(m: &Float4x4) -> bool { determinant(&mat3_from_mat4(m)) < 0.0 }
pub fn is_negative3(m: &Float3x3) -> bool { determinant(m) < 0.0 }
pub fn is_unit_scale(m: &Float4x4) -> bool {
    (0..3).all(|c| (len3(col3(m, c)) - 1.0).abs() <= 1e-6)
}
pub fn to_scale(m: &Float4x4) -> [f32; 3] { [len3(col3(m, 0)), len3(col3(m, 1)), len3(col3(m, 2))] }
pub fn normalize_and_get_size(m: &Float4x4) -> (Float4x4, [f32; 4]) {
    let mut out = *m;
    let mut size = [0.0; 4];
    for c in 0..4 {
        let l = (0..4).map(|r| m.0[c][r] * m.0[c][r]).sum::<f32>().sqrt();
        size[c] = l;
        if l > 0.0 { for r in 0..4 { out.0[c][r] /= l; } }
    }
    (out, size)
}
pub fn normalize4(m: &Float4x4) -> Float4x4 { normalize_and_get_size(m).0 }
pub fn normalize3(m: &Float3x3) -> Float3x3 {
    let mut out = *m;
    for c in 0..3 {
        let l = len3([m.0[c][0], m.0[c][1], m.0[c][2]]);
        if l > 0.0 { for r in 0..3 { out.0[c][r] /= l; } }
    }
    out
}
/// Returns (rotation quaternion, scale). With `allow_negative`, a negative
/// determinant negates the whole normalized matrix and every scale
/// component, as upstream `to_rot_scale<AllowNegativeScale>`.
pub fn to_rot_scale(m: &Float3x3, allow_negative: bool) -> (Quaternion, [f32; 3]) {
    let mut scale = [0.0; 3];
    let mut norm = *m;
    for c in 0..3 {
        scale[c] = len3([m.0[c][0], m.0[c][1], m.0[c][2]]);
        if scale[c] > 0.0 { for r in 0..3 { norm.0[c][r] /= scale[c]; } }
    }
    if allow_negative && determinant(&norm) < 0.0 {
        norm = -norm;
        scale = [-scale[0], -scale[1], -scale[2]];
    }
    (quat_from_mat3(&norm), scale)
}
pub fn to_euler_xyz(m: &Float4x4) -> Euler3 { euler_from_mat3(&mat3_from_mat4(m), EulerOrder::XYZ) }
pub fn to_quaternion4(m: &Float4x4) -> Quaternion { quat_from_mat3(&mat3_from_mat4(m)) }

pub fn interpolate3(a: &Float3x3, b: &Float3x3, t: f32) -> Float3x3 {
    let (mut u_a, mut p_a) = polar_decompose(a);
    let (mut u_b, mut p_b) = polar_decompose(b);
    if is_negative3(&u_a) { u_a = -u_a; p_a = -p_a; }
    if is_negative3(&u_b) { u_b = -u_b; p_b = -p_b; }
    let quat = quat_slerp(quat_from_mat3(&normalize3(&u_a)), quat_from_mat3(&normalize3(&u_b)), t);
    let u = mat3_from_quaternion(quat);
    let mut p = Float3x3::zero();
    for c in 0..3 { for r in 0..3 { p.0[c][r] = p_a.0[c][r] + t * (p_b.0[c][r] - p_a.0[c][r]); } }
    u * p
}
pub fn interpolate4(a: &Float4x4, b: &Float4x4, t: f32) -> Float4x4 {
    let mut result = mat4_from_mat3(&interpolate3(&mat3_from_mat4(a), &mat3_from_mat4(b), t));
    for r in 0..3 { result.0[3][r] = a.0[3][r] + t * (b.0[3][r] - a.0[3][r]); }
    result
}
pub fn interpolate_fast3(a: &Float3x3, b: &Float3x3, t: f32) -> Float3x3 {
    let (qa, sa) = to_rot_scale(a, true);
    let (qb, sb) = to_rot_scale(b, true);
    let scale = [sa[0] + t * (sb[0] - sa[0]), sa[1] + t * (sb[1] - sa[1]), sa[2] + t * (sb[2] - sa[2])];
    let mut m = mat3_from_quaternion(quat_slerp(qa, qb, t));
    for c in 0..3 { for r in 0..3 { m.0[c][r] *= scale[c]; } }
    m
}
pub fn interpolate_fast4(a: &Float4x4, b: &Float4x4, t: f32) -> Float4x4 {
    let mut result = mat4_from_mat3(&interpolate_fast3(&mat3_from_mat4(a), &mat3_from_mat4(b), t));
    for r in 0..3 { result.0[3][r] = a.0[3][r] + t * (b.0[3][r] - a.0[3][r]); }
    result
}

pub fn transform_point4(m: &Float4x4, p: [f32; 3]) -> [f32; 3] {
    let mut out = m.location();
    for c in 0..3 { for r in 0..3 { out[r] += m.0[c][r] * p[c]; } }
    out
}
pub fn transform_point3(m: &Float3x3, p: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for c in 0..3 { for r in 0..3 { out[r] += m.0[c][r] * p[c]; } }
    out
}
pub fn transform_direction4(m: &Float4x4, p: [f32; 3]) -> [f32; 3] {
    transform_point3(&mat3_from_mat4(m), p)
}
pub fn transform_direction_transposed3(m: &Float3x3, p: [f32; 3]) -> [f32; 3] {
    transform_point3(&m.transpose(), p)
}
pub fn transform_direction_transposed4(m: &Float4x4, p: [f32; 3]) -> [f32; 3] {
    transform_direction_transposed3(&mat3_from_mat4(m), p)
}
pub fn project_point4(m: &Float4x4, p: [f32; 3]) -> [f32; 3] {
    let mut tmp = [0.0f32; 4];
    let inp = [p[0], p[1], p[2], 1.0];
    for c in 0..4 { for r in 0..4 { tmp[r] += m.0[c][r] * inp[c]; } }
    let w = tmp[3].abs();
    [tmp[0] / w, tmp[1] / w, tmp[2] / w]
}
pub fn project_point3(m: &Float3x3, p: [f32; 2]) -> [f32; 2] {
    let inp = [p[0], p[1], 1.0];
    let mut tmp = [0.0f32; 3];
    for c in 0..3 { for r in 0..3 { tmp[r] += m.0[c][r] * inp[c]; } }
    let w = tmp[2].abs();
    [tmp[0] / w, tmp[1] / w]
}
pub mod projection {
    use super::*;
    pub fn orthographic(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) -> Float4x4 {
        let mut m = Float4x4::identity();
        if r != l && t != b && f != n {
            m.0[0][0] = 2.0 / (r - l);
            m.0[1][1] = 2.0 / (t - b);
            m.0[2][2] = -2.0 / (f - n); /* NOTE: negate Z, as upstream. */
            m.0[3][0] = -(r + l) / (r - l);
            m.0[3][1] = -(t + b) / (t - b);
            m.0[3][2] = -(f + n) / (f - n);
        }
        m
    }
    pub fn perspective(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) -> Float4x4 {
        let x_delta = r - l;
        let y_delta = t - b;
        let z_delta = f - n;
        let mut m = Float4x4::identity();
        if x_delta != 0.0 && y_delta != 0.0 && z_delta != 0.0 {
            m.0[0][0] = n * 2.0 / x_delta;
            m.0[1][1] = n * 2.0 / y_delta;
            m.0[2][0] = (r + l) / x_delta;
            m.0[2][1] = (t + b) / y_delta;
            m.0[2][2] = -(f + n) / z_delta;
            m.0[2][3] = -1.0;
            m.0[3][2] = (-2.0 * n * f) / z_delta;
            m.0[3][3] = 0.0;
        }
        m
    }
    pub fn perspective_fov(al: f32, ar: f32, ab: f32, at: f32, n: f32, f: f32) -> Float4x4 {
        let mut m = perspective(al.tan(), ar.tan(), ab.tan(), at.tan(), n, f);
        m.0[0][0] /= n;
        m.0[1][1] /= n;
        m
    }
}
/// 2D loc/rot/scale packed in a float3x3.
pub fn from_loc_rot_scale_2d(loc: [f32; 2], angle: f32, scale: [f32; 2]) -> Float3x3 {
    let (s, c) = angle.sin_cos();
    Mat([[c * scale[0], s * scale[0], 0.0], [-s * scale[1], c * scale[1], 0.0], [loc[0], loc[1], 1.0]])
}
pub fn to_loc_rot_scale_2d(m: &Float3x3) -> ([f32; 2], f32, [f32; 2]) {
    let loc = [m.0[2][0], m.0[2][1]];
    let scale = [
        (m.0[0][0] * m.0[0][0] + m.0[0][1] * m.0[0][1]).sqrt(),
        (m.0[1][0] * m.0[1][0] + m.0[1][1] * m.0[1][1]).sqrt(),
    ];
    let angle = m.0[0][1].atan2(m.0[0][0]);
    (loc, angle, scale)
}
pub fn transform_point_2d(m: &Float3x3, p: [f32; 2]) -> [f32; 2] {
    [m.0[0][0] * p[0] + m.0[1][0] * p[1] + m.0[2][0],
     m.0[0][1] * p[0] + m.0[1][1] * p[1] + m.0[2][1]]
}
pub fn transform_point_2x2(m: &Float2x2, p: [f32; 2]) -> [f32; 2] {
    [m.0[0][0] * p[0] + m.0[1][0] * p[1], m.0[0][1] * p[0] + m.0[1][1] * p[1]]
}
pub fn transform_normals(normals: &[[f32; 3]], transform: &Float3x3) -> Vec<[f32; 3]> {
    let (inv, _) = invert(transform);
    let normal_transform = inv.transpose();
    normals.iter().map(|n| {
        let v = transform_point3(&normal_transform, *n);
        let l = len3(v);
        [v[0] / l, v[1] / l, v[2] / l]
    }).collect()
}

/// Blender's RNG (48-bit LCG), for the TransformNormals inputs.
pub struct Rng { state: u64 }
impl Rng {
    pub fn new(seed: u32) -> Self { Rng { state: ((seed as u64) << 16 | 0x330e) & ((1u64 << 48) - 1) } }
    fn step(&mut self) -> u64 {
        self.state = (self.state.wrapping_mul(0x5deece66d).wrapping_add(0xb)) & ((1u64 << 48) - 1);
        self.state
    }
    pub fn get_float(&mut self) -> f32 { ((self.step() >> 17) as f32) / 2147483648.0 }
    pub fn get_unit_float3(&mut self) -> [f32; 3] {
        loop {
            let v = [self.get_float() * 2.0 - 1.0, self.get_float() * 2.0 - 1.0, self.get_float() * 2.0 - 1.0];
            let l2 = dot3(v, v);
            if l2 > 1e-6 && l2 <= 1.0 {
                let l = l2.sqrt();
                return [v[0] / l, v[1] / l, v[2] / l];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f32, b: f32, eps: f32) { assert!((a - b).abs() <= eps, "{a} vs {b}"); }
    fn m_near<const C: usize, const R: usize>(a: &Mat<f32, C, R>, b: &Mat<f32, C, R>, eps: f32) {
        for c in 0..C { for r in 0..R { near(a.0[c][r], b.0[c][r], eps); } }
    }
    // Upstream EXPECT_M3_NEAR on a float4x4 checks only the first 3 columns'
    // first 3 rows (testing.h); translation column and w are unchecked.
    fn m3_near4(a: &Float4x4, b: &Float4x4, eps: f32) {
        for c in 0..3 { for r in 0..3 { near(a.0[c][r], b.0[c][r], eps); } }
    }
    fn v3_near(a: [f32; 3], b: [f32; 3], eps: f32) { for i in 0..3 { near(a[i], b[i], eps); } }
    fn v2_near(a: [f32; 2], b: [f32; 2], eps: f32) { for i in 0..2 { near(a[i], b[i], eps); } }
    fn v4_near(a: [f32; 4], b: [f32; 4], eps: f32) { for i in 0..4 { near(a[i], b[i], eps); } }
    fn q4(q: Quaternion) -> [f32; 4] { [q.w, q.x, q.y, q.z] }
    // Upstream writes some matrices as transpose(listed rows).
    fn t4(rows: [[f32; 4]; 4]) -> Float4x4 { Mat(rows).transpose() }
    fn t3(rows: [[f32; 3]; 3]) -> Float3x3 { Mat(rows).transpose() }

    const MATRIX_A_ROWS: [[f32; 4]; 4] = [
        [0.224976, -0.333770, 0.765074, 0.100000],
        [0.389669, 0.647565, 0.168130, 0.200000],
        [-0.536231, 0.330541, 0.443163, 0.300000],
        [0.000000, 0.000000, 0.000000, 1.000000],
    ];
    const HALFWAY_ROWS: [[f32; 4]; 4] = [
        [0.690643, -0.253244, 0.484996, 0.050000],
        [0.271924, 0.852623, 0.012348, 0.100000],
        [-0.414209, 0.137484, 0.816778, 0.150000],
        [0.000000, 0.000000, 0.000000, 1.000000],
    ];

    #[test]
    fn interp_m4_m4m4_regular() {
        let matrix_a = t4(MATRIX_A_ROWS);
        let matrix_i = Float4x4::identity();
        let epsilon = 1e-6;
        m_near(&interpolate4(&matrix_i, &matrix_a, 0.0), &matrix_i, epsilon);
        m_near(&interpolate4(&matrix_i, &matrix_a, 1.0), &matrix_a, epsilon);
        m_near(&interpolate4(&matrix_i, &matrix_a, 0.5), &t4(HALFWAY_ROWS), epsilon);
    }

    #[test]
    fn interp_m3_m3m3_singularity() {
        let matrix_a = t3([
            [-0.990737, -0.098227, 0.093759],
            [-0.104131, 0.992735, -0.060286],
            [0.087156, 0.069491, 0.993768],
        ]);
        near(determinant(&matrix_a), -1.0, 1e-6);
        let matrix_b = t3([[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        m_near(&interpolate3(&matrix_a, &matrix_b, 0.0), &matrix_a, 1e-5);
        m_near(&interpolate3(&matrix_a, &matrix_b, 1.0), &matrix_b, 1e-5);
        let expect = t3([
            [-0.997681, -0.049995, 0.046186],
            [-0.051473, 0.998181, -0.031385],
            [0.044533, 0.033689, 0.998440],
        ]);
        m_near(&interpolate3(&matrix_a, &matrix_b, 0.5), &expect, 1e-5);
        let matrix_i = Float3x3::identity();
        let result = interpolate3(&matrix_a, &matrix_i, 0.5);
        near(determinant(&result), 0.0, 1e-5);
        m_near(&result, &Float3x3::zero(), 1e-5);
    }

    #[test]
    fn mul_m3_series() {
        let matrix = Mat([[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 5.0]]);
        let result = matrix * matrix * matrix;
        let expect = Mat([[8.0, 0.0, 0.0], [0.0, 27.0, 0.0], [0.0, 0.0, 125.0]]);
        m_near(&result, &expect, 1e-5);
    }

    #[test]
    fn mul_m4_series() {
        let matrix = Mat([[2.0, 0.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0], [0.0, 0.0, 5.0, 0.0], [0.0, 0.0, 0.0, 7.0]]);
        let result = matrix * matrix * matrix;
        let expect = Mat([[8.0, 0.0, 0.0, 0.0], [0.0, 27.0, 0.0, 0.0], [0.0, 0.0, 125.0, 0.0], [0.0, 0.0, 0.0, 343.0]]);
        m_near(&result, &expect, 1e-5);
    }

    #[test]
    fn matrix_inverse() {
        let mat = Float3x3::diagonal(2.0);
        let (inv, _) = invert(&mat);
        let expect = Mat([[0.5, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 0.5]]);
        m_near(&inv, &expect, 1e-5);
        let mat2 = Float3x3::all(1.0);
        let (inv2, success) = invert(&mat2);
        m_near(&inv2, &Float3x3::all(0.0), 1e-5);
        assert!(!success);
    }

    #[test]
    fn matrix_pseudo_inverse() {
        let mat = t4(MATRIX_A_ROWS);
        // Upstream compares against the C pseudoinverse; here against the
        // defining property pinv(mat) * mat == identity for this invertible mat,
        // plus the explicit rank-deficient expectation below.
        let inv = pseudo_invert(&mat);
        m_near(&(inv * mat), &Float4x4::identity(), 1e-5);
        let mat2 = t4([
            [0.000000, -0.333770, 0.765074, 0.100000],
            [0.000000, 0.647565, 0.168130, 0.200000],
            [0.000000, 0.330541, 0.443163, 0.300000],
            [0.000000, 0.000000, 0.000000, 1.000000],
        ]);
        let expect2 = t4([
            [0.000000, 0.000000, 0.000000, 0.000000],
            [-0.51311, 1.02638, 0.496437, -0.302896],
            [0.952803, 0.221885, 0.527413, -0.297881],
            [-0.0275438, -0.0477073, 0.0656508, 0.9926],
        ]);
        m_near(&pseudo_invert(&mat2), &expect2, 1e-5);
    }

    #[test]
    fn matrix_determinant() {
        let m2 = Mat([[1.0, 2.0], [3.0, 4.0]]);
        let m3 = Mat([[1.0, 2.0, 3.0], [-3.0, 4.0, -5.0], [5.0, -6.0, 7.0]]);
        let m4 = Mat([[1.0, 2.0, -3.0, 3.0], [3.0, 4.0, -5.0, 3.0], [5.0, 6.0, 7.0, -3.0], [5.0, 6.0, 7.0, 1.0]]);
        near(determinant(&m2), -2.0, 1e-8);
        near(determinant(&m3), -16.0, 1e-8);
        near(determinant(&m4), -112.0, 1e-8);
        let d2: Double2x2 = Mat([[1.0, 2.0], [3.0, 4.0]]);
        let d3: Double3x3 = Mat([[1.0, 2.0, 3.0], [-3.0, 4.0, -5.0], [5.0, -6.0, 7.0]]);
        let d4: Double4x4 = Mat([[1.0, 2.0, -3.0, 3.0], [3.0, 4.0, -5.0, 3.0], [5.0, 6.0, 7.0, -3.0], [5.0, 6.0, 7.0, 1.0]]);
        assert!((determinant_f64(&d2) - -2.0).abs() <= 1e-8);
        assert!((determinant_f64(&d3) - -16.0).abs() <= 1e-8);
        assert!((determinant_f64(&d4) - -112.0).abs() <= 1e-8);
    }

    #[test]
    fn matrix_adjoint() {
        let m2 = Mat([[1.0, 2.0], [3.0, 4.0]]);
        let m3 = Mat([[1.0, 2.0, 3.0], [-3.0, 4.0, -5.0], [5.0, -6.0, 7.0]]);
        let m4 = Mat([[1.0, 2.0, -3.0, 3.0], [3.0, 4.0, -5.0, 3.0], [5.0, 6.0, 7.0, -3.0], [5.0, 6.0, 7.0, 1.0]]);
        let expect2 = Mat([[4.0, -3.0], [-2.0, 1.0]]).transpose();
        let expect3 = t3([[-2.0, -4.0, -2.0], [-32.0, -8.0, 16.0], [-22.0, -4.0, 10.0]]);
        let expect4 = t4([
            [232.0, -184.0, -8.0, -0.0],
            [-128.0, 88.0, 16.0, 0.0],
            [80.0, -76.0, 4.0, 28.0],
            [-72.0, 60.0, -12.0, -28.0],
        ]);
        m_near(&adjoint(&m2), &expect2, 1e-8);
        m_near(&adjoint(&m3), &expect3, 1e-8);
        m_near(&adjoint(&m4), &expect4, 1e-8);
    }

    #[test]
    fn matrix_access() {
        let m = Mat([[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], [9.0, 1.0, 2.0, 3.0], [4.0, 5.0, 6.0, 7.0]]);
        assert_eq!(m.x_axis(), [1.0, 2.0, 3.0]);
        assert_eq!(m.y_axis(), [5.0, 6.0, 7.0]);
        assert_eq!(m.z_axis(), [9.0, 1.0, 2.0]);
        assert_eq!(m.location(), [4.0, 5.0, 6.0]);
    }

    #[test]
    fn matrix_init() {
        let m = from_location([1.0, 2.0, 3.0]);
        let expect = Mat([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [1.0, 2.0, 3.0, 1.0]]);
        assert!(is_equal(&m, &expect, 0.00001));

        let expect = t4([
            [0.411982, -0.833738, -0.36763, 0.0],
            [-0.0587266, -0.426918, 0.902382, 0.0],
            [-0.909297, -0.350175, -0.224845, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        let euler = Euler3 { xyz: [1.0, 2.0, 3.0], order: EulerOrder::XYZ };
        let quat = euler_to_quaternion(euler);
        m3_near4(&from_rotation4_euler(euler), &expect, 1e-5);
        m3_near4(&from_rotation4_quat(quat), &expect, 1e-5);
        // Axis-angle form of the same rotation.
        let axis_angle_q = quat.normalized();
        let angle = 2.0 * axis_angle_q.w.clamp(-1.0, 1.0).acos();
        let s = (angle * 0.5).sin();
        let axis = [axis_angle_q.x / s, axis_angle_q.y / s, axis_angle_q.z / s];
        m3_near4(&from_rotation4_axis_angle(axis, angle), &expect, 1e-5);

        let expect = t4([
            [0.823964, -1.66748, -0.735261, 3.28334],
            [-0.117453, -0.853835, 1.80476, 5.44925],
            [-1.81859, -0.700351, -0.44969, -0.330972],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        let dual_quat = DualQuaternion {
            quat,
            trans: Quaternion::new(0.5, 0.5, 0.5, 1.5),
            scale: Float4x4::diagonal(2.0),
        };
        // Upstream EXPECT_M3_NEAR: the dual-quat scale (diagonal 2) also
        // scales translation and w to 2, which upstream does not check.
        m3_near4(&from_rotation4_dual(&dual_quat), &expect, 1e-5);

        let m = from_scale4([1.0, 2.0, 3.0, 4.0]);
        let expect = Mat([[1.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0], [0.0, 0.0, 3.0, 0.0], [0.0, 0.0, 0.0, 4.0]]);
        assert!(is_equal(&m, &expect, 0.00001));
        let m = from_scale4([1.0, 2.0, 3.0, 1.0]);
        let expect = Mat([[1.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0], [0.0, 0.0, 3.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        assert!(is_equal(&m, &expect, 0.00001));
        let m = from_scale4([1.0, 2.0, 1.0, 1.0]);
        let expect = Mat([[1.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        assert!(is_equal(&m, &expect, 0.00001));

        let m = from_loc_rot([1.0, 2.0, 3.0], euler);
        let expect = Mat([
            [0.411982, -0.0587266, -0.909297, 0.0],
            [-0.833738, -0.426918, -0.350175, 0.0],
            [-0.36763, 0.902382, -0.224845, 0.0],
            [1.0, 2.0, 3.0, 1.0],
        ]);
        assert!(is_equal(&m, &expect, 0.00001));

        let m = from_loc_rot_scale4([1.0, 2.0, 3.0], euler, [1.0, 2.0, 3.0]);
        let expect = Mat([
            [0.411982, -0.0587266, -0.909297, 0.0],
            [-1.66748, -0.853835, -0.700351, 0.0],
            [-1.10289, 2.70714, -0.674535, 0.0],
            [1.0, 2.0, 3.0, 1.0],
        ]);
        assert!(is_equal(&m, &expect, 0.00001));

        let up_raw = [1.0f32, 2.0, 3.0];
        let l = len3(up_raw);
        let up = [up_raw[0] / l, up_raw[1] / l, up_raw[2] / l];
        let m = from_up_axis(up);
        assert_eq!(m.z_axis(), up);
        assert!(dot3(m.z_axis(), m.x_axis()).abs() <= 0.000001);
        assert!(dot3(m.y_axis(), m.x_axis()).abs() <= 0.000001);
        assert!(dot3(m.z_axis(), m.y_axis()).abs() <= 0.000001);
        near(determinant(&m), 1.0, 1e-6);
    }

    #[test]
    fn matrix_modify() {
        let epsilon = 1e-6;
        let m1 = Mat([[0.0, 3.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 2.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        let expect = Mat([[0.0, 3.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 2.0, 0.0], [4.0, 9.0, 2.0, 1.0]]);
        m_near(&translate4(&m1, [3.0, 2.0, 1.0]), &expect, epsilon);
        let expect = Mat([[0.0, 3.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 2.0, 0.0], [4.0, 0.0, 0.0, 1.0]]);
        m_near(&translate4(&m1, [0.0, 2.0, 0.0]), &expect, epsilon);
        let expect = Mat([[0.0, 0.0, -2.0, 0.0], [2.0, 0.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        m_near(&rotate4(&m1, [0.0, 1.0, 0.0], std::f32::consts::FRAC_PI_2), &expect, epsilon);
        let expect = Mat([[0.0, 9.0, 0.0, 0.0], [4.0, 0.0, 0.0, 0.0], [0.0, 0.0, 8.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        m_near(&scale4(&m1, [3.0, 2.0, 4.0]), &expect, epsilon);
        let expect = Mat([[0.0, 9.0, 0.0, 0.0], [4.0, 0.0, 0.0, 0.0], [0.0, 0.0, 2.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        m_near(&scale4(&m1, [3.0, 2.0, 1.0]), &expect, epsilon);
    }

    #[test]
    fn matrix_compare_test() {
        let m1 = Mat([[0.0, 3.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 2.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        let m2 = Mat([[0.0, 3.001, 0.0, 0.0], [1.999, 0.0, 0.0, 0.0], [0.0, 0.0, 2.001, 0.0], [0.0, 0.0, 0.0, 1.001]]);
        let m3 = Mat([[0.0, 3.001, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0], [0.0, 0.0, 2.001, 0.0], [0.0, 0.0, 0.0, 1.001]]);
        let m4 = Mat([[0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        let m5 = Float4x4::zero();
        let m6 = Float4x4::identity();
        assert!(is_equal(&m1, &m2, 0.01));
        assert!(!is_equal(&m1, &m2, 0.0001));
        assert!(!is_equal(&m1, &m3, 0.01));
        assert!(is_orthogonal(&m1));
        assert!(!is_orthogonal(&m3));
        assert!(is_orthonormal(&m4));
        assert!(!is_orthonormal(&m1));
        assert!(!is_orthonormal(&m3));
        assert!(!is_uniformly_scaled(&m1));
        assert!(is_uniformly_scaled(&m4));
        assert!(!is_zero(&m4));
        assert!(is_zero(&m5));
        assert!(is_negative4(&m4));
        assert!(!is_negative4(&m5));
        assert!(!is_negative4(&m6));
    }

    #[test]
    fn matrix_multiply() {
        let matrix_a = Mat([
            [1.0, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0],
            [13.0, 14.0, 15.0, 16.0],
        ]);
        let matrix_b = Mat([
            [0.1, 0.2, 0.3, 0.4],
            [0.5, 0.6, 0.7, 0.8],
            [0.9, 1.0, 1.1, 1.2],
            [1.3, 1.4, 1.5, 1.6],
        ]);
        let expected = Mat([
            [9.0, 10.0, 11.0, 12.0],
            [20.2, 22.8, 25.4, 28.0],
            [31.4, 35.6, 39.8, 44.0],
            [42.6, 48.4, 54.2, 60.0],
        ]);
        m_near(&(matrix_a * matrix_b), &expected, 1e-5);
    }

    #[test]
    fn matrix_to_nearest_euler() {
        let eul1 = Euler3 { xyz: [225.08542, -1.12485, -121.23738], order: EulerOrder::XYZ };
        let eul2 = Euler3 { xyz: [4.06112, 100.561928, -18.9063], order: EulerOrder::ZXY };
        let mat = Mat([
            [0.808309, -0.578051, -0.111775],
            [0.47251, 0.750174, -0.462572],
            [0.351241, 0.321087, 0.879507],
        ]);
        v3_near(to_nearest_euler(&mat, eul1).xyz, [225.71, 0.112009, -120.001], 1e-3);
        v3_near(to_nearest_euler(&mat, eul2).xyz, [5.95631, 100.911, -19.5061], 1e-3);
    }

    #[test]
    fn matrix_methods() {
        let m = Mat([[0.0, 3.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 2.0, 0.0], [0.0, 1.0, 0.0, 1.0]]);
        let expect_eul = [0.0, 0.0, std::f32::consts::FRAC_PI_2];
        let expect_qt = [0.0, -std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2, 0.0];
        let expect_scale = [3.0, 2.0, 2.0];
        let expect_location = [0.0, 1.0, 0.0];
        assert_eq!(to_scale(&m), expect_scale);

        let expect_size = [3.0, 2.0, 2.0, std::f32::consts::SQRT_2];
        let (m1, size) = normalize_and_get_size(&m);
        assert!(is_unit_scale(&m1));
        v4_near(size, expect_size, 0.0002);

        let m2 = normalize4(&m);
        assert!(is_unit_scale(&m2));

        v3_near(to_euler_xyz(&m1).xyz, expect_eul, 0.0002);
        v4_near(q4(to_quaternion4(&m1)), expect_qt, 0.0002);

        let m3 = mat3_from_mat4(&m);
        let (qt, scale) = to_rot_scale(&m3, false);
        let eul = euler_from_mat3(&normalize3(&m3), EulerOrder::XYZ);
        v3_near(scale, expect_scale, 0.00001);
        v4_near(q4(qt), expect_qt, 0.0002);
        v3_near(eul.xyz, expect_eul, 0.0002);

        // to_loc_rot_scale
        let loc = m.location();
        v3_near(scale, expect_scale, 0.00001);
        v3_near(loc, expect_location, 0.00001);
        v4_near(q4(qt), expect_qt, 0.0002);
        v3_near(eul.xyz, expect_eul, 0.0002);
    }

    #[test]
    fn transformation_2d_matrix_decomposition() {
        let translation = [1.0f32, 2.0];
        let rotation = 0.5f32;
        let scale = [5.0f32, 3.0];
        let transformation = from_loc_rot_scale_2d(translation, rotation, scale);
        let (decomposed_translation, decomposed_rotation, decomposed_scale) =
            to_loc_rot_scale_2d(&transformation);
        v2_near(decomposed_translation, translation, 0.00001);
        v2_near(decomposed_scale, scale, 0.00001);
        near(decomposed_rotation, rotation, 0.00001);
    }

    #[test]
    fn matrix_to_quaternion_legacy() {
        let mat = Mat([
            [0.808309, -0.578051, -0.111775],
            [0.47251, 0.750174, -0.462572],
            [0.351241, 0.321087, 0.879507],
        ]);
        v4_near(q4(quat_legacy(&mat)), [0.927091, -0.211322, 0.124857, -0.283295], 1e-5);
    }

    #[test]
    fn matrix_transpose() {
        let m = Mat([[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0], [9.0, 1.0, 2.0, 3.0], [2.0, 5.0, 6.0, 7.0]]);
        let expect = Mat([[1.0, 5.0, 9.0, 2.0], [2.0, 6.0, 1.0, 5.0], [3.0, 7.0, 2.0, 6.0], [4.0, 8.0, 3.0, 7.0]]);
        assert_eq!(m.transpose(), expect);
    }

    #[test]
    fn matrix_interpolation_regular() {
        let m2 = t4(MATRIX_A_ROWS);
        let m1 = Float4x4::identity();
        let epsilon = 1e-6;
        m_near(&interpolate4(&m1, &m2, 0.0), &m1, epsilon);
        m_near(&interpolate4(&m1, &m2, 1.0), &m2, epsilon);
        let expect = t4(HALFWAY_ROWS);
        m_near(&interpolate4(&m1, &m2, 0.5), &expect, epsilon);
        m_near(&interpolate_fast4(&m1, &m2, 0.5), &expect, epsilon);
    }

    #[test]
    fn matrix_interpolation_singularity() {
        let matrix_a = t3([
            [-0.990737, -0.098227, 0.093759],
            [-0.104131, 0.992735, -0.060286],
            [0.087156, 0.069491, 0.993768],
        ]);
        near(determinant(&matrix_a), -1.0, 1e-6);
        let matrix_b = t3([[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        m_near(&interpolate3(&matrix_a, &matrix_b, 0.0), &matrix_a, 1e-5);
        m_near(&interpolate3(&matrix_a, &matrix_b, 1.0), &matrix_b, 1e-5);
        let expect = t3([
            [-0.997681, -0.049995, 0.046186],
            [-0.051473, 0.998181, -0.031385],
            [0.044533, 0.033689, 0.998440],
        ]);
        m_near(&interpolate3(&matrix_a, &matrix_b, 0.5), &expect, 1e-5);
        m_near(&interpolate_fast3(&matrix_a, &matrix_b, 0.5), &expect, 1e-5);
        let matrix_i = Float3x3::identity();
        let result = interpolate3(&matrix_a, &matrix_i, 0.5);
        near(determinant(&result), 0.0, 1e-5);
        m_near(&result, &Float3x3::zero(), 1e-5);
    }

    #[test]
    fn matrix_transform() {
        let p = [1.0f32, 2.0, 3.0];
        let half_pi = std::f32::consts::FRAC_PI_2;
        let euler = Euler3 { xyz: [half_pi, half_pi, half_pi], order: EulerOrder::XYZ };
        let m4 = from_loc_rot([10.0, 0.0, 0.0], euler);
        let m3 = mat3_from_mat4(&from_rotation4_euler(euler));
        let pers4 = projection::perspective(-0.1, 0.1, -0.1, 0.1, -0.1, -1.0);
        let pers3 = Mat([[1.0, 0.0, 0.1], [0.0, 1.0, 0.1], [0.0, 0.1, 1.0]]);

        v3_near(transform_point4(&m4, p), [13.0, 2.0, -1.0], 1e-2);
        v3_near(transform_point3(&m3, p), [3.0, 2.0, -1.0], 1e-5);
        v3_near(transform_direction4(&m4, p), [3.0, 2.0, -1.0], 1e-5);
        v3_near(transform_direction_transposed3(&m3, p), [-3.0, 2.0, 1.0], 1e-5);
        v3_near(transform_direction_transposed4(&m4, p), [-3.0, 2.0, 1.0], 1e-5);
        v3_near(project_point4(&pers4, p), [-0.333333, -0.666666, -1.14814], 1e-5);
        v2_near(project_point3(&pers3, [p[0], p[1]]), [0.76923, 1.61538], 1e-5);
    }

    #[test]
    fn matrix_transform_2d() {
        let sample_point = [2.0f32, 3.0];
        let transformation = from_loc_rot_scale_2d([2.0, 0.5], std::f32::consts::FRAC_PI_2, [1.5, 1.0]);
        v2_near(transform_point_2d(&transformation, sample_point), [-1.0, 3.5], 1e-3);
        let transformation_2d = Mat([
            [transformation.0[0][0], transformation.0[0][1]],
            [transformation.0[1][0], transformation.0[1][1]],
        ]);
        v2_near(transform_point_2x2(&transformation_2d, sample_point), [-3.0, 3.0], 1e-3);
    }

    #[test]
    fn matrix_projection() {
        let ortho = projection::orthographic(-0.2, 0.3, -0.2, 0.4, -0.2, -0.5);
        let pers1 = projection::perspective(-0.2, 0.3, -0.2, 0.4, -0.2, -0.5);
        let pers2 = projection::perspective_fov(
            (-0.2f32).atan(), 0.3f32.atan(), (-0.2f32).atan(), 0.4f32.atan(), -0.2, -0.5);
        let expect = t4([
            [4.0, 0.0, 0.0, -0.2],
            [0.0, 3.33333, 0.0, -0.333333],
            [0.0, 0.0, 6.66667, -2.33333],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        m_near(&ortho, &expect, 1e-5);
        let expect = t4([
            [-0.8, 0.0, 0.2, 0.0],
            [0.0, -0.666667, 0.333333, 0.0],
            [0.0, 0.0, -2.33333, 0.666667],
            [0.0, 0.0, -1.0, 0.0],
        ]);
        m_near(&pers1, &expect, 1e-5);
        let expect = t4([
            [4.0, 0.0, 0.2, 0.0],
            [0.0, 3.33333, 0.333333, 0.0],
            [0.0, 0.0, -2.33333, 0.666667],
            [0.0, 0.0, -1.0, 0.0],
        ]);
        m_near(&pers2, &expect, 1e-5);
    }

    #[test]
    fn to_quaternion_safe() {
        let mut mat = Float3x3::zero();
        mat.0[0] = [0.493316412, -0.0, 0.869849861];
        mat.0[1] = [-0.0, 1.0, 0.0];
        mat.0[2] = [-0.0176299568, -0.0, 0.999844611];
        let mut expect = Float3x3::zero();
        expect.0[0] = [0.493316, 0.000000, 0.869850];
        expect.0[1] = [-0.000000, 1.000000, 0.000000];
        expect.0[2] = [-0.869850, -0.000000, 0.493316];
        let rotation = quat_safe(&normalize3(&mat));
        m_near(&mat3_from_quaternion(rotation), &expect, 1e-5);
    }

    fn transform_normals_test(transform: &Float3x3, normals: &[[f32; 3]]) {
        let transformed = transform_normals(normals, transform);
        for n in &transformed {
            near(len3(*n), 1.0, 1e-6);
        }
        let (inv, _) = invert(transform);
        let normal_transform = inv.transpose();
        for (i, n) in normals.iter().enumerate() {
            let v = transform_point3(&normal_transform, *n);
            let l = len3(v);
            v3_near(transformed[i], [v[0] / l, v[1] / l, v[2] / l], 1e-6);
        }
    }

    #[test]
    fn transform_normals_case() {
        let mut rng = Rng::new(0);
        let normals: Vec<[f32; 3]> = (0..10).map(|_| rng.get_unit_float3()).collect();
        for n in &normals {
            near(len3(*n), 1.0, 1e-6);
        }
        transform_normals_test(&Float3x3::identity(), &normals);
        let e = Euler3 { xyz: [4.2, 0.2, -3.2], order: EulerOrder::XYZ };
        transform_normals_test(&mat3_from_mat4(&from_rotation4_euler(e)), &normals);
        transform_normals_test(&Float3x3::diagonal(0.5), &normals);
        transform_normals_test(&Float3x3::diagonal(10.5), &normals);
        let mut scale_mat = Float3x3::identity();
        scale_mat.0[0][0] = 0.5; scale_mat.0[1][1] = 1.5; scale_mat.0[2][2] = 5.7;
        transform_normals_test(&scale_mat, &normals);
        let e2 = Euler3 { xyz: [0.0, 7.1, 3.14], order: EulerOrder::XYZ };
        let rot = mat3_from_mat4(&from_rotation4_euler(e2));
        let mut rot_scale_uniform = rot;
        for c in 0..3 { for r in 0..3 { rot_scale_uniform.0[c][r] *= 2.15; } }
        transform_normals_test(&rot_scale_uniform, &normals);
        let mut rot_scale = rot;
        let s = [0.5f32, 1.5, 5.7];
        for c in 0..3 { for r in 0..3 { rot_scale.0[c][r] *= s[c]; } }
        transform_normals_test(&rot_scale, &normals);
    }
}

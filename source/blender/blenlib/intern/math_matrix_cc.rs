//! Rust equivalent of upstream Blender `source/blender/blenlib/intern/math_matrix.cc`
//! (commit 7d892b4e), namespace `blender::math`. Matrices are column-major
//! `[[T; N]; N]` (`mat[col][row]`); quaternions are `[w, x, y, z]`.
//! Eigen is replaced by Gaussian elimination and a one-sided Jacobi SVD;
//! explicit template instantiations become generics. Threading is omitted
//! (transform loops are sequential, same results).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_matrix.cc";
pub const ORIGINAL_LINES: u32 = 698;
pub const STATUS: &str = "written";

pub trait MatScalar: Copy + PartialOrd {
    fn to_f64(self) -> f64;
    fn from_f64(v: f64) -> Self;
}
impl MatScalar for f32 {
    fn to_f64(self) -> f64 { self as f64 }
    fn from_f64(v: f64) -> Self { v as f32 }
}
impl MatScalar for f64 {
    fn to_f64(self) -> f64 { self }
    fn from_f64(v: f64) -> Self { v }
}
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];

fn to_f64_mat<T: MatScalar, const N: usize>(m: [[T; N]; N]) -> [[f64; N]; N] {
    m.map(|col| col.map(|v| v.to_f64()))
}
fn from_f64_mat<T: MatScalar, const N: usize>(m: [[f64; N]; N]) -> [[T; N]; N] {
    m.map(|col| col.map(|v| T::from_f64(v)))
}
/// Original: `operator*` for square matrices (incl. float3x3/float4x4 specializations).
pub fn mat_mul<T: MatScalar, const N: usize>(a: [[T; N]; N], b: [[T; N]; N]) -> [[T; N]; N] {
    let (a, b) = (to_f64_mat(a), to_f64_mat(b));
    let mut out = [[0.0; N]; N];
    for c in 0..N { for r in 0..N {
        out[c][r] = (0..N).map(|k| a[k][r] * b[c][k]).sum();
    } }
    from_f64_mat(out)
}
fn determinant_f64<const N: usize>(m: [[f64; N]; N]) -> f64 {
    // Gaussian elimination with partial pivoting on rows.
    let mut a = [[0.0; 4]; 4];
    for c in 0..N { for r in 0..N { a[r][c] = m[c][r]; } }
    let mut det = 1.0;
    for col in 0..N {
        let pivot = (col..N).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
            .unwrap();
        if a[pivot][col].abs() < 1e-300 { return 0.0; }
        if pivot != col { a.swap(col, pivot); det = -det; }
        det *= a[col][col];
        for row in col + 1..N {
            let f = a[row][col] / a[col][col];
            for k in col..N { a[row][k] -= f * a[col][k]; }
        }
    }
    det
}
/// Original: `math::determinant`.
pub fn determinant<T: MatScalar, const N: usize>(mat: [[T; N]; N]) -> T {
    T::from_f64(determinant_f64(to_f64_mat(mat)))
}
/// Original: `math::is_negative` (3x3, and 4x4 via its 3x3 part).
pub fn is_negative3<T: MatScalar>(mat: [[T; 3]; 3]) -> bool { determinant(mat).to_f64() < 0.0 }
pub fn is_negative4<T: MatScalar>(mat: [[T; 4]; 4]) -> bool {
    let m3 = [[mat[0][0], mat[0][1], mat[0][2]],
              [mat[1][0], mat[1][1], mat[1][2]],
              [mat[2][0], mat[2][1], mat[2][2]]];
    is_negative3(m3)
}
/// Original: `math::adjoint` (cofactor transpose).
pub fn adjoint<T: MatScalar, const N: usize>(mat: [[T; N]; N]) -> [[T; N]; N] {
    let m = to_f64_mat(mat);
    let mut adj = [[0.0; N]; N];
    for c in 0..N { for r in 0..N {
        // Minor deleting column c, row r.
        let mut minor = [[0.0; 4]; 4];
        let (mut dc, mut dr) = (0usize, 0usize);
        for mc in 0..N { if mc == c { continue; }
            dr = 0;
            for mr in 0..N { if mr == r { continue; }
                minor[dc][dr] = m[mc][mr]; dr += 1; }
            dc += 1;
        }
        let det = if N == 1 { 1.0 } else {
            // determinant of the (N-1)x(N-1) minor stored in minor[0..N-1][0..N-1]
            let mut sub = [[0.0; 4]; 4];
            for i in 0..N - 1 { for j in 0..N - 1 { sub[i][j] = minor[i][j]; } }
            determinant_f64_n(&sub, N - 1)
        };
        adj[r][c] = if (c + r) & 1 == 1 { -det } else { det };
    } }
    from_f64_mat(adj)
}
fn determinant_f64_n(a_in: &[[f64; 4]; 4], n: usize) -> f64 {
    let mut a = [[0.0; 4]; 4];
    for c in 0..n { for r in 0..n { a[r][c] = a_in[c][r]; } }
    let mut det = 1.0;
    for col in 0..n {
        let pivot = (col..n).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
            .unwrap();
        if a[pivot][col].abs() < 1e-300 { return 0.0; }
        if pivot != col { a.swap(col, pivot); det = -det; }
        det *= a[col][col];
        for row in col + 1..n {
            let f = a[row][col] / a[col][col];
            for k in col..n { a[row][k] -= f * a[col][k]; }
        }
    }
    det
}
/// Original: `math::invert(mat, r_success)` — zero matrix on failure.
pub fn invert<T: MatScalar, const N: usize>(mat: [[T; N]; N]) -> ([[T; N]; N], bool) {
    let m = to_f64_mat(mat);
    // Gauss-Jordan on rows: a[row][col], augmented with identity.
    let mut a = [[0.0; 8]; 4];
    for c in 0..N { for r in 0..N { a[r][c] = m[c][r]; } }
    for i in 0..N { a[i][N + i] = 1.0; }
    for col in 0..N {
        let pivot = (col..N).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
            .unwrap();
        if a[pivot][col].abs() < 1e-300 {
            return (from_f64_mat([[0.0; N]; N]), false);
        }
        a.swap(col, pivot);
        let d = a[col][col];
        for k in 0..2 * N { a[col][k] /= d; }
        for row in 0..N {
            if row != col {
                let f = a[row][col];
                for k in 0..2 * N { a[row][k] -= f * a[col][k]; }
            }
        }
    }
    let mut out = [[0.0; N]; N];
    for c in 0..N { for r in 0..N { out[c][r] = a[r][N + c]; } }
    (from_f64_mat(out), true)
}
/// One-sided Jacobi SVD: returns (U, singular values, V) with mat = U * diag(s) * V^T.
fn svd<const N: usize>(mat: [[f64; N]; N]) -> ([[f64; N]; N], [f64; N], [[f64; N]; N]) {
    let mut u = mat;
    let mut v = [[0.0; N]; N];
    for i in 0..N { v[i][i] = 1.0; }
    for _ in 0..100 {
        let mut converged = true;
        for p in 0..N { for q in p + 1..N {
            let alpha: f64 = (0..N).map(|r| u[p][r] * u[p][r]).sum();
            let beta: f64 = (0..N).map(|r| u[q][r] * u[q][r]).sum();
            let gamma: f64 = (0..N).map(|r| u[p][r] * u[q][r]).sum();
            if gamma.abs() <= 1e-15 * (alpha * beta).sqrt().max(1e-300) { continue; }
            converged = false;
            let zeta = (beta - alpha) / (2.0 * gamma);
            let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
            let cs = 1.0 / (1.0 + t * t).sqrt();
            let sn = cs * t;
            for r in 0..N {
                let (up, uq) = (u[p][r], u[q][r]);
                u[p][r] = cs * up - sn * uq;
                u[q][r] = sn * up + cs * uq;
                let (vp, vq) = (v[p][r], v[q][r]);
                v[p][r] = cs * vp - sn * vq;
                v[q][r] = sn * vp + cs * vq;
            }
        } }
        if converged { break; }
    }
    let mut s = [0.0; N];
    for c in 0..N {
        s[c] = (0..N).map(|r| u[c][r] * u[c][r]).sum::<f64>().sqrt();
        if s[c] > 0.0 { for r in 0..N { u[c][r] /= s[c]; } }
    }
    (u, s, v)
}
/// Original: `math::pseudo_invert`.
pub fn pseudo_invert<T: MatScalar, const N: usize>(mat: [[T; N]; N], epsilon: T) -> [[T; N]; N] {
    let (inv, success) = invert(mat);
    if success { return inv; }
    let (u, s, v) = svd(to_f64_mat(mat));
    let eps = epsilon.to_f64();
    // V * diag(1/s) * U^T
    let mut out = [[0.0; N]; N];
    for c in 0..N { for r in 0..N {
        out[c][r] = (0..N).map(|k| {
            let w = if s[k] < eps { 0.0 } else { 1.0 / s[k] };
            v[k][r] * w * u[k][c]
        }).sum();
    } }
    from_f64_mat(out)
}
/// Original: `polar_decompose` — returns (U rotation/reflection, P stretch).
pub fn polar_decompose<T: MatScalar>(mat: [[T; 3]; 3]) -> ([[T; 3]; 3], [[T; 3]; 3]) {
    let (w, s, v) = svd(to_f64_mat(mat));
    // U = W * V^T ; P = V * diag(s) * V^T
    let mut u_out = [[0.0; 3]; 3];
    let mut p_out = [[0.0; 3]; 3];
    for c in 0..3 { for r in 0..3 {
        u_out[c][r] = (0..3).map(|k| w[k][r] * v[k][c]).sum();
        p_out[c][r] = (0..3).map(|k| v[k][r] * s[k] * v[k][c]).sum();
    } }
    (from_f64_mat(u_out), from_f64_mat(p_out))
}
fn transpose3(m: Mat3) -> Mat3 {
    [[m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]]
}
fn normalize_mat3(m: Mat3) -> Mat3 {
    let mut out = m;
    for c in 0..3 {
        let len = (m[c][0].powi(2) + m[c][1].powi(2) + m[c][2].powi(2)).sqrt();
        if len > 0.0 { for r in 0..3 { out[c][r] /= len; } }
    }
    out
}
fn quat_from_mat3(m: Mat3) -> [f32; 4] {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [0.25 * s, (m[1][2] - m[2][1]) / s, (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [(m[1][2] - m[2][1]) / s, 0.25 * s, (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[2][0] - m[0][2]) / s, (m[1][0] + m[0][1]) / s, 0.25 * s, (m[2][1] + m[1][2]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[0][1] - m[1][0]) / s, (m[2][0] + m[0][2]) / s, (m[2][1] + m[1][2]) / s, 0.25 * s]
    };
    let len = q.iter().map(|x| x * x).sum::<f32>().sqrt();
    if len > 0.0 { q.map(|x| x / len) } else { [1.0, 0.0, 0.0, 0.0] }
}
fn mat3_from_quat(q: [f32; 4]) -> Mat3 {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    [[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
     [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
     [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)]]
}
fn quat_slerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let mut b = b;
    let mut dot: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    if dot < 0.0 { b = b.map(|x| -x); dot = -dot; }
    if dot > 0.9995 {
        let q = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]),
                 a[2] + t * (b[2] - a[2]), a[3] + t * (b[3] - a[3])];
        let len = q.iter().map(|x| x * x).sum::<f32>().sqrt();
        return q.map(|x| x / len);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let (wa, wb) = (((1.0 - t) * theta).sin() / sin_theta, (t * theta).sin() / sin_theta);
    [wa * a[0] + wb * b[0], wa * a[1] + wb * b[1], wa * a[2] + wb * b[2], wa * a[3] + wb * b[3]]
}
/// Original: `math::interpolate(Mat3, Mat3, t)` (polar decomposition based).
pub fn interpolate3(a: Mat3, b: Mat3, t: f32) -> Mat3 {
    let (mut u_a, mut p_a) = polar_decompose(a);
    let (mut u_b, mut p_b) = polar_decompose(b);
    if is_negative3(u_a) { u_a = u_a.map(|c| c.map(|x| -x)); p_a = p_a.map(|c| c.map(|x| -x)); }
    if is_negative3(u_b) { u_b = u_b.map(|c| c.map(|x| -x)); p_b = p_b.map(|c| c.map(|x| -x)); }
    let quat = quat_slerp(quat_from_mat3(normalize_mat3(u_a)),
                          quat_from_mat3(normalize_mat3(u_b)), t);
    let u = mat3_from_quat(quat);
    let mut p = [[0.0; 3]; 3];
    for c in 0..3 { for r in 0..3 { p[c][r] = p_a[c][r] * (1.0 - t) + p_b[c][r] * t; } }
    mat_mul(u, p)
}
/// Original: `math::interpolate(Mat4, Mat4, t)`.
pub fn interpolate4(a: Mat4, b: Mat4, t: f32) -> Mat4 {
    let a3 = [[a[0][0], a[0][1], a[0][2]], [a[1][0], a[1][1], a[1][2]], [a[2][0], a[2][1], a[2][2]]];
    let b3 = [[b[0][0], b[0][1], b[0][2]], [b[1][0], b[1][1], b[1][2]], [b[2][0], b[2][1], b[2][2]]];
    let m = interpolate3(a3, b3, t);
    [[m[0][0], m[0][1], m[0][2], 0.0], [m[1][0], m[1][1], m[1][2], 0.0],
     [m[2][0], m[2][1], m[2][2], 0.0],
     [a[3][0] * (1.0 - t) + b[3][0] * t, a[3][1] * (1.0 - t) + b[3][1] * t,
      a[3][2] * (1.0 - t) + b[3][2] * t, 1.0]]
}
fn to_rot_scale(m: Mat3) -> ([f32; 4], [f32; 3]) {
    let mut scale = [0.0; 3];
    for c in 0..3 {
        scale[c] = (m[c][0].powi(2) + m[c][1].powi(2) + m[c][2].powi(2)).sqrt();
    }
    if is_negative3(m) { scale[0] = -scale[0]; }
    (quat_from_mat3(normalize_mat3(m)), scale)
}
fn from_rot_scale(quat: [f32; 4], scale: [f32; 3]) -> Mat3 {
    let mut m = mat3_from_quat(quat);
    for c in 0..3 { for r in 0..3 { m[c][r] *= scale[c]; } }
    m
}
/// Original: `math::interpolate_fast(Mat3, Mat3, t)`.
pub fn interpolate_fast3(a: Mat3, b: Mat3, t: f32) -> Mat3 {
    let (qa, sa) = to_rot_scale(a);
    let (qb, sb) = to_rot_scale(b);
    let scale = [sa[0] * (1.0 - t) + sb[0] * t, sa[1] * (1.0 - t) + sb[1] * t,
                 sa[2] * (1.0 - t) + sb[2] * t];
    from_rot_scale(quat_slerp(qa, qb, t), scale)
}
/// Original: `math::interpolate_fast(Mat4, Mat4, t)`.
pub fn interpolate_fast4(a: Mat4, b: Mat4, t: f32) -> Mat4 {
    let a3 = [[a[0][0], a[0][1], a[0][2]], [a[1][0], a[1][1], a[1][2]], [a[2][0], a[2][1], a[2][2]]];
    let b3 = [[b[0][0], b[0][1], b[0][2]], [b[1][0], b[1][1], b[1][2]], [b[2][0], b[2][1], b[2][2]]];
    let m = interpolate_fast3(a3, b3, t);
    [[m[0][0], m[0][1], m[0][2], 0.0], [m[1][0], m[1][1], m[1][2], 0.0],
     [m[2][0], m[2][1], m[2][2], 0.0],
     [a[3][0] * (1.0 - t) + b[3][0] * t, a[3][1] * (1.0 - t) + b[3][1] * t,
      a[3][2] * (1.0 - t) + b[3][2] * t, 1.0]]
}
/// Original: `math::to_quaternion_legacy`.
pub fn to_quaternion_legacy(mat: Mat3) -> [f32; 4] {
    let n = normalize_mat3(mat);
    let z_axis = n[2];
    let nor_len = (z_axis[1].powi(2) + z_axis[0].powi(2)).sqrt();
    let nor = if nor_len > 0.0 { [z_axis[1] / nor_len, -z_axis[0] / nor_len, 0.0] }
              else { [0.0, 0.0, 0.0] };
    let ha = 0.5 * z_axis[2].clamp(-1.0, 1.0).acos();
    let q1 = [ha.cos(), -nor[0] * ha.sin(), -nor[1] * ha.sin(), -nor[2] * ha.sin()];
    // transform_point(conjugate(q1), x_axis)
    let qc = [q1[0], -q1[1], -q1[2], -q1[3]];
    let x_axis = quat_transform(qc, n[0]);
    let ha2 = 0.5 * x_axis[1].atan2(x_axis[0]);
    let q2 = [ha2.cos(), 0.0, 0.0, ha2.sin()];
    quat_mul(q1, q2)
}
fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
     a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
     a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
     a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0]]
}
fn quat_transform(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let r = quat_mul(quat_mul(q, [0.0, v[0], v[1], v[2]]), [q[0], -q[1], -q[2], -q[3]]);
    [r[1], r[2], r[3]]
}
/// Original: `math::is_similarity_transform`.
pub fn is_similarity_transform(matrix: Mat3, epsilon: f32) -> bool {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    if dot(matrix[0], matrix[1]).abs() > epsilon
        || dot(matrix[0], matrix[2]).abs() > epsilon
        || dot(matrix[1], matrix[2]).abs() > epsilon { return false; }
    let (l0, l1, l2) = (dot(matrix[0], matrix[0]), dot(matrix[1], matrix[1]),
                        dot(matrix[2], matrix[2]));
    (l0 - l1).abs() <= epsilon && (l0 - l2).abs() <= epsilon && (l1 - l2).abs() <= epsilon
}
fn mat3_is_identity(m: Mat3, eps: f32) -> bool {
    (0..3).all(|c| (0..3).all(|r| (m[c][r] - if c == r { 1.0 } else { 0.0 }).abs() <= eps))
}
/// Original: `math::transform_normals(transform, normals)` in place.
pub fn transform_normals(transform: Mat3, normals: &mut [[f32; 3]]) {
    if mat3_is_identity(transform, 1e-6) { return; }
    let (inv, _) = invert(transform);
    let normal_transform = transpose3(inv);
    let similarity = is_similarity_transform(normal_transform, 1e-6);
    let m = if similarity { normalize_mat3(normal_transform) } else { normal_transform };
    for n in normals.iter_mut() {
        let v = *n;
        let mut out = [v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
                       v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
                       v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2]];
        if !similarity {
            let len = (out[0].powi(2) + out[1].powi(2) + out[2].powi(2)).sqrt();
            if len > 0.0 { out = out.map(|x| x / len); }
        }
        *n = out;
    }
}
/// Original: `math::transform_normals(src, transform, dst)`.
pub fn transform_normals_to(src: &[[f32; 3]], transform: Mat3, dst: &mut [[f32; 3]]) {
    dst.copy_from_slice(src);
    transform_normals(transform, dst);
}
fn mat4_is_identity(m: Mat4, eps: f32) -> bool {
    (0..4).all(|c| (0..4).all(|r| (m[c][r] - if c == r { 1.0 } else { 0.0 }).abs() <= eps))
}
/// Original: `math::transform_points(src, transform, dst, use_threading)`.
pub fn transform_points(src: &[[f32; 3]], transform: Mat4, dst: &mut [[f32; 3]]) {
    if mat4_is_identity(transform, 1e-6) { dst.copy_from_slice(src); return; }
    for (p, out) in src.iter().zip(dst.iter_mut()) {
        *out = [p[0] * transform[0][0] + p[1] * transform[1][0] + p[2] * transform[2][0]
                    + transform[3][0],
                p[0] * transform[0][1] + p[1] * transform[1][1] + p[2] * transform[2][1]
                    + transform[3][1],
                p[0] * transform[0][2] + p[1] * transform[1][2] + p[2] * transform[2][2]
                    + transform[3][2]];
    }
}
/// Original: `math::transform_points(transform, points, use_threading)` in place.
pub fn transform_points_in_place(transform: Mat4, points: &mut [[f32; 3]]) {
    if mat4_is_identity(transform, 1e-6) { return; }
    let src: Vec<[f32; 3]> = points.to_vec();
    transform_points(&src, transform, points);
}
/// Original: `math::transform_point` / `transform_direction` instantiations.
pub fn transform_point3(mat: Mat3, point: [f32; 3]) -> [f32; 3] {
    [point[0] * mat[0][0] + point[1] * mat[1][0] + point[2] * mat[2][0],
     point[0] * mat[0][1] + point[1] * mat[1][1] + point[2] * mat[2][1],
     point[0] * mat[0][2] + point[1] * mat[1][2] + point[2] * mat[2][2]]
}
pub fn transform_point4(mat: Mat4, point: [f32; 3]) -> [f32; 3] {
    let mut out = transform_point3([[mat[0][0], mat[0][1], mat[0][2]],
                                    [mat[1][0], mat[1][1], mat[1][2]],
                                    [mat[2][0], mat[2][1], mat[2][2]]], point);
    out[0] += mat[3][0]; out[1] += mat[3][1]; out[2] += mat[3][2];
    out
}
pub fn transform_direction3(mat: Mat3, dir: [f32; 3]) -> [f32; 3] { transform_point3(mat, dir) }
pub fn transform_direction4(mat: Mat4, dir: [f32; 3]) -> [f32; 3] {
    transform_point3([[mat[0][0], mat[0][1], mat[0][2]],
                      [mat[1][0], mat[1][1], mat[1][2]],
                      [mat[2][0], mat[2][1], mat[2][2]]], dir)
}
/// Original: `math::project_point` (perspective divide).
pub fn project_point4(mat: Mat4, point: [f32; 3]) -> [f32; 3] {
    let w = point[0] * mat[0][3] + point[1] * mat[1][3] + point[2] * mat[2][3] + mat[3][3];
    let p = transform_point4(mat, point);
    [p[0] / w, p[1] / w, p[2] / w]
}
pub fn project_point3(mat: Mat3, point: [f32; 2]) -> [f32; 2] {
    let w = point[0] * mat[0][2] + point[1] * mat[1][2] + mat[2][2];
    [(point[0] * mat[0][0] + point[1] * mat[1][0] + mat[2][0]) / w,
     (point[0] * mat[0][1] + point[1] * mat[1][1] + mat[2][1]) / w]
}
/// Original: `math::project_point_safe` (zero w leaves point undivided).
pub fn project_point_safe4(mat: Mat4, point: [f32; 3]) -> [f32; 3] {
    let w = point[0] * mat[0][3] + point[1] * mat[1][3] + point[2] * mat[2][3] + mat[3][3];
    if w == 0.0 { transform_point4(mat, point) } else { project_point4(mat, point) }
}
pub fn project_point_safe3(mat: Mat3, point: [f32; 2]) -> [f32; 2] {
    let w = point[0] * mat[0][2] + point[1] * mat[1][2] + mat[2][2];
    if w == 0.0 { [point[0] * mat[0][0] + point[1] * mat[1][0] + mat[2][0],
                   point[0] * mat[0][1] + point[1] * mat[1][1] + mat[2][1]] }
    else { project_point3(mat, point) }
}
/// Original: `math::projection::orthographic`.
pub fn projection_orthographic(left: f32, right: f32, bottom: f32, top: f32,
                               near_clip: f32, far_clip: f32) -> Mat4 {
    let mut mat = [[0.0; 4]; 4];
    for i in 0..4 { mat[i][i] = 1.0; }
    let (xd, yd, zd) = (right - left, top - bottom, far_clip - near_clip);
    if xd != 0.0 && yd != 0.0 && zd != 0.0 {
        mat[0][0] = 2.0 / xd;
        mat[3][0] = -(right + left) / xd;
        mat[1][1] = 2.0 / yd;
        mat[3][1] = -(top + bottom) / yd;
        mat[2][2] = -2.0 / zd;
        mat[3][2] = -(far_clip + near_clip) / zd;
    }
    mat
}
/// Original: `math::projection::perspective`.
pub fn projection_perspective(left: f32, right: f32, bottom: f32, top: f32,
                              near_clip: f32, far_clip: f32) -> Mat4 {
    let mut mat = [[0.0; 4]; 4];
    for i in 0..4 { mat[i][i] = 1.0; }
    let (xd, yd, zd) = (right - left, top - bottom, far_clip - near_clip);
    if xd != 0.0 && yd != 0.0 && zd != 0.0 {
        mat[0][0] = near_clip * 2.0 / xd;
        mat[1][1] = near_clip * 2.0 / yd;
        mat[2][0] = (right + left) / xd;
        mat[2][1] = (top + bottom) / yd;
        mat[2][2] = -(far_clip + near_clip) / zd;
        mat[2][3] = -1.0;
        mat[3][2] = -2.0 * near_clip * far_clip / zd;
        mat[3][3] = 0.0;
    }
    mat
}
/// Original: `math::projection::perspective_infinite`.
pub fn projection_perspective_infinite(left: f32, right: f32, bottom: f32, top: f32,
                                       near_clip: f32) -> Mat4 {
    let mut mat = [[0.0; 4]; 4];
    for i in 0..4 { mat[i][i] = 1.0; }
    let (xd, yd) = (right - left, top - bottom);
    if xd != 0.0 && yd != 0.0 {
        let eps = 2.4e-7f32;
        mat[0][0] = near_clip * 2.0 / xd;
        mat[1][1] = near_clip * 2.0 / yd;
        mat[2][0] = (right + left) / xd;
        mat[2][1] = (top + bottom) / yd;
        mat[2][2] = -1.0;
        mat[2][3] = eps - 1.0;
        mat[3][2] = (eps - 2.0) * near_clip;
        mat[3][3] = 0.0;
    }
    mat
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn det_invert_adjoint() {
        let m: Mat3 = [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 4.0]];
        assert_eq!(determinant(m), 8.0);
        let (inv, ok) = invert(m);
        assert!(ok && (inv[1][1] - 0.5).abs() < 1e-6);
        assert_eq!(adjoint(m)[0][0], 8.0);
        let singular: Mat3 = [[1.0, 2.0, 3.0], [1.0, 2.0, 3.0], [0.0, 0.0, 0.0]];
        assert!(!invert(singular).1);
        let pinv = pseudo_invert(singular, 1e-6);
        let prod = mat_mul(singular, mat_mul(pinv, singular));
        for c in 0..3 { for r in 0..3 {
            assert!((prod[c][r] - singular[c][r]).abs() < 1e-4); } }
    }
    #[test] fn interpolate_and_transform() {
        let ident: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let scaled: Mat3 = [[2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]];
        assert!((interpolate3(ident, scaled, 0.5)[0][0] - 1.5).abs() < 1e-5);
        assert!((interpolate_fast3(ident, scaled, 0.5)[0][0] - 1.5).abs() < 1e-5);
        let mut pts = [[1.0, 2.0, 3.0]];
        let mut m: Mat4 = [[0.0; 4]; 4];
        for i in 0..4 { m[i][i] = 1.0; }
        m[3] = [10.0, 0.0, 0.0, 1.0];
        transform_points_in_place(m, &mut pts);
        assert_eq!(pts[0], [11.0, 2.0, 3.0]);
        assert!(is_similarity_transform(scaled, 1e-6));
    }
    #[test] fn projection_maps_near() {
        let p = projection_perspective(-1.0, 1.0, -1.0, 1.0, 1.0, 10.0);
        let ndc = project_point4(p, [0.0, 0.0, -1.0]);
        assert!((ndc[2] + 1.0).abs() < 1e-6);
        let o = projection_orthographic(-1.0, 1.0, -1.0, 1.0, 1.0, 10.0);
        assert!((transform_point4(o, [1.0, 1.0, -1.0])[2] + 1.0).abs() < 1e-6);
    }
}

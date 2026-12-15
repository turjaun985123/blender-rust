//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_matrix_c.cc`.
//!
//! Upstream commit: 7d892b4e.
//!
//! Matrices are column-major, exactly as upstream: `m[col][row]`, the
//! translation of a 4x4 lives in `m[3][0..3]`, and the product
//! `mul_m4_m4m4(a, b)` is the mathematical product `A * B`, so `b` acts on
//! vectors first (its entries are `r[j][k] = sum_i b[j][i] * a[i][k]`). Quaternions are `[w, x, y, z]`.
//! Out-parameters become return values; in-place operations take `&mut`.
//!
//! Partial-port notes (why STATUS is not plain "written"):
//! - `svd_m4` uses one-sided Jacobi rotations instead of the upstream
//!   bidiagonalisation routine: singular values/vectors are mathematically
//!   equivalent, but ordering and signs may differ.
//! - On a singular input, `invert_m4_m4` returns the identity alongside
//!   `false`; upstream leaves implementation-defined partial results.
//! - `print_m3`/`print_m4` become `format_m3`/`format_m4` returning a
//!   `String` instead of writing to stdout.
//! - The `_va_mul_*_series_N` varargs helpers become slice-based
//!   `mul_m3_series`/`mul_m4_series`.
//! - Euler composition (`loc_eul*_size_to_mat4`) is built from axis
//!   rotations applied in the named order rather than the upstream
//!   closed-form tables; results agree up to floating-point rounding.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_matrix_c.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3015;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Mat2 = [[f32; 2]; 2];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub type Mat3d = [[f64; 3]; 3];
pub type Mat4d = [[f64; 4]; 4];
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
/// Quaternion in Blender order: `[w, x, y, z]`.
pub type Quat = [f32; 4];

// ---------------------------------------------------------------------------
// Small vector helpers (internal; the vector file owns the public versions).
// ---------------------------------------------------------------------------

fn dot3(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len3(a: Vec3) -> f32 {
    dot3(a, a).sqrt()
}
fn normalize3(a: Vec3) -> (Vec3, f32) {
    let l = len3(a);
    if l > 0.0 {
        ([a[0] / l, a[1] / l, a[2] / l], l)
    } else {
        ([0.0; 3], 0.0)
    }
}
/// Any unit vector perpendicular to `a` (upstream `ortho_v3_v3` role).
fn ortho3(a: Vec3) -> Vec3 {
    let axis = (0..3)
        .min_by(|&i, &j| a[i].abs().partial_cmp(&a[j].abs()).unwrap())
        .unwrap();
    let mut basis = [0.0; 3];
    basis[axis] = 1.0;
    normalize3(cross3(a, basis)).0
}
fn col3<const N: usize>(m: &[[f32; N]; N], c: usize) -> Vec3 {
    [m[c][0], m[c][1], m[c][2]]
}
fn set_col3<const N: usize>(m: &mut [[f32; N]; N], c: usize, v: Vec3) {
    m[c][0] = v[0];
    m[c][1] = v[1];
    m[c][2] = v[2];
}

// ---------------------------------------------------------------------------
// Generic square-matrix core.
// ---------------------------------------------------------------------------

/// Zero matrix (upstream `zero_m3`/`zero_m4`).
pub fn zero<const N: usize>() -> [[f32; N]; N] {
    [[0.0; N]; N]
}
/// Identity matrix (upstream `unit_m2`/`unit_m3`/`unit_m4`).
pub fn identity<const N: usize>() -> [[f32; N]; N] {
    let mut m = [[0.0; N]; N];
    for i in 0..N {
        m[i][i] = 1.0;
    }
    m
}
/// Blender-order product `A * B` (`b` acts on vectors first)
/// (upstream `mul_m3_m3m3`/`mul_m4_m4m4`).
pub fn mul<const N: usize>(a: &[[f32; N]; N], b: &[[f32; N]; N]) -> [[f32; N]; N] {
    let mut r = [[0.0; N]; N];
    for j in 0..N {
        for k in 0..N {
            r[j][k] = (0..N).map(|i| b[j][i] * a[i][k]).sum();
        }
    }
    r
}
/// Fold of [`mul`] over a slice (mathematical product in slice order)
/// (upstream `_va_mul_m3_series_*`/`_va_mul_m4_series_*`).
pub fn mul_series<const N: usize>(mats: &[[[f32; N]; N]]) -> [[f32; N]; N] {
    mats.iter().fold(identity(), |acc, m| mul(&acc, m))
}
pub fn transpose<const N: usize>(m: &[[f32; N]; N]) -> [[f32; N]; N] {
    let mut r = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..N {
            r[i][j] = m[j][i];
        }
    }
    r
}
/// Entry-wise `a + b` (upstream `add_m3_m3m3`/`add_m4_m4m4`).
pub fn add<const N: usize>(a: &[[f32; N]; N], b: &[[f32; N]; N]) -> [[f32; N]; N] {
    let mut r = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..N {
            r[i][j] = a[i][j] + b[i][j];
        }
    }
    r
}
/// Entry-wise `a - b` (upstream `sub_m3_m3m3`).
pub fn sub<const N: usize>(a: &[[f32; N]; N], b: &[[f32; N]; N]) -> [[f32; N]; N] {
    let mut r = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..N {
            r[i][j] = a[i][j] - b[i][j];
        }
    }
    r
}
/// Entry-wise `a + f * b` (upstream `madd_m3_m3m3fl`/`madd_m4_m4m4fl`).
pub fn madd<const N: usize>(a: &[[f32; N]; N], b: &[[f32; N]; N], f: f32) -> [[f32; N]; N] {
    let mut r = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..N {
            r[i][j] = a[i][j] + f * b[i][j];
        }
    }
    r
}
/// Scale every entry (upstream `mul_m3_fl`/`mul_m4_fl`).
pub fn mul_fl<const N: usize>(m: &mut [[f32; N]; N], f: f32) {
    for col in m.iter_mut() {
        for v in col.iter_mut() {
            *v *= f;
        }
    }
}
/// Negate every entry (upstream `negate_m3`/`negate_m4`).
pub fn negate<const N: usize>(m: &mut [[f32; N]; N]) {
    mul_fl(m, -1.0);
}
/// Exact entry equality (upstream `equals_m3m3`/`equals_m4m4`).
pub fn equals<const N: usize>(a: &[[f32; N]; N], b: &[[f32; N]; N]) -> bool {
    a == b
}
/// All entries within `limit` (upstream `compare_m4m4`).
pub fn compare<const N: usize>(a: &[[f32; N]; N], b: &[[f32; N]; N], limit: f32) -> bool {
    (0..N).all(|i| (0..N).all(|j| (a[i][j] - b[i][j]).abs() <= limit))
}

/// Determinant via Gaussian elimination in `f64`.
fn determinant<const N: usize>(m: &[[f32; N]; N]) -> f32 {
    // Work on the mathematical matrix rows: row r is [m[0][r], m[1][r], ...].
    let mut a: Vec<Vec<f64>> = (0..N)
        .map(|r| (0..N).map(|c| m[c][r] as f64).collect())
        .collect();
    let mut det = 1.0f64;
    for col in 0..N {
        let pivot = (col..N)
            .max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
            .unwrap();
        if a[pivot][col] == 0.0 {
            return 0.0;
        }
        if pivot != col {
            a.swap(pivot, col);
            det = -det;
        }
        det *= a[col][col];
        for row in (col + 1)..N {
            let f = a[row][col] / a[col][col];
            for k in col..N {
                a[row][k] -= f * a[col][k];
            }
        }
    }
    det as f32
}

/// Adjugate (transpose of the cofactor matrix)
/// (upstream `adjoint_m2_m2`/`adjoint_m3_m3`/`adjoint_m4_m4`).
pub fn adjoint<const N: usize>(m: &[[f32; N]; N]) -> [[f32; N]; N] {
    let mut r = [[0.0; N]; N];
    if N == 1 {
        r[0][0] = 1.0;
        return r;
    }
    // Storage entry [j][k] is the (j, k) cofactor of the mathematical matrix.
    for j in 0..N {
        for k in 0..N {
            let rows: Vec<usize> = (0..N).filter(|&x| x != j).collect();
            let cols: Vec<usize> = (0..N).filter(|&x| x != k).collect();
            let minor: Vec<Vec<f64>> = rows
                .iter()
                .map(|&row| cols.iter().map(|&c| m[c][row] as f64).collect())
                .collect();
            let d = det_rows(&minor);
            r[j][k] = (if (j + k) % 2 == 0 { d } else { -d }) as f32;
        }
    }
    r
}

fn det_rows(a_in: &[Vec<f64>]) -> f64 {
    let n = a_in.len();
    let mut a = a_in.to_vec();
    let mut det = 1.0;
    for col in 0..n {
        let pivot = (col..n)
            .max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
            .unwrap();
        if a[pivot][col] == 0.0 {
            return 0.0;
        }
        if pivot != col {
            a.swap(pivot, col);
            det = -det;
        }
        det *= a[col][col];
        for row in (col + 1)..n {
            let f = a[row][col] / a[col][col];
            for k in col..n {
                a[row][k] -= f * a[col][k];
            }
        }
    }
    det
}

/// Inverse plus success flag. On a singular matrix the adjugate is returned
/// (matching upstream `invert_m2_m2`/`invert_m3_m3`); for 4x4 see the
/// module note. Upstream: `invert_m2_m2`, `invert_m3_m3`, `invert_m4_m4`,
/// `invert_m4_m4_fallback`.
pub fn invert<const N: usize>(m: &[[f32; N]; N]) -> ([[f32; N]; N], bool) {
    let det = determinant(m);
    let mut adj = adjoint(m);
    if det == 0.0 {
        if N == 4 {
            return (identity(), false);
        }
        return (adj, false);
    }
    mul_fl(&mut adj, 1.0 / det);
    (adj, true)
}
/// In-place inverse (upstream `invert_m3`/`invert_m4`).
pub fn invert_in_place<const N: usize>(m: &mut [[f32; N]; N]) -> bool {
    let (inv, ok) = invert(m);
    *m = inv;
    ok
}

// ---------------------------------------------------------------------------
// Conversions between sizes and precisions.
// ---------------------------------------------------------------------------

/// Top-left 3x3 of a 4x4 (upstream `copy_m3_m4`).
pub fn mat3_from_mat4(m: &Mat4) -> Mat3 {
    [col3(m, 0), col3(m, 1), col3(m, 2)]
}
/// Embed a 3x3 in a 4x4 with unit homogeneous corner (upstream `copy_m4_m3`).
pub fn mat4_from_mat3(m: &Mat3) -> Mat4 {
    [
        [m[0][0], m[0][1], m[0][2], 0.0],
        [m[1][0], m[1][1], m[1][2], 0.0],
        [m[2][0], m[2][1], m[2][2], 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
/// Widen to `f64` (upstream `copy_m3d_m3`/`copy_m4d_m4`).
pub fn to_f64<const N: usize>(m: &[[f32; N]; N]) -> [[f64; N]; N] {
    let mut r = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..N {
            r[i][j] = m[i][j] as f64;
        }
    }
    r
}
/// Narrow to `f32` (upstream `copy_m3_m3d`).
pub fn to_f32<const N: usize>(m: &[[f64; N]; N]) -> [[f32; N]; N] {
    let mut r = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..N {
            r[i][j] = m[i][j] as f32;
        }
    }
    r
}
/// Permutation-style matrix: column `k` gets a 1 at row `index[k]` when
/// `index[k] >= 0` (upstream `shuffle_m4`).
pub fn shuffle_m4(index: [i32; 4]) -> Mat4 {
    let mut r = zero();
    for (k, &i) in index.iter().enumerate() {
        if i >= 0 {
            r[i as usize][k] = 1.0;
        }
    }
    r
}

/// Mixed-size products, truncated to the overlapping block
/// (upstream `mul_m4_m4m3`, `mul_m3_m3m4`, `mul_m3_m4m3`, `mul_m4_m3m4`,
/// `mul_m3_m4m4`): each is the 3x3 (or embedded 4x4) Blender product of the
/// operands' linear parts.
pub fn mul_m4_m4m3(a: &Mat4, b: &Mat3) -> Mat4 {
    mat4_from_mat3(&mul(&mat3_from_mat4(a), b))
}
pub fn mul_m3_m3m4(a: &Mat3, b: &Mat4) -> Mat3 {
    mul(a, &mat3_from_mat4(b))
}
pub fn mul_m3_m4m3(a: &Mat4, b: &Mat3) -> Mat3 {
    mul(&mat3_from_mat4(a), b)
}
pub fn mul_m4_m3m4(a: &Mat3, b: &Mat4) -> Mat4 {
    mat4_from_mat3(&mul(a, &mat3_from_mat4(b)))
}
pub fn mul_m3_m4m4(a: &Mat4, b: &Mat4) -> Mat3 {
    mul(&mat3_from_mat4(a), &mat3_from_mat4(b))
}
/// `f64` 4x4 times `f32` 4x4, Blender order (upstream `mul_m4db_m4db_m4fl`).
pub fn mul_m4db_m4db_m4fl(a: &Mat4d, b: &Mat4) -> Mat4d {
    let mut r = [[0.0; 4]; 4];
    for j in 0..4 {
        for k in 0..4 {
            r[j][k] = (0..4).map(|i| b[j][i] as f64 * a[i][k]).sum();
        }
    }
    r
}
/// Pre-multiply in place: `r = mul(a, r)` (upstream `mul_m4_m4_pre`/`mul_m3_m3_pre`).
pub fn mul_pre<const N: usize>(r: &mut [[f32; N]; N], a: &[[f32; N]; N]) {
    *r = mul(a, r);
}
/// Post-multiply in place: `r = mul(r, b)` (upstream `mul_m4_m4_post`/`mul_m3_m3_post`).
pub fn mul_post<const N: usize>(r: &mut [[f32; N]; N], b: &[[f32; N]; N]) {
    *r = mul(r, b);
}

// ---------------------------------------------------------------------------
// Matrix-vector products.
// ---------------------------------------------------------------------------

/// Full affine transform of a point (upstream `mul_v3_m4v3`, `mul_m4_v3`).
pub fn mul_v3_m4v3(m: &Mat4, v: Vec3) -> Vec3 {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0] + m[3][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1] + m[3][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2] + m[3][2],
    ]
}
/// `f64` variant (upstream `mul_v3_m4v3_db`).
pub fn mul_v3_m4v3_db(m: &Mat4d, v: [f64; 3]) -> [f64; 3] {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0] + m[3][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1] + m[3][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2] + m[3][2],
    ]
}
/// Homogeneous result (upstream `mul_v4_m4v3_db`).
pub fn mul_v4_m4v3_db(m: &Mat4d, v: [f64; 3]) -> [f64; 4] {
    let p = mul_v3_m4v3_db(m, v);
    [p[0], p[1], p[2], v[0] * m[0][3] + v[1] * m[1][3] + v[2] * m[2][3] + m[3][3]]
}
/// First two components of the affine transform (upstream `mul_v2_m4v3`).
pub fn mul_v2_m4v3(m: &Mat4, v: Vec3) -> Vec2 {
    let p = mul_v3_m4v3(m, v);
    [p[0], p[1]]
}
/// Linear part only, no translation (upstream `mul_v3_mat3_m4v3`,
/// `mul_mat3_m4_v3`).
pub fn mul_v3_mat3_m4v3(m: &Mat4, v: Vec3) -> Vec3 {
    mul_v3_m3v3(&mat3_from_mat4(m), v)
}
/// `f64` linear part (upstream `mul_v3_mat3_m4v3_db`).
pub fn mul_v3_mat3_m4v3_db(m: &Mat4d, v: [f64; 3]) -> [f64; 3] {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2],
    ]
}
/// Projective transform with homogeneous divide (upstream
/// `mul_v3_project_m4_v3`, `mul_project_m4_v3`).
pub fn mul_v3_project_m4_v3(m: &Mat4, v: Vec3) -> Vec3 {
    let w = v[0] * m[0][3] + v[1] * m[1][3] + v[2] * m[2][3] + m[3][3];
    let p = mul_v3_m4v3(m, v);
    [p[0] / w, p[1] / w, p[2] / w]
}
/// Projective transform, 2D result (upstream `mul_v2_project_m4_v3`).
pub fn mul_v2_project_m4_v3(m: &Mat4, v: Vec3) -> Vec2 {
    let p = mul_v3_project_m4_v3(m, v);
    [p[0], p[1]]
}
/// Full 4-vector transform (upstream `mul_v4_m4v4`, `mul_m4_v4`).
pub fn mul_v4_m4v4(m: &Mat4, v: Vec4) -> Vec4 {
    let mut r = [0.0; 4];
    for k in 0..4 {
        r[k] = v[0] * m[0][k] + v[1] * m[1][k] + v[2] * m[2][k] + v[3] * m[3][k];
    }
    r
}
/// 3-vector in, homogeneous 4-vector out (upstream `mul_v4_m4v3`).
pub fn mul_v4_m4v3(m: &Mat4, v: Vec3) -> Vec4 {
    mul_v4_m4v4(m, [v[0], v[1], v[2], 1.0])
}
/// 3x3 times vector (upstream `mul_v3_m3v3`, `mul_m3_v3`).
pub fn mul_v3_m3v3(m: &Mat3, v: Vec3) -> Vec3 {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2],
    ]
}
/// `f64` 3x3 times vector (upstream `mul_v3_m3v3_db`, `mul_m3_v3_db`).
pub fn mul_v3_m3v3_db(m: &Mat3d, v: [f64; 3]) -> [f64; 3] {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2],
    ]
}
/// First two components of 3x3 times vector (upstream `mul_v2_m3v3`).
pub fn mul_v2_m3v3(m: &Mat3, v: Vec3) -> Vec2 {
    let p = mul_v3_m3v3(m, v);
    [p[0], p[1]]
}
/// Transposed 3x3 times vector (upstream `mul_transposed_m3_v3`).
pub fn mul_transposed_m3_v3(m: &Mat3, v: Vec3) -> Vec3 {
    mul_v3_m3v3(&transpose(m), v)
}
/// Transposed linear part of a 4x4 times vector
/// (upstream `mul_transposed_mat3_m4_v3`).
pub fn mul_transposed_mat3_m4_v3(m: &Mat4, v: Vec3) -> Vec3 {
    mul_transposed_m3_v3(&mat3_from_mat4(m), v)
}
/// 2x2 times vector (upstream `mul_v2_m2v2`, `mul_m2_v2`).
pub fn mul_v2_m2v2(m: &Mat2, v: Vec2) -> Vec2 {
    [m[0][0] * v[0] + m[1][0] * v[1], m[0][1] * v[0] + m[1][1] * v[1]]
}
/// Homography-style 2D transform through a 3x3 (upstream `mul_v2_m3v2`,
/// `mul_m3_v2`).
pub fn mul_v2_m3v2(m: &Mat3, v: Vec2) -> Vec2 {
    let p = mul_v3_m3v3(m, [v[0], v[1], 1.0]);
    [p[0] / p[2], p[1] / p[2]]
}
/// Scale only the linear 3x3 block of a 4x4 (upstream `mul_mat3_m4_fl`).
pub fn mul_mat3_m4_fl(m: &mut Mat4, f: f32) {
    for c in 0..3 {
        for r in 0..3 {
            m[c][r] *= f;
        }
    }
}
/// Negate only the linear 3x3 block of a 4x4 (upstream `negate_mat3_m4`).
pub fn negate_mat3_m4(m: &mut Mat4) {
    mul_mat3_m4_fl(m, -1.0);
}
/// Transpose the 3x3 block of a 4x4 into a 3x3 (upstream `transpose_m3_m4`).
pub fn transpose_m3_m4(m: &Mat4) -> Mat3 {
    transpose(&mat3_from_mat4(m))
}

/// Determinants (upstream `determinant_m2`, `determinant_m3`,
/// `determinant_m3_array`, `determinant_m4_mat3_array`, `determinant_m4`).
pub fn determinant_m2(a: f32, b: f32, c: f32, d: f32) -> f32 {
    a * d - b * c
}
#[allow(clippy::too_many_arguments)]
pub fn determinant_m3(
    a1: f32, a2: f32, a3: f32, b1: f32, b2: f32, b3: f32, c1: f32, c2: f32, c3: f32,
) -> f32 {
    a1 * determinant_m2(b2, b3, c2, c3) - b1 * determinant_m2(a2, a3, c2, c3)
        + c1 * determinant_m2(a2, a3, b2, b3)
}
pub fn determinant_m3_array(m: &Mat3) -> f32 {
    determinant(m)
}
pub fn determinant_m4_mat3_array(m: &Mat4) -> f32 {
    determinant(&mat3_from_mat4(m))
}
pub fn determinant_m4(m: &Mat4) -> f32 {
    determinant(m)
}

// ---------------------------------------------------------------------------
// Orthogonalisation and predicates.
// ---------------------------------------------------------------------------

/// Make the three axis columns mutually orthogonal around `axis`, keeping
/// each column's original length (upstream `orthogonalize_m3`/`orthogonalize_m4`).
pub fn orthogonalize<const N: usize>(m: &mut [[f32; N]; N], axis: usize) {
    debug_assert!(axis < 3);
    let size = [len3(col3(m, 0)), len3(col3(m, 1)), len3(col3(m, 2))];
    let primary = normalize3(col3(m, axis)).0;
    let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
    // Prefer the existing `b` column to fix the handedness; fall back to `c`.
    let (new_b, new_c) = if dot3(primary, col3(m, b)).abs() < 0.999_999 {
        let nc = normalize3(cross3(primary, col3(m, b))).0;
        (cross3(nc, primary), nc)
    } else if dot3(primary, col3(m, c)).abs() < 0.999_999 {
        let nb = normalize3(cross3(col3(m, c), primary)).0;
        (nb, cross3(primary, nb))
    } else {
        let nb = ortho3(primary);
        (nb, cross3(primary, nb))
    };
    let cols = [primary, new_b, new_c];
    let order = [axis, b, c];
    for (i, &col) in order.iter().enumerate() {
        let s = size[col];
        set_col3(m, col, [cols[i][0] * s, cols[i][1] * s, cols[i][2] * s]);
    }
}

/// Symmetric variant: secondary axes share the shear correction
/// (upstream `orthogonalize_m4_stable`).
pub fn orthogonalize_m4_stable(m: &mut Mat4, axis: usize, normalize: bool) {
    let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut v1 = col3(m, axis);
    let mut v2 = col3(m, b);
    let mut v3 = col3(m, c);
    let len_sq = dot3(v1, v1);
    if len_sq > 0.0 {
        for v in [&mut v2, &mut v3] {
            let f = -dot3(*v, v1) / len_sq;
            for i in 0..3 {
                v[i] += f * v1[i];
            }
        }
        if normalize {
            let inv = 1.0 / len_sq.sqrt();
            v1 = [v1[0] * inv, v1[1] * inv, v1[2] * inv];
        }
    }
    let (mut n2, len2) = normalize3(v2);
    let (mut n3, len3v) = normalize3(v3);
    let cos = dot3(n2, n3);
    if cos.abs() > 1e-4 && cos.abs() < 1.0 - f32::EPSILON {
        let angle = cos.clamp(-1.0, 1.0).acos();
        let target = angle + (std::f32::consts::FRAC_PI_2 - angle) / 2.0;
        for i in 0..3 {
            n2[i] -= cos * n3[i];
        }
        let s = target.sin() / len3(n2);
        for i in 0..3 {
            n2[i] = n2[i] * s + target.cos() * n3[i];
        }
        let tmp = cross3(n2, n3);
        n3 = normalize3(cross3(tmp, n2)).0;
        if !normalize {
            let fac = angle.sin().sqrt();
            v2 = [n2[0] * len2 * fac, n2[1] * len2 * fac, n2[2] * len2 * fac];
            v3 = [n3[0] * len3v * fac, n3[1] * len3v * fac, n3[2] * len3v * fac];
        }
    }
    if normalize {
        v2 = n2;
        v3 = n3;
    }
    set_col3(m, axis, v1);
    set_col3(m, b, v2);
    set_col3(m, c, v3);
}

/// Fill zero-length axis columns from the surviving axes at `unit_length`;
/// returns whether anything changed (upstream `orthogonalize_m3_zero_axes`,
/// `orthogonalize_m4_zero_axes`).
pub fn orthogonalize_zero_axes<const N: usize>(m: &mut [[f32; N]; N], unit_length: f32) -> bool {
    let zero: Vec<bool> = (0..3).map(|i| dot3(col3(m, i), col3(m, i)) == 0.0).collect();
    let count = zero.iter().filter(|&&z| z).count();
    if count == 0 || count == 3 {
        return false;
    }
    // Rebuild each missing axis as the cross product of the other two,
    // seeding a perpendicular first when two axes are missing.
    for i in 0..3 {
        if zero[i] {
            let (b, c) = ((i + 1) % 3, (i + 2) % 3);
            if zero[b] && !zero[c] {
                let seeded = ortho3(col3(m, c));
                set_col3(m, b, seeded);
            }
            let v = cross3(col3(m, b), col3(m, c));
            set_col3(m, i, v);
        }
    }
    for i in 0..3 {
        if zero[i] {
            let (n, l) = normalize3(col3(m, i));
            if l == 0.0 {
                let mut v = [0.0; 3];
                v[i] = unit_length;
                set_col3(m, i, v);
            } else {
                set_col3(m, i, [n[0] * unit_length, n[1] * unit_length, n[2] * unit_length]);
            }
        }
    }
    true
}

/// Pairwise-orthogonal columns within 1e-5 (upstream
/// `is_orthogonal_m3`/`is_orthogonal_m4`; the 4x4 form uses full columns).
pub fn is_orthogonal<const N: usize>(m: &[[f32; N]; N]) -> bool {
    (0..N).all(|i| {
        (0..i).all(|j| {
            let d: f32 = (0..N).map(|k| m[i][k] * m[j][k]).sum();
            d.abs() <= 1e-5
        })
    })
}
/// Orthogonal with unit columns (upstream `is_orthonormal_m3`/`is_orthonormal_m4`).
pub fn is_orthonormal<const N: usize>(m: &[[f32; N]; N]) -> bool {
    is_orthogonal(m)
        && (0..N).all(|i| {
            let d: f32 = (0..N).map(|k| m[i][k] * m[i][k]).sum();
            (d - 1.0).abs() <= 1e-5
        })
}
/// Exact identity test (upstream `is_identity_m4`).
pub fn is_identity_m4(m: &Mat4) -> bool {
    *m == identity()
}
/// Row and column squared lengths all but equal (upstream
/// `is_uniform_scaled_m3`/`is_uniform_scaled_m4`).
pub fn is_uniform_scaled(m: &Mat3) -> bool {
    let t = transpose(m);
    let lens: Vec<f32> = (0..3)
        .map(|i| dot3(col3(m, i), col3(m, i)))
        .chain((0..3).map(|i| dot3(col3(&t, i), col3(&t, i))))
        .collect();
    lens.iter().all(|&l| (l - lens[0]).abs() <= 1e-7)
}
pub fn is_uniform_scaled_m4(m: &Mat4) -> bool {
    is_uniform_scaled(&mat3_from_mat4(m))
}
/// Negative determinant of the linear part (upstream `is_negative_m3`/`is_negative_m4`).
pub fn is_negative_m3(m: &Mat3) -> bool {
    determinant(m) < 0.0
}
pub fn is_negative_m4(m: &Mat4) -> bool {
    determinant_m4_mat3_array(m) < 0.0
}
/// Every entry zero (upstream `is_zero_m4`).
pub fn is_zero_m4(m: &Mat4) -> bool {
    m.iter().flatten().all(|&v| v == 0.0)
}
/// Any axis column (near-)zero (upstream `has_zero_axis_m4`).
pub fn has_zero_axis_m4(m: &Mat4) -> bool {
    (0..3).any(|i| dot3(col3(m, i), col3(m, i)) < f32::EPSILON)
}

/// Normalise each column (upstream `normalize_m2_m2`, `normalize_m3`,
/// `normalize_m3_m3`).
pub fn normalize_columns<const N: usize>(m: &[[f32; N]; N]) -> [[f32; N]; N] {
    let mut r = *m;
    for col in r.iter_mut() {
        let l = col.iter().map(|v| v * v).sum::<f32>().sqrt();
        if l > 0.0 {
            for v in col.iter_mut() {
                *v /= l;
            }
        } else {
            *col = [0.0; N];
        }
    }
    r
}
/// Normalise the axis columns of a 4x4, dividing each column's homogeneous
/// entry by the same length; returns the column lengths
/// (upstream `normalize_m4`, `normalize_m4_ex`, `normalize_m4_m4`).
pub fn normalize_m4(m: &mut Mat4) -> Vec3 {
    let mut scale = [0.0; 3];
    for i in 0..3 {
        let (n, l) = normalize3(col3(m, i));
        set_col3(m, i, n);
        scale[i] = l;
        if l != 0.0 {
            m[i][3] /= l;
        }
    }
    scale
}

// ---------------------------------------------------------------------------
// Size / rotation decomposition and composition.
// ---------------------------------------------------------------------------

/// Diagonal scale matrix (upstream `size_to_mat3`/`size_to_mat4`,
/// `scale_m3_fl`/`scale_m4_fl` for the uniform case).
pub fn size_to_mat3(size: Vec3) -> Mat3 {
    [[size[0], 0.0, 0.0], [0.0, size[1], 0.0], [0.0, 0.0, size[2]]]
}
pub fn size_to_mat4(size: Vec3) -> Mat4 {
    mat4_from_mat3(&size_to_mat3(size))
}
/// Column lengths (upstream `mat3_to_size`/`mat4_to_size`).
pub fn mat3_to_size(m: &Mat3) -> Vec3 {
    [len3(m[0]), len3(m[1]), len3(m[2])]
}
pub fn mat4_to_size(m: &Mat4) -> Vec3 {
    mat3_to_size(&mat3_from_mat4(m))
}
/// Largest column length (upstream `mat4_to_size_max_axis`).
pub fn mat4_to_size_max_axis(m: &Mat4) -> f32 {
    mat4_to_size(m).into_iter().fold(0.0f32, f32::max)
}
/// Volume scale factor, i.e. linear determinant (upstream `mat4_to_volume_scale`).
pub fn mat4_to_volume_scale(m: &Mat4) -> f32 {
    determinant_m4_mat3_array(m)
}
/// Column lengths corrected so their product matches the volume scale
/// (upstream `mat4_to_size_fix_shear`).
pub fn mat4_to_size_fix_shear(m: &Mat4) -> Vec3 {
    let mut size = mat4_to_size(m);
    let volume = size[0] * size[1] * size[2];
    if volume != 0.0 {
        let f = (mat4_to_volume_scale(m) / volume).abs().cbrt();
        size = [size[0] * f, size[1] * f, size[2] * f];
    }
    size
}
/// Length of the image of the unit diagonal (upstream `mat3_to_scale`/`mat4_to_scale`).
pub fn mat3_to_scale(m: &Mat3) -> f32 {
    let s = 1.0 / 3.0f32.sqrt();
    len3(mul_v3_m3v3(m, [s, s, s]))
}
pub fn mat4_to_scale(m: &Mat4) -> f32 {
    mat3_to_scale(&mat3_from_mat4(m))
}
/// Split into normalised rotation columns and signed size; a reflection is
/// folded into negative sizes (upstream `mat3_to_rot_size`).
pub fn mat3_to_rot_size(m: &Mat3) -> (Mat3, Vec3) {
    let mut rot = [[0.0; 3]; 3];
    let mut size = [0.0; 3];
    for i in 0..3 {
        let (n, l) = normalize3(m[i]);
        rot[i] = n;
        size[i] = l;
    }
    if is_negative_m3(&rot) {
        negate(&mut rot);
        size = [-size[0], -size[1], -size[2]];
    }
    (rot, size)
}
/// Location, rotation, size of a 4x4 (upstream `mat4_to_loc_rot_size`).
pub fn mat4_to_loc_rot_size(m: &Mat4) -> (Vec3, Mat3, Vec3) {
    let (rot, size) = mat3_to_rot_size(&mat3_from_mat4(m));
    ([m[3][0], m[3][1], m[3][2]], rot, size)
}

/// Quaternion of a (near-)orthonormal 3x3 (upstream `mat3_normalized_to_quat`
/// role, needed by the decompose/blend functions in this file).
pub fn mat3_to_quat(m: &Mat3) -> Quat {
    // Mathematical matrix entry (row, col) is m[col][row].
    let (m00, m11, m22) = (m[0][0], m[1][1], m[2][2]);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m[1][2] - m[2][1]) / s, (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [(m[1][2] - m[2][1]) / s, s / 4.0, (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m[2][0] - m[0][2]) / s, (m[1][0] + m[0][1]) / s, s / 4.0, (m[2][1] + m[1][2]) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m[0][1] - m[1][0]) / s, (m[2][0] + m[0][2]) / s, (m[2][1] + m[1][2]) / s, s / 4.0]
    };
    let l = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if l > 0.0 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}
/// Rotation matrix of a quaternion (upstream `quat_to_mat3` role).
pub fn quat_to_mat3(q: Quat) -> Mat3 {
    let l = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    let [w, x, y, z] = if l > 0.0 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    };
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (w * z + x * y), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (w * x + y * z)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
/// Spherical interpolation between quaternions (upstream `interp_qt_qtqt` role).
pub fn quat_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut dot: f32 = (0..4).map(|i| a[i] * b[i]).sum();
    let mut b = b;
    if dot < 0.0 {
        dot = -dot;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    let q = if dot > 0.9995 {
        let mut r = [0.0; 4];
        for i in 0..4 {
            r[i] = a[i] + t * (b[i] - a[i]);
        }
        r
    } else {
        let theta = dot.clamp(-1.0, 1.0).acos();
        let sin = theta.sin();
        let wa = ((1.0 - t) * theta).sin() / sin;
        let wb = (t * theta).sin() / sin;
        [
            wa * a[0] + wb * b[0],
            wa * a[1] + wb * b[1],
            wa * a[2] + wb * b[2],
            wa * a[3] + wb * b[3],
        ]
    };
    let l = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if l > 0.0 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        a
    }
}
/// Location and quaternion of a 4x4 (upstream `mat4_to_loc_quat`).
pub fn mat4_to_loc_quat(m: &Mat4) -> (Vec3, Quat) {
    let n = normalize_columns(&mat3_from_mat4(m));
    ([m[3][0], m[3][1], m[3][2]], mat3_to_quat(&n))
}
/// Location, quaternion, size (upstream `mat4_decompose`).
pub fn mat4_decompose(m: &Mat4) -> (Vec3, Quat, Vec3) {
    let (loc, rot, size) = mat4_to_loc_rot_size(m);
    (loc, mat3_to_quat(&rot), size)
}

/// Compose location/rotation/size (upstream `loc_rot_size_to_mat4`).
pub fn loc_rot_size_to_mat4(loc: Vec3, rot: &Mat3, size: Vec3) -> Mat4 {
    let mut r = mat4_from_mat3(rot);
    rescale_m4(&mut r, size);
    r[3] = [loc[0], loc[1], loc[2], 1.0];
    r
}
/// Scale the axis columns (upstream `rescale_m4`).
pub fn rescale_m4(m: &mut Mat4, scale: Vec3) {
    for i in 0..3 {
        for r in 0..3 {
            m[i][r] *= scale[i];
        }
    }
}
/// Axis rotation matrix; `axis` is 0, 1 or 2.
pub fn axis_rotation_m3(axis: usize, angle: f32) -> Mat3 {
    let (s, c) = angle.sin_cos();
    let mut m = identity();
    let (b, d) = ((axis + 1) % 3, (axis + 2) % 3);
    m[b][b] = c;
    m[b][d] = s;
    m[d][b] = -s;
    m[d][d] = c;
    m
}
/// Euler angles to rotation, applied in the order named by `order`
/// (0=XYZ, 1=XZY, 2=YXZ, 3=YZX, 4=ZXY, 5=ZYX; upstream `eul_to_mat3` is
/// order 0 and `eulO_to_mat3` takes the order explicitly).
pub fn eul_o_to_mat3(eul: Vec3, order: i16) -> Mat3 {
    let axes: [usize; 3] = match order {
        1 => [0, 2, 1],
        2 => [1, 0, 2],
        3 => [1, 2, 0],
        4 => [2, 0, 1],
        5 => [2, 1, 0],
        _ => [0, 1, 2],
    };
    mul_series(&axes.map(|a| axis_rotation_m3(a, eul[a])))
}
/// Compose location/Euler/size (upstream `loc_eul_size_to_mat4`,
/// `loc_eulO_size_to_mat4`).
pub fn loc_eul_o_size_to_mat4(loc: Vec3, eul: Vec3, size: Vec3, order: i16) -> Mat4 {
    let t = mul(&eul_o_to_mat3(eul, order), &size_to_mat3(size));
    let mut r = mat4_from_mat3(&t);
    r[3] = [loc[0], loc[1], loc[2], 1.0];
    r
}
/// Compose location/quaternion/size (upstream `loc_quat_size_to_mat4`).
pub fn loc_quat_size_to_mat4(loc: Vec3, quat: Quat, size: Vec3) -> Mat4 {
    let t = mul(&quat_to_mat3(quat), &size_to_mat3(size));
    let mut r = mat4_from_mat3(&t);
    r[3] = [loc[0], loc[1], loc[2], 1.0];
    r
}

/// Translate in the matrix's own frame (upstream `translate_m4`).
pub fn translate_m4(m: &mut Mat4, t: Vec3) {
    for r in 0..3 {
        m[3][r] += t[0] * m[0][r] + t[1] * m[1][r] + t[2] * m[2][r];
    }
}
/// Rotate the axis columns about a world axis `'X'|'Y'|'Z'`
/// (upstream `rotate_m4`).
pub fn rotate_m4(m: &mut Mat4, axis: char, angle: f32) {
    let (s, c) = angle.sin_cos();
    // Column pairs rotated per axis, matching upstream sign patterns.
    let (b, d, flip) = match axis {
        'X' => (1, 2, false),
        'Y' => (0, 2, true),
        _ => (0, 1, false),
    };
    for col in 0..4 {
        let (x, y) = (m[b][col], m[d][col]);
        if flip {
            m[b][col] = c * x - s * y;
            m[d][col] = s * x + c * y;
        } else {
            m[b][col] = c * x + s * y;
            m[d][col] = -s * x + c * y;
        }
    }
}
/// Re-pivot a transform around `pivot` (upstream `transform_pivot_set_m4`).
pub fn transform_pivot_set_m4(m: &mut Mat4, pivot: Vec3) {
    let mut t: Mat4 = identity();
    t[3] = [pivot[0], pivot[1], pivot[2], 1.0];
    *m = mul(&t, m);
    t[3] = [-pivot[0], -pivot[1], -pivot[2], 1.0];
    *m = mul(m, &t);
}

// ---------------------------------------------------------------------------
// SVD, polar decomposition, blending/interpolation, pseudo-inverse.
// ---------------------------------------------------------------------------

/// Singular value decomposition by one-sided Jacobi rotations.
/// Returns `(u, s, v)` with the mathematical identity `A = U * diag(s) * V^T`
/// (in Blender product order: `mul_series(&[u, diag, transpose(v)])`).
/// Upstream: `svd_m4` (and the internal 3x3 SVD used by polar decomposition).
pub fn svd<const N: usize>(a: &[[f32; N]; N]) -> ([[f32; N]; N], [f32; N], [[f32; N]; N]) {
    // Columns of the mathematical matrix are a[col] read top-to-bottom,
    // which is exactly the stored column. Orthogonalise them pairwise.
    let mut cols: Vec<Vec<f64>> = (0..N)
        .map(|c| (0..N).map(|r| a[c][r] as f64).collect())
        .collect();
    let mut v: Vec<Vec<f64>> = (0..N)
        .map(|c| (0..N).map(|r| if r == c { 1.0 } else { 0.0 }).collect())
        .collect();
    for _ in 0..100 {
        let mut done = true;
        for p in 0..N {
            for q in (p + 1)..N {
                let alpha: f64 = cols[p].iter().map(|x| x * x).sum();
                let beta: f64 = cols[q].iter().map(|x| x * x).sum();
                let gamma: f64 = (0..N).map(|i| cols[p][i] * cols[q][i]).sum();
                if alpha == 0.0 || beta == 0.0 || gamma.abs() <= 1e-15 * (alpha * beta).sqrt() {
                    continue;
                }
                done = false;
                let zeta = (beta - alpha) / (2.0 * gamma);
                let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = c * t;
                for i in 0..N {
                    let (xp, xq) = (cols[p][i], cols[q][i]);
                    cols[p][i] = c * xp - s * xq;
                    cols[q][i] = s * xp + c * xq;
                    let (vp, vq) = (v[p][i], v[q][i]);
                    v[p][i] = c * vp - s * vq;
                    v[q][i] = s * vp + c * vq;
                }
            }
        }
        if done {
            break;
        }
    }
    let mut u = [[0.0; N]; N];
    let mut svals = [0.0; N];
    let mut vmat = [[0.0; N]; N];
    for c in 0..N {
        let l = cols[c].iter().map(|x| x * x).sum::<f64>().sqrt();
        svals[c] = l as f32;
        for r in 0..N {
            u[c][r] = if l > 0.0 { (cols[c][r] / l) as f32 } else { 0.0 };
            vmat[c][r] = v[c][r] as f32;
        }
    }
    (u, svals, vmat)
}
/// 4x4 SVD (upstream `svd_m4`).
pub fn svd_m4(a: &Mat4) -> (Mat4, [f32; 4], Mat4) {
    svd(a)
}
/// Right polar decomposition `M = U * P` (upstream `mat3_polar_decompose`).
pub fn mat3_polar_decompose(m: &Mat3) -> (Mat3, Mat3) {
    let (w, s, v) = svd(m);
    let vt = transpose(&v);
    let u = mul(&w, &vt);
    let p = mul_series(&[v, size_to_mat3(s), vt]);
    (u, p)
}

fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])]
}
/// Blend two 3x3 transforms by `src_weight` (upstream `blend_m3_m3m3`).
pub fn blend_m3(dst: &Mat3, src: &Mat3, src_weight: f32) -> Mat3 {
    let (drot, dsize) = mat3_to_rot_size(dst);
    let (srot, ssize) = mat3_to_rot_size(src);
    let q = quat_slerp(mat3_to_quat(&drot), mat3_to_quat(&srot), src_weight);
    mul(&quat_to_mat3(q), &size_to_mat3(lerp3(dsize, ssize, src_weight)))
}
/// Blend two 4x4 transforms by `src_weight` (upstream `blend_m4_m4m4`).
pub fn blend_m4(dst: &Mat4, src: &Mat4, src_weight: f32) -> Mat4 {
    let (dloc, drot, dsize) = mat4_to_loc_rot_size(dst);
    let (sloc, srot, ssize) = mat4_to_loc_rot_size(src);
    let q = quat_slerp(mat3_to_quat(&drot), mat3_to_quat(&srot), src_weight);
    loc_quat_size_to_mat4(
        lerp3(dloc, sloc, src_weight),
        q,
        lerp3(dsize, ssize, src_weight),
    )
}
/// Interpolate 3x3 transforms via polar decomposition
/// (upstream `interp_m3_m3m3`).
pub fn interp_m3(a: &Mat3, b: &Mat3, t: f32) -> Mat3 {
    let (mut ua, mut pa) = mat3_polar_decompose(a);
    let (mut ub, mut pb) = mat3_polar_decompose(b);
    // Quaternions cannot carry a single-axis flip; move it into P.
    if is_negative_m3(&ua) {
        negate(&mut ua);
        negate(&mut pa);
    }
    if is_negative_m3(&ub) {
        negate(&mut ub);
        negate(&mut pb);
    }
    let u = quat_to_mat3(quat_slerp(mat3_to_quat(&ua), mat3_to_quat(&ub), t));
    let mut p = [[0.0; 3]; 3];
    for i in 0..3 {
        p[i] = lerp3(pa[i], pb[i], t);
    }
    mul(&u, &p)
}
/// Interpolate 4x4 transforms (upstream `interp_m4_m4m4`).
pub fn interp_m4(a: &Mat4, b: &Mat4, t: f32) -> Mat4 {
    let r3 = interp_m3(&mat3_from_mat4(a), &mat3_from_mat4(b), t);
    let mut r = mat4_from_mat3(&r3);
    let loc = lerp3([a[3][0], a[3][1], a[3][2]], [b[3][0], b[3][1], b[3][2]], t);
    r[3] = [loc[0], loc[1], loc[2], 1.0];
    r
}

/// Moore-Penrose pseudo-inverse with singular values below `epsilon`
/// dropped (upstream `pseudoinverse_m4_m4`/`pseudoinverse_m3_m3`; the 3x3
/// form tries the regular inverse first, as upstream does).
pub fn pseudoinverse<const N: usize>(m: &[[f32; N]; N], epsilon: f32) -> [[f32; N]; N] {
    let (u, s, v) = svd(m);
    let mut sinv = [[0.0; N]; N];
    for i in 0..N {
        sinv[i][i] = if s[i] < epsilon { 0.0 } else { 1.0 / s[i] };
    }
    // pinv = V * S+ * U^T mathematically.
    mul_series(&[v, sinv, transpose(&u)])
}
pub fn pseudoinverse_m3(m: &Mat3, epsilon: f32) -> Mat3 {
    let (inv, ok) = invert(m);
    if ok {
        inv
    } else {
        pseudoinverse(m, epsilon)
    }
}

/// Inverse that never fails: nudges a degenerate matrix, then falls back
/// to identity (upstream `invert_m4_m4_safe`).
pub fn invert_m4_safe(m: &Mat4) -> Mat4 {
    let (inv, ok) = invert(m);
    if ok {
        return inv;
    }
    let mut tmp = *m;
    for i in 0..3 {
        tmp[i][i] += 1e-8;
    }
    let (inv, ok) = invert(&tmp);
    if ok {
        inv
    } else {
        identity()
    }
}
/// Inverse that repairs zero axes orthogonally before giving up
/// (upstream `invert_m4_m4_safe_ortho`/`invert_m3_m3_safe_ortho`).
pub fn invert_safe_ortho<const N: usize>(m: &[[f32; N]; N]) -> [[f32; N]; N] {
    let (inv, ok) = invert(m);
    if ok {
        return inv;
    }
    let mut tmp = *m;
    if orthogonalize_zero_axes(&mut tmp, 1.0) {
        let (inv, ok) = invert(&tmp);
        if ok {
            return inv;
        }
    }
    identity()
}

/// Paired forward/inverse space transforms (upstream `SpaceTransform` and
/// `BLI_space_transform_*`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceTransform {
    pub local_to_target: Mat4,
    pub target_to_local: Mat4,
}
impl SpaceTransform {
    /// From local and target world matrices (upstream
    /// `BLI_space_transform_from_matrices`).
    pub fn from_matrices(local: &Mat4, target: &Mat4) -> Self {
        let (itarget, _) = invert(target);
        let local_to_target = mul(&itarget, local);
        let (target_to_local, _) = invert(&local_to_target);
        Self { local_to_target, target_to_local }
    }
    /// Global variant (upstream `BLI_space_transform_global_from_matrices`).
    pub fn global_from_matrices(local: &Mat4, target: &Mat4) -> Self {
        let (ilocal, _) = invert(local);
        let local_to_target = mul(target, &ilocal);
        let (target_to_local, _) = invert(&local_to_target);
        Self { local_to_target, target_to_local }
    }
    /// Upstream `BLI_space_transform_apply`.
    pub fn apply(&self, co: Vec3) -> Vec3 {
        mul_v3_m4v3(&self.local_to_target, co)
    }
    /// Upstream `BLI_space_transform_invert`.
    pub fn invert_point(&self, co: Vec3) -> Vec3 {
        mul_v3_m4v3(&self.target_to_local, co)
    }
    /// Upstream `BLI_space_transform_apply_normal`.
    pub fn apply_normal(&self, no: Vec3) -> Vec3 {
        normalize3(mul_v3_mat3_m4v3(&self.local_to_target, no)).0
    }
    /// Upstream `BLI_space_transform_invert_normal`.
    pub fn invert_normal(&self, no: Vec3) -> Vec3 {
        normalize3(mul_transposed_mat3_m4_v3(&self.local_to_target, no)).0
    }
}

/// Row-wise text form (upstream `print_m3`/`print_m4`, returning instead
/// of printing).
pub fn format_m3(name: &str, m: &Mat3) -> String {
    let mut s = format!("{name}\n");
    for r in 0..3 {
        s += &format!("{} {} {}\n", m[0][r], m[1][r], m[2][r]);
    }
    s
}
pub fn format_m4(name: &str, m: &Mat4) -> String {
    let mut s = format!("{name}\n");
    for r in 0..4 {
        s += &format!("{} {} {} {}\n", m[0][r], m[1][r], m[2][r], m[3][r]);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx<const N: usize>(a: &[[f32; N]; N], b: &[[f32; N]; N]) -> bool {
        compare(a, b, 1e-5)
    }

    #[test]
    fn product_applies_second_operand_first() {
        // Scale then translate: point (1,0,0) -> (2,0,0) -> (12,0,0).
        let scale = size_to_mat4([2.0, 1.0, 1.0]);
        let mut trans: Mat4 = identity();
        trans[3][0] = 10.0;
        let m = mul(&trans, &scale);
        assert_eq!(mul_v3_m4v3(&m, [1.0, 0.0, 0.0]), [12.0, 0.0, 0.0]);
    }

    #[test]
    fn inverse_round_trip_and_singular() {
        let m = loc_quat_size_to_mat4([1.0, 2.0, 3.0], [0.5, 0.5, 0.5, 0.5], [2.0, 3.0, 4.0]);
        let (inv, ok) = invert(&m);
        assert!(ok && approx(&mul(&m, &inv), &identity()));
        let (adj, ok) = invert::<3>(&zero());
        assert!(!ok && adj == zero());
    }

    #[test]
    fn decompose_recompose() {
        let m = loc_eul_o_size_to_mat4([1.0, -2.0, 0.5], [0.3, -0.2, 0.9], [2.0, 1.0, 0.5], 0);
        let (loc, quat, size) = mat4_decompose(&m);
        assert!(approx(&loc_quat_size_to_mat4(loc, quat, size), &m));
    }

    #[test]
    fn orthogonalize_and_zero_axes() {
        let mut m: Mat3 = [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 2.0]];
        orthogonalize(&mut m, 0);
        assert!(is_orthogonal(&m));
        let mut z: Mat4 = identity();
        z[1] = [0.0; 4];
        assert!(orthogonalize_zero_axes(&mut z, 1.0));
        assert!(invert(&z).1);
    }

    #[test]
    fn svd_reconstructs_and_pinv_inverts() {
        let m: Mat3 = [[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 0.0]];
        let pinv = pseudoinverse(&m, 1e-6);
        assert!(approx(&pinv, &[[0.5, 0.0, 0.0], [0.0, 1.0 / 3.0, 0.0], [0.0, 0.0, 0.0]]));
        let (u, s, v) = svd(&m);
        let mut diag = zero::<3>();
        for i in 0..3 {
            diag[i][i] = s[i];
        }
        assert!(approx(&mul_series(&[u, diag, transpose(&v)]), &m));
    }

    #[test]
    fn interp_endpoints_and_polar() {
        let a: Mat3 = identity();
        let b = axis_rotation_m3(2, std::f32::consts::FRAC_PI_2);
        assert!(approx(&interp_m3(&a, &b, 0.0), &a));
        assert!(approx(&interp_m3(&a, &b, 1.0), &b));
        let (u, p) = mat3_polar_decompose(&mul(&b, &size_to_mat3([2.0, 1.0, 1.0])));
        assert!(is_orthonormal(&u));
        assert!(approx(&mul(&u, &p), &mul(&b, &size_to_mat3([2.0, 1.0, 1.0]))));
    }
}

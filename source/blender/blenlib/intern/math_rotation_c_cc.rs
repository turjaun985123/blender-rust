//! Rust equivalent of upstream Blender file
//! `source/blender/blenlib/intern/math_rotation_c.cc` (upstream commit 7d892b4e):
//! the C rotation API — quaternions, axis-angle, XYZ and arbitrary-order Eulers,
//! dual quaternions, track-axis helpers and angle utilities.
//!
//! Conventions match upstream: quaternions are `(w, x, y, z)`, matrices are
//! column-major (`m[col][row]`), Euler XYZ means `R = Rz * Ry * Rx`, and Euler
//! order codes follow `eEulerRotationOrders` (1=XYZ .. 6=ZYX, 0=XYZ default).
//! Functions return values instead of writing through out-parameters; original
//! names are kept. All public functions of the original are implemented.

use std::f32::consts::PI;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_rotation_c.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2504;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Quaternion `(w, x, y, z)`, original: `float q[4]`.
pub type Quat = [f32; 4];
/// 3-vector, original: `float v[3]`.
pub type Vec3 = [f32; 3];
/// Column-major 3x3 matrix, original: `float m[3][3]`.
pub type Mat3 = [[f32; 3]; 3];
/// Column-major 4x4 matrix, original: `float m[4][4]`.
pub type Mat4 = [[f32; 4]; 4];
/// Euler angles `(x, y, z)` in radians, original: `float eul[3]`.
pub type Euler = [f32; 3];

/// Euler rotation order, original: `eEulerRotationOrders` codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EulerOrder {
    #[default]
    Xyz = 1,
    Xzy = 2,
    Yxz = 3,
    Yzx = 4,
    Zxy = 5,
    Zyx = 6,
}

impl EulerOrder {
    /// Original: `get_rotation_order_info(order)` clamping (0 -> XYZ, >6 -> ZYX).
    pub fn from_code(order: i16) -> Self {
        match order {
            i16::MIN..=1 => Self::Xyz,
            2 => Self::Xzy,
            3 => Self::Yxz,
            4 => Self::Yzx,
            5 => Self::Zxy,
            _ => Self::Zyx,
        }
    }
    /// Original: `RotOrderInfo { axis, parity }`.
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

/* Small vector/matrix helpers (upstream: BLI_math_vector / matrix C API). */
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
    let len = len3(a);
    if len != 0.0 {
        ([a[0] / len, a[1] / len, a[2] / len], len)
    } else {
        (a, 0.0)
    }
}
fn ortho3(v: Vec3) -> Vec3 {
    // A vector orthogonal to v (upstream ortho_v3_v3).
    let axis = if v[0].abs() < v[1].abs() && v[0].abs() < v[2].abs() {
        [1.0, 0.0, 0.0]
    } else if v[1].abs() < v[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    cross3(v, axis)
}
fn safe_acos(x: f32) -> f32 {
    x.clamp(-1.0, 1.0).acos()
}
pub fn unit_m3() -> Mat3 {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}
pub fn unit_m4() -> Mat4 {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
fn mul_m3_m3(a: Mat3, b: Mat3) -> Mat3 {
    let mut r = [[0.0; 3]; 3];
    for c in 0..3 {
        for row in 0..3 {
            r[c][row] = a[0][row] * b[c][0] + a[1][row] * b[c][1] + a[2][row] * b[c][2];
        }
    }
    r
}
fn mul_m3_v3(m: Mat3, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
fn normalize_m3(m: Mat3) -> Mat3 {
    let mut r = m;
    for c in 0..3 {
        r[c] = normalize3(m[c]).0;
    }
    r
}
fn determinant_m3(m: Mat3) -> f32 {
    dot3(m[0], cross3(m[1], m[2]))
}
fn invert_m3(m: Mat3) -> Mat3 {
    let det = determinant_m3(m);
    if det == 0.0 {
        return unit_m3();
    }
    let inv_det = 1.0 / det;
    // Rows of the inverse are cross products of column pairs (adjugate).
    let r0 = cross3(m[1], m[2]);
    let r1 = cross3(m[2], m[0]);
    let r2 = cross3(m[0], m[1]);
    [
        [r0[0] * inv_det, r1[0] * inv_det, r2[0] * inv_det],
        [r0[1] * inv_det, r1[1] * inv_det, r2[1] * inv_det],
        [r0[2] * inv_det, r1[2] * inv_det, r2[2] * inv_det],
    ]
}
fn copy_m3_m4(m: Mat4) -> Mat3 {
    [
        [m[0][0], m[0][1], m[0][2]],
        [m[1][0], m[1][1], m[1][2]],
        [m[2][0], m[2][1], m[2][2]],
    ]
}
fn copy_m4_m3(m: Mat3) -> Mat4 {
    let mut r = unit_m4();
    for c in 0..3 {
        r[c][..3].copy_from_slice(&m[c]);
    }
    r
}
fn mul_m4_m4(a: Mat4, b: Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for c in 0..4 {
        for row in 0..4 {
            r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
        }
    }
    r
}
fn invert_m4(m: Mat4) -> Mat4 {
    // Gauss-Jordan with partial pivoting on rows.
    let mut a = [[0.0f64; 8]; 4];
    for row in 0..4 {
        for c in 0..4 {
            a[row][c] = m[c][row] as f64;
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
            .unwrap();
        if a[pivot][col].abs() < 1e-12 {
            return unit_m4();
        }
        a.swap(col, pivot);
        let d = a[col][col];
        for v in &mut a[col] {
            *v /= d;
        }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for k in 0..8 {
                    let sub = f * a[col][k];
                    a[row][k] -= sub;
                }
            }
        }
    }
    let mut r = [[0.0; 4]; 4];
    for row in 0..4 {
        for c in 0..4 {
            r[c][row] = a[row][4 + c] as f32;
        }
    }
    r
}
fn mul_m4_v3(m: Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2],
    ]
}

/* ------------------------------------------------------------------ */
/* Quaternion basics.                                                  */

/// Original: `unit_axis_angle(axis, angle)`.
pub fn unit_axis_angle() -> (Vec3, f32) {
    ([0.0, 1.0, 0.0], 0.0)
}
/// Original: `unit_qt(q)`.
pub fn unit_qt() -> Quat {
    [1.0, 0.0, 0.0, 0.0]
}
/// Original: `copy_qt_qt(q, a)`.
pub fn copy_qt_qt(a: Quat) -> Quat {
    a
}
/// Original: `is_zero_qt(q)`.
pub fn is_zero_qt(q: Quat) -> bool {
    q == [0.0; 4]
}
/// Original: `mul_qt_qtqt(q, a, b)` — Hamilton product a*b (apply b, then a).
pub fn mul_qt_qtqt(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] + a[2] * b[0] + a[3] * b[1] - a[1] * b[3],
        a[0] * b[3] + a[3] * b[0] + a[1] * b[2] - a[2] * b[1],
    ]
}
/// Original: `mul_qt_v3(q, r)` — rotate vector by quaternion in place.
pub fn mul_qt_v3(q: Quat, r: Vec3) -> Vec3 {
    let qv = [q[1], q[2], q[3]];
    let t = cross3(qv, r);
    let t = [2.0 * t[0], 2.0 * t[1], 2.0 * t[2]];
    let c = cross3(qv, t);
    [
        r[0] + q[0] * t[0] + c[0],
        r[1] + q[0] * t[1] + c[1],
        r[2] + q[0] * t[2] + c[2],
    ]
}
/// Original: `conjugate_qt_qt(q1, q2)` / `conjugate_qt(q)`.
pub fn conjugate_qt(q: Quat) -> Quat {
    [q[0], -q[1], -q[2], -q[3]]
}
/// Original: `dot_qtqt(a, b)`.
pub fn dot_qtqt(a: Quat, b: Quat) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}
/// Original: `mul_qt_fl(q, f)`.
pub fn mul_qt_fl(q: Quat, f: f32) -> Quat {
    [q[0] * f, q[1] * f, q[2] * f, q[3] * f]
}
/// Original: `invert_qt(q)` / `invert_qt_qt(q1, q2)` (zero quat unchanged).
pub fn invert_qt(q: Quat) -> Quat {
    let f = dot_qtqt(q, q);
    if f == 0.0 {
        q
    } else {
        mul_qt_fl(conjugate_qt(q), 1.0 / f)
    }
}
/// Original: `invert_qt_normalized(q)` / `invert_qt_qt_normalized(q1, q2)`.
pub fn invert_qt_normalized(q: Quat) -> Quat {
    conjugate_qt(q)
}
/// Original: `sub_qt_qtqt(q, a, b)` — a * conjugate(b) with w negated form.
pub fn sub_qt_qtqt(a: Quat, b: Quat) -> Quat {
    mul_qt_qtqt(a, [-b[0], b[1], b[2], b[3]])
}
/// Original: `normalize_qt(q)` / `normalize_qt_qt(r, q)` — returns (unit, length);
/// zero quaternion becomes (0,1,0,0) as upstream.
pub fn normalize_qt(q: Quat) -> (Quat, f32) {
    let len = dot_qtqt(q, q).sqrt();
    if len != 0.0 {
        (mul_qt_fl(q, 1.0 / len), len)
    } else {
        ([0.0, 1.0, 0.0, 0.0], 0.0)
    }
}
/// Original: `pow_qt_fl_normalized(q, fac)` — scale rotation angle by `fac`.
pub fn pow_qt_fl_normalized(q: Quat, fac: f32) -> Quat {
    let angle = fac * safe_acos(q[0]);
    let (si, co) = angle.sin_cos();
    let axis = normalize3([q[1], q[2], q[3]]).0;
    [co, axis[0] * si, axis[1] * si, axis[2] * si]
}
/// Original: `quat_to_compatible_quat(q, a, old)` — representative of `a`
/// closest to `old` (for animation continuity).
pub fn quat_to_compatible_quat(a: Quat, old: Quat) -> Quat {
    let (old_unit, len) = normalize_qt(old);
    if len > 1e-4 {
        let delta = rotation_between_quats_to_quat(old_unit, a);
        let q = mul_qt_qtqt(old, delta);
        let neg = mul_qt_fl(q, -1.0);
        let dist = |x: Quat| (0..4).map(|i| (x[i] - old[i]).powi(2)).sum::<f32>();
        if dist(neg) < dist(q) {
            neg
        } else {
            q
        }
    } else {
        a
    }
}

/// Original: `quat_to_mat3(m, q)` (assumes normalized q).
pub fn quat_to_mat3(q: Quat) -> Mat3 {
    let (w, x, y, z) = (q[0] as f64, q[1] as f64, q[2] as f64, q[3] as f64);
    let s = std::f64::consts::SQRT_2;
    let (q0, q1, q2, q3) = (s * w, s * x, s * y, s * z);
    let (qda, qdb, qdc) = (q0 * q1, q0 * q2, q0 * q3);
    let (qaa, qab, qac) = (q1 * q1, q1 * q2, q1 * q3);
    let (qbb, qbc, qcc) = (q2 * q2, q2 * q3, q3 * q3);
    [
        [
            (1.0 - qbb - qcc) as f32,
            (qdc + qab) as f32,
            (-qdb + qac) as f32,
        ],
        [
            (-qdc + qab) as f32,
            (1.0 - qaa - qcc) as f32,
            (qda + qbc) as f32,
        ],
        [
            (qdb + qac) as f32,
            (-qda + qbc) as f32,
            (1.0 - qaa - qbb) as f32,
        ],
    ]
}
/// Original: `quat_to_mat4(m, q)`.
pub fn quat_to_mat4(q: Quat) -> Mat4 {
    copy_m4_m3(quat_to_mat3(q))
}

/// Original: `mat3_normalized_to_quat_fast(q, mat)` — unit, non-negative
/// determinant assumed; canonical result has w >= 0.
pub fn mat3_normalized_to_quat_fast(m: Mat3) -> Quat {
    // Largest-component branch method (Mike Day), canonical sign.
    let mut q: Quat;
    if m[2][2] < 0.0 {
        if m[0][0] > m[1][1] {
            let trace = 1.0 + m[0][0] - m[1][1] - m[2][2];
            let mut s = 2.0 * trace.max(0.0).sqrt();
            if m[1][2] < m[2][1] {
                s = -s;
            }
            q = [0.0; 4];
            q[1] = 0.25 * s;
            let inv = 1.0 / s;
            q[0] = (m[1][2] - m[2][1]) * inv;
            q[2] = (m[0][1] + m[1][0]) * inv;
            q[3] = (m[2][0] + m[0][2]) * inv;
        } else {
            let trace = 1.0 - m[0][0] + m[1][1] - m[2][2];
            let mut s = 2.0 * trace.max(0.0).sqrt();
            if m[2][0] < m[0][2] {
                s = -s;
            }
            q = [0.0; 4];
            q[2] = 0.25 * s;
            let inv = 1.0 / s;
            q[0] = (m[2][0] - m[0][2]) * inv;
            q[1] = (m[0][1] + m[1][0]) * inv;
            q[3] = (m[1][2] + m[2][1]) * inv;
        }
    } else if m[0][0] < -m[1][1] {
        let trace = 1.0 - m[0][0] - m[1][1] + m[2][2];
        let mut s = 2.0 * trace.max(0.0).sqrt();
        if m[0][1] < m[1][0] {
            s = -s;
        }
        q = [0.0; 4];
        q[3] = 0.25 * s;
        let inv = 1.0 / s;
        q[0] = (m[0][1] - m[1][0]) * inv;
        q[1] = (m[2][0] + m[0][2]) * inv;
        q[2] = (m[1][2] + m[2][1]) * inv;
    } else {
        let trace = 1.0 + m[0][0] + m[1][1] + m[2][2];
        let s = 2.0 * trace.max(0.0).sqrt();
        q = [0.0; 4];
        q[0] = 0.25 * s;
        let inv = 1.0 / s;
        q[1] = (m[1][2] - m[2][1]) * inv;
        q[2] = (m[2][0] - m[0][2]) * inv;
        q[3] = (m[0][1] - m[1][0]) * inv;
    }
    normalize_qt(q).0
}

/// Original: `mat3_normalized_to_quat_with_checks` (static) — non-finite or
/// negative-determinant matrices are repaired before conversion.
fn mat3_normalized_to_quat_with_checks(mut m: Mat3) -> Quat {
    let det = determinant_m3(m);
    if !det.is_finite() {
        m = unit_m3();
    } else if det < 0.0 {
        for c in 0..3 {
            for r in 0..3 {
                m[c][r] = -m[c][r];
            }
        }
    }
    mat3_normalized_to_quat_fast(m)
}
/// Original: `mat3_normalized_to_quat(q, mat)`.
pub fn mat3_normalized_to_quat(m: Mat3) -> Quat {
    mat3_normalized_to_quat_with_checks(m)
}
/// Original: `mat3_to_quat(q, mat)`.
pub fn mat3_to_quat(m: Mat3) -> Quat {
    mat3_normalized_to_quat_with_checks(normalize_m3(m))
}
/// Original: `mat4_normalized_to_quat(q, mat)`.
pub fn mat4_normalized_to_quat(m: Mat4) -> Quat {
    mat3_normalized_to_quat_with_checks(copy_m3_m4(m))
}
/// Original: `mat4_to_quat(q, mat)`.
pub fn mat4_to_quat(m: Mat4) -> Quat {
    mat3_normalized_to_quat_with_checks(normalize_m3(copy_m3_m4(m)))
}
/// Original: `mat3_to_quat_legacy(q, wmat)` — kept for particle/boid parity.
pub fn mat3_to_quat_legacy(wmat: Mat3) -> Quat {
    let mat = normalize_m3(wmat);
    let nor = normalize3([mat[2][1], -mat[2][0], 0.0]).0;
    let half = 0.5 * safe_acos(mat[2][2]);
    let (si, co) = half.sin_cos();
    let q1 = [co, -nor[0] * si, -nor[1] * si, -nor[2] * si];
    let imat = invert_m3(quat_to_mat3(q1));
    let x_axis = mul_m3_v3(imat, mat[0]);
    let half = 0.5 * x_axis[1].atan2(x_axis[0]);
    let (si, co) = half.sin_cos();
    mul_qt_qtqt(q1, [co, 0.0, 0.0, si])
}

/// Original: `rotation_between_vecs_to_mat3(m, v1, v2)` (unit vectors).
pub fn rotation_between_vecs_to_mat3(v1: Vec3, v2: Vec3) -> Mat3 {
    let axis = cross3(v1, v2);
    let (axis, sin) = normalize3(axis);
    let cos = dot3(v1, v2);
    if sin > f32::EPSILON {
        axis_angle_normalized_to_mat3_ex(axis, sin, cos)
    } else if cos > 0.0 {
        unit_m3()
    } else {
        let axis = normalize3(ortho3(v1)).0;
        axis_angle_normalized_to_mat3_ex(axis, 0.0, -1.0)
    }
}
/// Original: `rotation_between_vecs_to_quat(q, v1, v2)` (unit vectors).
pub fn rotation_between_vecs_to_quat(v1: Vec3, v2: Vec3) -> Quat {
    let axis = cross3(v1, v2);
    let (axis, sin) = normalize3(axis);
    if sin > f32::EPSILON {
        let angle = safe_acos(dot3(v1, v2));
        axis_angle_normalized_to_quat(axis, angle)
    } else if dot3(v1, v2) > 0.0 {
        unit_qt()
    } else {
        axis_angle_to_quat(ortho3(v1), PI)
    }
}
/// Original: `rotation_between_quats_to_quat(q, q1, q2)`.
pub fn rotation_between_quats_to_quat(q1: Quat, q2: Quat) -> Quat {
    let inv = mul_qt_fl(conjugate_qt(q1), 1.0 / dot_qtqt(q1, q1));
    mul_qt_qtqt(inv, q2)
}
/// Original: `quat_split_swing_and_twist(q_in, axis, r_swing, r_twist)` —
/// returns (twist angle, swing, twist).
pub fn quat_split_swing_and_twist(q_in: Quat, axis: usize) -> (f32, Quat, Quat) {
    assert!(axis <= 2);
    let q = if q_in[0] < 0.0 {
        mul_qt_fl(q_in, -1.0)
    } else {
        q_in
    };
    let t = q[axis + 1].atan2(q[0]);
    let (sin_t, cos_t) = t.sin_cos();
    let mut twist = [cos_t, 0.0, 0.0, 0.0];
    twist[axis + 1] = sin_t;
    let mut twist_inv = [cos_t, 0.0, 0.0, 0.0];
    twist_inv[axis + 1] = -sin_t;
    let swing = mul_qt_qtqt(q, twist_inv);
    (2.0 * t, swing, twist)
}

/* Quaternion angles (original section: Quaternion Angle / Signed). */
/// Original: `angle_normalized_qt(q)`.
pub fn angle_normalized_qt(q: Quat) -> f32 {
    2.0 * safe_acos(q[0])
}
/// Original: `angle_qt(q)`.
pub fn angle_qt(q: Quat) -> f32 {
    angle_normalized_qt(normalize_qt(q).0)
}
/// Original: `angle_normalized_qtqt(q1, q2)`.
pub fn angle_normalized_qtqt(q1: Quat, q2: Quat) -> f32 {
    angle_normalized_qt(rotation_between_quats_to_quat(q1, q2))
}
/// Original: `angle_qtqt(q1, q2)`.
pub fn angle_qtqt(q1: Quat, q2: Quat) -> f32 {
    angle_normalized_qtqt(normalize_qt(q1).0, normalize_qt(q2).0)
}
/// Original: `angle_signed_normalized_qt(q)`.
pub fn angle_signed_normalized_qt(q: Quat) -> f32 {
    if q[0] >= 0.0 {
        2.0 * safe_acos(q[0])
    } else {
        -2.0 * safe_acos(-q[0])
    }
}
/// Original: `angle_signed_normalized_qtqt(q1, q2)`.
pub fn angle_signed_normalized_qtqt(q1: Quat, q2: Quat) -> f32 {
    if dot_qtqt(q1, q2) >= 0.0 {
        angle_normalized_qtqt(q1, q2)
    } else {
        -angle_normalized_qtqt(q1, mul_qt_fl(q2, -1.0))
    }
}
/// Original: `angle_signed_qt(q)`.
pub fn angle_signed_qt(q: Quat) -> f32 {
    angle_signed_normalized_qt(normalize_qt(q).0)
}
/// Original: `angle_signed_qtqt(q1, q2)`.
pub fn angle_signed_qtqt(q1: Quat, q2: Quat) -> f32 {
    if dot_qtqt(q1, q2) >= 0.0 {
        angle_qtqt(q1, q2)
    } else {
        -angle_qtqt(q1, mul_qt_fl(q2, -1.0))
    }
}

/// Original: `vec_to_quat(q, vec, axis, upflag)` — quaternion aiming the given
/// signed axis (0..2 positive, 3..5 negative) along `vec`, up axis `upflag`.
pub fn vec_to_quat(vec: Vec3, axis_in: i16, upflag: i16) -> Quat {
    let eps = 1e-4f32;
    assert!((0..=5).contains(&axis_in) && (0..=2).contains(&upflag));
    let len = len3(vec);
    if len == 0.0 {
        return unit_qt();
    }
    let (axis, tvec) = if axis_in > 2 {
        ((axis_in - 3) as usize, vec)
    } else {
        (axis_in as usize, [-vec[0], -vec[1], -vec[2]])
    };
    let (mut nor, co) = match axis {
        0 => {
            let mut nor = [0.0, -tvec[2], tvec[1]];
            if tvec[1].abs() + tvec[2].abs() < eps {
                nor[1] = 1.0;
            }
            (nor, tvec[0])
        }
        1 => {
            let mut nor = [tvec[2], 0.0, -tvec[0]];
            if tvec[0].abs() + tvec[2].abs() < eps {
                nor[2] = 1.0;
            }
            (nor, tvec[1])
        }
        _ => {
            let mut nor = [-tvec[1], tvec[0], 0.0];
            if tvec[0].abs() + tvec[1].abs() < eps {
                nor[0] = 1.0;
            }
            (nor, tvec[2])
        }
    };
    nor = normalize3(nor).0;
    let mut q = axis_angle_normalized_to_quat(nor, safe_acos(co / len));
    if axis != upflag as usize {
        let mat = quat_to_mat3(q);
        let fp = mat[2];
        let angle = match (axis, upflag) {
            (0, 1) => 0.5 * fp[2].atan2(fp[1]),
            (0, _) => -0.5 * fp[1].atan2(fp[2]),
            (1, 0) => -0.5 * fp[2].atan2(fp[0]),
            (1, _) => 0.5 * fp[0].atan2(fp[2]),
            (2, 0) => 0.5 * (-fp[1]).atan2(-fp[0]),
            _ => -0.5 * (-fp[0]).atan2(-fp[1]),
        };
        let (si, co) = angle.sin_cos();
        let si = si / len;
        let q2 = [co, tvec[0] * si, tvec[1] * si, tvec[2] * si];
        q = mul_qt_qtqt(q2, q);
    }
    q
}

/// Original: `interp_dot_slerp(t, cosom, r_w)`.
pub fn interp_dot_slerp(t: f32, cosom: f32) -> [f32; 2] {
    if cosom.abs() < 1.0 - 1e-4 {
        let omega = cosom.acos();
        let sinom = omega.sin();
        [((1.0 - t) * omega).sin() / sinom, (t * omega).sin() / sinom]
    } else {
        [1.0 - t, t]
    }
}
/// Original: `interp_qt_qtqt(q, a, b, t)` — slerp along the shortest arc.
pub fn interp_qt_qtqt(a: Quat, b: Quat, t: f32) -> Quat {
    let mut cosom = dot_qtqt(a, b);
    let quat = if cosom < 0.0 {
        cosom = -cosom;
        mul_qt_fl(a, -1.0)
    } else {
        a
    };
    let w = interp_dot_slerp(t, cosom);
    [
        w[0] * quat[0] + w[1] * b[0],
        w[0] * quat[1] + w[1] * b[1],
        w[0] * quat[2] + w[1] * b[2],
        w[0] * quat[3] + w[1] * b[3],
    ]
}
/// Original: `add_qt_qtqt(q, a, b, t)` — q = a + t*b componentwise.
pub fn add_qt_qtqt(a: Quat, b: Quat, t: f32) -> Quat {
    [
        a[0] + t * b[0],
        a[1] + t * b[1],
        a[2] + t * b[2],
        a[3] + t * b[3],
    ]
}
/// Original: `tri_to_quat_ex(quat, v1, v2, v3, no_orig)`.
pub fn tri_to_quat_ex(v1: Vec3, v2: Vec3, _v3: Vec3, no_orig: Vec3) -> Quat {
    let mut n = normalize3([no_orig[1], -no_orig[0], 0.0]).0;
    if n[0] == 0.0 && n[1] == 0.0 {
        n[0] = 1.0;
    }
    let half = -0.5 * safe_acos(no_orig[2]);
    let (si, co) = half.sin_cos();
    let q1 = [co, n[0] * si, n[1] * si, 0.0];
    let imat = invert_m3(quat_to_mat3(q1));
    let edge = [v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]];
    let mut vec = mul_m3_v3(imat, edge);
    vec[2] = 0.0;
    vec = normalize3(vec).0;
    let half = 0.5 * vec[1].atan2(vec[0]);
    let (si, co) = half.sin_cos();
    mul_qt_qtqt(q1, [co, 0.0, 0.0, si])
}
/// Original: `tri_to_quat(q, a, b, c)` — returns (quat, normal length).
pub fn tri_to_quat(a: Vec3, b: Vec3, c: Vec3) -> (Quat, f32) {
    let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let (normal, len) = normalize3(cross3(e1, e2));
    (tri_to_quat_ex(a, b, c, normal), len)
}
/// Original: `sin_cos_from_fraction(numerator, denominator, r_sin, r_cos)` —
/// symmetric sin/cos of 2*pi*numerator/denominator via octant reduction.
pub fn sin_cos_from_fraction(numerator: i32, denominator: i32) -> (f32, f32) {
    assert!(0 <= numerator && numerator <= denominator && denominator > 0);
    let mut num = numerator * 8;
    let octant = num / denominator;
    let den = denominator * 8;
    let mut cos_sign = 1.0f32;
    let mut swap = false;
    match octant {
        0 => {}
        1 | 2 => {
            num = den / 4 - num;
            swap = true;
        }
        3 | 4 => {
            num = den / 2 - num;
            cos_sign = -1.0;
        }
        5 | 6 => {
            num -= den * 3 / 4;
            swap = true;
            cos_sign = -1.0;
        }
        7 => num -= den,
        _ => unreachable!("octant out of range"),
    }
    let angle = 2.0 * PI * (num as f32 / den as f32);
    let (sin, cos) = angle.sin_cos();
    let cos = cos * cos_sign;
    if swap {
        (cos, sin)
    } else {
        (sin, cos)
    }
}
/// Original: `print_qt(str, q)` — returns the formatted line instead of printing.
pub fn print_qt(name: &str, q: Quat) -> String {
    format!("{name}: {:.3} {:.3} {:.3} {:.3}", q[0], q[1], q[2], q[3])
}

/* ------------------------------------------------------------------ */
/* Axis-angle.                                                         */

/// Original: `axis_angle_normalized_to_quat(r, axis, angle)`.
pub fn axis_angle_normalized_to_quat(axis: Vec3, angle: f32) -> Quat {
    let (si, co) = (0.5 * angle).sin_cos();
    [co, axis[0] * si, axis[1] * si, axis[2] * si]
}
/// Original: `axis_angle_to_quat(r, axis, angle)`.
pub fn axis_angle_to_quat(axis: Vec3, angle: f32) -> Quat {
    let (nor, len) = normalize3(axis);
    if len != 0.0 {
        axis_angle_normalized_to_quat(nor, angle)
    } else {
        unit_qt()
    }
}
/// Original: `quat_to_axis_angle(axis, angle, q)`.
pub fn quat_to_axis_angle(q: Quat) -> (Vec3, f32) {
    let ha = safe_acos(q[0]);
    let mut si = ha.sin();
    if si.abs() < 0.0005 {
        si = 1.0;
    }
    let mut axis = [q[1] / si, q[2] / si, q[3] / si];
    if axis == [0.0; 3] {
        axis[1] = 1.0;
    }
    (axis, ha * 2.0)
}
/// Original: `axis_angle_to_eulO(eul, order, axis, angle)`.
pub fn axis_angle_to_eulo(axis: Vec3, angle: f32, order: EulerOrder) -> Euler {
    quat_to_eulo(axis_angle_to_quat(axis, angle), order)
}
/// Original: `eulO_to_axis_angle(axis, angle, eul, order)`.
pub fn eulo_to_axis_angle(eul: Euler, order: EulerOrder) -> (Vec3, f32) {
    quat_to_axis_angle(eulo_to_quat(eul, order))
}
/// Original: `axis_angle_normalized_to_mat3_ex(mat, axis, angle_sin, angle_cos)`
/// (Rodrigues' formula).
pub fn axis_angle_normalized_to_mat3_ex(axis: Vec3, angle_sin: f32, angle_cos: f32) -> Mat3 {
    let ico = 1.0 - angle_cos;
    let nsi = [axis[0] * angle_sin, axis[1] * angle_sin, axis[2] * angle_sin];
    let n = |i: usize, j: usize| axis[i] * axis[j] * ico;
    [
        [n(0, 0) + angle_cos, n(0, 1) + nsi[2], n(0, 2) - nsi[1]],
        [n(0, 1) - nsi[2], n(1, 1) + angle_cos, n(1, 2) + nsi[0]],
        [n(0, 2) + nsi[1], n(1, 2) - nsi[0], n(2, 2) + angle_cos],
    ]
}
/// Original: `axis_angle_normalized_to_mat3(R, axis, angle)`.
pub fn axis_angle_normalized_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    let (si, co) = angle.sin_cos();
    axis_angle_normalized_to_mat3_ex(axis, si, co)
}
/// Original: `axis_angle_to_mat3(R, axis, angle)`.
pub fn axis_angle_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    let (nor, len) = normalize3(axis);
    if len == 0.0 {
        unit_m3()
    } else {
        axis_angle_normalized_to_mat3(nor, angle)
    }
}
/// Original: `axis_angle_to_mat4(R, axis, angle)`.
pub fn axis_angle_to_mat4(axis: Vec3, angle: f32) -> Mat4 {
    copy_m4_m3(axis_angle_to_mat3(axis, angle))
}
/// Original: `mat3_normalized_to_axis_angle` / `mat3_to_axis_angle`.
pub fn mat3_normalized_to_axis_angle(m: Mat3) -> (Vec3, f32) {
    quat_to_axis_angle(mat3_normalized_to_quat(m))
}
pub fn mat3_to_axis_angle(m: Mat3) -> (Vec3, f32) {
    quat_to_axis_angle(mat3_to_quat(m))
}
/// Original: `mat4_normalized_to_axis_angle` / `mat4_to_axis_angle`.
pub fn mat4_normalized_to_axis_angle(m: Mat4) -> (Vec3, f32) {
    quat_to_axis_angle(mat4_normalized_to_quat(m))
}
pub fn mat4_to_axis_angle(m: Mat4) -> (Vec3, f32) {
    quat_to_axis_angle(mat4_to_quat(m))
}
/// Original: `axis_angle_to_mat3_single(R, axis, angle)` (axis = b'X'..b'Z').
pub fn axis_angle_to_mat3_single(axis: u8, angle: f32) -> Mat3 {
    let (si, co) = angle.sin_cos();
    match axis {
        b'X' => [[1.0, 0.0, 0.0], [0.0, co, si], [0.0, -si, co]],
        b'Y' => [[co, 0.0, -si], [0.0, 1.0, 0.0], [si, 0.0, co]],
        b'Z' => [[co, si, 0.0], [-si, co, 0.0], [0.0, 0.0, 1.0]],
        _ => panic!("axis_angle_to_mat3_single: axis must be X, Y or Z"),
    }
}
/// Original: `axis_angle_to_mat4_single(R, axis, angle)`.
pub fn axis_angle_to_mat4_single(axis: u8, angle: f32) -> Mat4 {
    copy_m4_m3(axis_angle_to_mat3_single(axis, angle))
}
/// Original: `angle_to_mat2(R, angle)`.
pub fn angle_to_mat2(angle: f32) -> [[f32; 2]; 2] {
    let (si, co) = angle.sin_cos();
    [[co, si], [-si, co]]
}
/// Original: `axis_angle_to_quat_single(q, axis, angle)`.
pub fn axis_angle_to_quat_single(axis: u8, angle: f32) -> Quat {
    assert!((b'X'..=b'Z').contains(&axis));
    let (si, co) = (0.5 * angle).sin_cos();
    let mut q = [co, 0.0, 0.0, 0.0];
    q[(axis - b'X') as usize + 1] = si;
    q
}

/* Exponential map. */
/// Original: `quat_normalized_to_expmap(expmap, q)`.
pub fn quat_normalized_to_expmap(q: Quat) -> Vec3 {
    let (axis, angle) = quat_to_axis_angle(q);
    [axis[0] * angle, axis[1] * angle, axis[2] * angle]
}
/// Original: `quat_to_expmap(expmap, q)`.
pub fn quat_to_expmap(q: Quat) -> Vec3 {
    quat_normalized_to_expmap(normalize_qt(q).0)
}
/// Original: `expmap_to_quat(r, expmap)`.
pub fn expmap_to_quat(expmap: Vec3) -> Quat {
    let (axis, angle) = normalize3(expmap);
    if angle != 0.0 {
        axis_angle_normalized_to_quat(axis, angle_wrap_rad(angle))
    } else {
        unit_qt()
    }
}

/* ------------------------------------------------------------------ */
/* XYZ Eulers.                                                         */

/// Original: `eul_to_mat3(mat, eul)` — R = Rz(z) * Ry(y) * Rx(x).
pub fn eul_to_mat3(eul: Euler) -> Mat3 {
    let (si, ci) = eul[0].sin_cos();
    let (sj, cj) = eul[1].sin_cos();
    let (sh, ch) = eul[2].sin_cos();
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    [
        [cj * ch, cj * sh, -sj],
        [sj * sc - cs, sj * ss + cc, cj * si],
        [sj * cc + ss, sj * cs - sc, cj * ci],
    ]
}
/// Original: `eul_to_mat4(mat, eul)`.
pub fn eul_to_mat4(eul: Euler) -> Mat4 {
    copy_m4_m3(eul_to_mat3(eul))
}
/// Original: `mat3_normalized_to_eul2(mat, eul1, eul2)` (static) — both solutions.
fn mat3_normalized_to_eul2(m: Mat3) -> (Euler, Euler) {
    let cy = m[0][0].hypot(m[0][1]);
    if cy > 16.0 * f32::EPSILON {
        (
            [m[1][2].atan2(m[2][2]), (-m[0][2]).atan2(cy), m[0][1].atan2(m[0][0])],
            [
                (-m[1][2]).atan2(-m[2][2]),
                (-m[0][2]).atan2(-cy),
                (-m[0][1]).atan2(-m[0][0]),
            ],
        )
    } else {
        let eul = [(-m[2][1]).atan2(m[1][1]), (-m[0][2]).atan2(cy), 0.0];
        (eul, eul)
    }
}
fn pick_smaller_eul(eul1: Euler, eul2: Euler) -> Euler {
    let sum = |e: Euler| e[0].abs() + e[1].abs() + e[2].abs();
    if sum(eul1) > sum(eul2) {
        eul2
    } else {
        eul1
    }
}
/// Original: `mat3_normalized_to_eul(eul, mat)`.
pub fn mat3_normalized_to_eul(m: Mat3) -> Euler {
    let (e1, e2) = mat3_normalized_to_eul2(m);
    pick_smaller_eul(e1, e2)
}
/// Original: `mat3_to_eul(eul, mat)`.
pub fn mat3_to_eul(m: Mat3) -> Euler {
    mat3_normalized_to_eul(normalize_m3(m))
}
/// Original: `mat4_normalized_to_eul(eul, m)` / `mat4_to_eul(eul, mat)`.
pub fn mat4_normalized_to_eul(m: Mat4) -> Euler {
    mat3_normalized_to_eul(copy_m3_m4(m))
}
pub fn mat4_to_eul(m: Mat4) -> Euler {
    mat3_to_eul(copy_m3_m4(m))
}
/// Original: `quat_to_eul(eul, quat)`.
pub fn quat_to_eul(q: Quat) -> Euler {
    mat3_normalized_to_eul(quat_to_mat3(q))
}
/// Original: `eul_to_quat(quat, eul)`.
pub fn eul_to_quat(eul: Euler) -> Quat {
    let (si, ci) = (0.5 * eul[0]).sin_cos();
    let (sj, cj) = (0.5 * eul[1]).sin_cos();
    let (sh, ch) = (0.5 * eul[2]).sin_cos();
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    [
        cj * cc + sj * ss,
        cj * sc - sj * cs,
        cj * ss + sj * cc,
        cj * cs - sj * sc,
    ]
}
/// Original: `rotate_eul(beul, axis, angle)` — compose with a single-axis rotation.
pub fn rotate_eul(beul: Euler, axis: u8, angle: f32) -> Euler {
    assert!((b'X'..=b'Z').contains(&axis));
    let mut eul = [0.0; 3];
    eul[(axis - b'X') as usize] = angle;
    mat3_to_eul(mul_m3_m3(eul_to_mat3(beul), eul_to_mat3(eul)))
}
/// Original: `compatible_eul(eul, oldrot)` — representative closest to `oldrot`.
pub fn compatible_eul(mut eul: Euler, oldrot: Euler) -> Euler {
    let two_pi = 2.0 * PI;
    let mut deul = [0.0; 3];
    for i in 0..3 {
        deul[i] = eul[i] - oldrot[i];
        if deul[i] > PI {
            eul[i] -= ((deul[i] / two_pi) + 0.5).floor() * two_pi;
        } else if deul[i] < -PI {
            eul[i] += ((-deul[i] / two_pi) + 0.5).floor() * two_pi;
        }
        deul[i] = eul[i] - oldrot[i];
    }
    for i in 0..3 {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        if deul[i].abs() > PI && deul[j].abs() < PI / 2.0 && deul[k].abs() < PI / 2.0 {
            eul[i] += if deul[i] > 0.0 { -two_pi } else { two_pi };
        }
    }
    eul
}
fn pick_compatible_eul(eul1: Euler, eul2: Euler, oldrot: Euler) -> Euler {
    let eul1 = compatible_eul(eul1, oldrot);
    let eul2 = compatible_eul(eul2, oldrot);
    let dist = |e: Euler| (0..3).map(|i| (e[i] - oldrot[i]).abs()).sum::<f32>();
    if dist(eul1) > dist(eul2) {
        eul2
    } else {
        eul1
    }
}
/// Original: `mat3_normalized_to_compatible_eul` / `mat3_to_compatible_eul`.
pub fn mat3_normalized_to_compatible_eul(oldrot: Euler, m: Mat3) -> Euler {
    let (e1, e2) = mat3_normalized_to_eul2(m);
    pick_compatible_eul(e1, e2, oldrot)
}
pub fn mat3_to_compatible_eul(oldrot: Euler, m: Mat3) -> Euler {
    mat3_normalized_to_compatible_eul(oldrot, normalize_m3(m))
}
/// Original: `quat_to_compatible_eul(eul, oldrot, quat)`.
pub fn quat_to_compatible_eul(oldrot: Euler, q: Quat) -> Euler {
    mat3_normalized_to_compatible_eul(oldrot, quat_to_mat3(q))
}

/* ------------------------------------------------------------------ */
/* Arbitrary-order Eulers (Shoemake's method, as upstream).            */

/// Original: `eulO_to_quat(q, e, order)`.
pub fn eulo_to_quat(e: Euler, order: EulerOrder) -> Quat {
    let ([i, j, k], parity) = order.info();
    let (si, ci) = (0.5 * e[i] as f64).sin_cos();
    let tj = if parity { -0.5 } else { 0.5 } * e[j] as f64;
    let (sj, cj) = tj.sin_cos();
    let (sh, ch) = (0.5 * e[k] as f64).sin_cos();
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    let mut a = [0.0f64; 3];
    a[i] = cj * sc - sj * cs;
    a[j] = cj * ss + sj * cc;
    a[k] = cj * cs - sj * sc;
    let mut q = [(cj * cc + sj * ss) as f32, a[0] as f32, a[1] as f32, a[2] as f32];
    if parity {
        q[j + 1] = -q[j + 1];
    }
    q
}
/// Original: `eulO_to_mat3(M, e, order)`.
pub fn eulo_to_mat3(e: Euler, order: EulerOrder) -> Mat3 {
    let ([i, j, k], parity) = order.info();
    let sign = if parity { -1.0 } else { 1.0 };
    let (si, ci) = (sign * e[i]).sin_cos();
    let (sj, cj) = (sign * e[j]).sin_cos();
    let (sh, ch) = (sign * e[k]).sin_cos();
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    let mut m = [[0.0; 3]; 3];
    m[i][i] = cj * ch;
    m[j][i] = sj * sc - cs;
    m[k][i] = sj * cc + ss;
    m[i][j] = cj * sh;
    m[j][j] = sj * ss + cc;
    m[k][j] = sj * cs - sc;
    m[i][k] = -sj;
    m[j][k] = cj * si;
    m[k][k] = cj * ci;
    m
}
/// Original: `mat3_normalized_to_eulo2` (static) — both solutions.
fn mat3_normalized_to_eulo2(m: Mat3, order: EulerOrder) -> (Euler, Euler) {
    let ([i, j, k], parity) = order.info();
    let cy = m[i][i].hypot(m[i][j]);
    let (mut eul1, mut eul2);
    if cy > 16.0 * f32::EPSILON {
        eul1 = [0.0; 3];
        eul2 = [0.0; 3];
        eul1[i] = m[j][k].atan2(m[k][k]);
        eul1[j] = (-m[i][k]).atan2(cy);
        eul1[k] = m[i][j].atan2(m[i][i]);
        eul2[i] = (-m[j][k]).atan2(-m[k][k]);
        eul2[j] = (-m[i][k]).atan2(-cy);
        eul2[k] = (-m[i][j]).atan2(-m[i][i]);
    } else {
        eul1 = [0.0; 3];
        eul1[i] = (-m[k][j]).atan2(m[j][j]);
        eul1[j] = (-m[i][k]).atan2(cy);
        eul1[k] = 0.0;
        eul2 = eul1;
    }
    if parity {
        for v in eul1.iter_mut().chain(eul2.iter_mut()) {
            *v = -*v;
        }
    }
    (eul1, eul2)
}
/// Original: `eulO_to_mat4(mat, e, order)`.
pub fn eulo_to_mat4(e: Euler, order: EulerOrder) -> Mat4 {
    copy_m4_m3(eulo_to_mat3(e, order))
}
/// Original: `mat3_normalized_to_eulO(eul, order, m)`.
pub fn mat3_normalized_to_eulo(m: Mat3, order: EulerOrder) -> Euler {
    let (e1, e2) = mat3_normalized_to_eulo2(m, order);
    pick_smaller_eul(e1, e2)
}
/// Original: `mat3_to_eulO(eul, order, m)`.
pub fn mat3_to_eulo(m: Mat3, order: EulerOrder) -> Euler {
    mat3_normalized_to_eulo(normalize_m3(m), order)
}
/// Original: `mat4_normalized_to_eulO` / `mat4_to_eulO`.
pub fn mat4_normalized_to_eulo(m: Mat4, order: EulerOrder) -> Euler {
    mat3_normalized_to_eulo(copy_m3_m4(m), order)
}
pub fn mat4_to_eulo(m: Mat4, order: EulerOrder) -> Euler {
    mat3_normalized_to_eulo(normalize_m3(copy_m3_m4(m)), order)
}
/// Original: `quat_to_eulO(e, order, q)`.
pub fn quat_to_eulo(q: Quat, order: EulerOrder) -> Euler {
    mat3_normalized_to_eulo(quat_to_mat3(q), order)
}
/// Original: `mat3_normalized_to_compatible_eulO` / `mat3_to_compatible_eulO`.
pub fn mat3_normalized_to_compatible_eulo(oldrot: Euler, order: EulerOrder, m: Mat3) -> Euler {
    let (e1, e2) = mat3_normalized_to_eulo2(m, order);
    pick_compatible_eul(e1, e2, oldrot)
}
pub fn mat3_to_compatible_eulo(oldrot: Euler, order: EulerOrder, m: Mat3) -> Euler {
    mat3_normalized_to_compatible_eulo(oldrot, order, normalize_m3(m))
}
/// Original: `mat4_normalized_to_compatible_eulO` / `mat4_to_compatible_eulO`.
pub fn mat4_normalized_to_compatible_eulo(oldrot: Euler, order: EulerOrder, m: Mat4) -> Euler {
    mat3_normalized_to_compatible_eulo(oldrot, order, copy_m3_m4(m))
}
pub fn mat4_to_compatible_eulo(oldrot: Euler, order: EulerOrder, m: Mat4) -> Euler {
    mat3_normalized_to_compatible_eulo(oldrot, order, normalize_m3(copy_m3_m4(m)))
}
/// Original: `quat_to_compatible_eulO(eul, oldrot, order, quat)`.
pub fn quat_to_compatible_eulo(oldrot: Euler, order: EulerOrder, q: Quat) -> Euler {
    mat3_normalized_to_compatible_eulo(oldrot, order, quat_to_mat3(q))
}
/// Original: `rotate_eulO(beul, order, axis, angle)`.
pub fn rotate_eulo(beul: Euler, order: EulerOrder, axis: u8, angle: f32) -> Euler {
    assert!((b'X'..=b'Z').contains(&axis));
    let mut eul = [0.0; 3];
    eul[(axis - b'X') as usize] = angle;
    mat3_to_eulo(
        mul_m3_m3(eulo_to_mat3(beul, order), eulo_to_mat3(eul, order)),
        order,
    )
}
/// Original: `eulO_to_gimbal_axis(gmat, eul, order)`.
pub fn eulo_to_gimbal_axis(eul: Euler, order: EulerOrder) -> Mat3 {
    let ([i, j, k], _) = order.info();
    let mut gmat = [[0.0; 3]; 3];
    gmat[i] = eulo_to_mat3(eul, order)[i];
    let mut teul = eul;
    teul[i] = 0.0;
    gmat[j] = eulo_to_mat3(teul, order)[j];
    gmat[k][k] = 1.0;
    gmat
}
/// Original: `add_eul_euleul(r_eul, a, b, order)`.
pub fn add_eul_euleul(a: Euler, b: Euler, order: EulerOrder) -> Euler {
    let q = mul_qt_qtqt(eulo_to_quat(b, order), eulo_to_quat(a, order));
    quat_to_eulo(q, order)
}
/// Original: `sub_eul_euleul(r_eul, a, b, order)`.
pub fn sub_eul_euleul(a: Euler, b: Euler, order: EulerOrder) -> Euler {
    let q = mul_qt_qtqt(
        invert_qt_normalized(eulo_to_quat(b, order)),
        eulo_to_quat(a, order),
    );
    quat_to_eulo(q, order)
}

/* ------------------------------------------------------------------ */
/* Dual quaternions.                                                   */

/// Dual quaternion with optional scale matrix, original: `DualQuat`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DualQuat {
    pub quat: Quat,
    pub trans: Quat,
    pub scale: Mat4,
    pub scale_weight: f32,
}

impl Default for DualQuat {
    fn default() -> Self {
        Self {
            quat: unit_qt(),
            trans: [0.0; 4],
            scale: unit_m4(),
            scale_weight: 0.0,
        }
    }
}

fn orthogonalize_m4(mut m: Mat4, axis: usize) -> Mat4 {
    // Keep `axis` direction, rebuild the other two orthonormal (upstream
    // orthogonalize_m4, axis 1 path generalized cyclically).
    let a = normalize3([m[axis][0], m[axis][1], m[axis][2]]).0;
    let next = (axis + 1) % 3;
    let prev = (axis + 2) % 3;
    let cand = [m[next][0], m[next][1], m[next][2]];
    let mut third = cross3(a, cand);
    if len3(third) < 1e-6 {
        third = cross3(a, ortho3(a));
    }
    third = normalize3(third).0;
    let second = cross3(third, a);
    let (next_v, prev_v) = (second, third);
    m[axis][..3].copy_from_slice(&a);
    m[next][..3].copy_from_slice(&next_v);
    m[prev][..3].copy_from_slice(&prev_v);
    m
}

/// Original: `mat4_to_dquat(dq, basemat, mat)`.
pub fn mat4_to_dquat(basemat: Mat4, mat: Mat4) -> DualQuat {
    let mut dq = DualQuat::default();
    let base_rs = mul_m4_m4(mat, basemat);
    let scale = [
        len3([base_rs[0][0], base_rs[0][1], base_rs[0][2]]),
        len3([base_rs[1][0], base_rs[1][1], base_rs[1][2]]),
        len3([base_rs[2][0], base_rs[2][1], base_rs[2][2]]),
    ];
    let dscale = [scale[0] - 1.0, scale[1] - 1.0, scale[2] - 1.0];
    let mat3 = copy_m3_m4(mat);
    let orthonormal = {
        let cols = [mat3[0], mat3[1], mat3[2]];
        (0..3).all(|i| (len3(cols[i]) - 1.0).abs() < 1e-5)
            && dot3(cols[0], cols[1]).abs() < 1e-5
            && dot3(cols[1], cols[2]).abs() < 1e-5
            && dot3(cols[2], cols[0]).abs() < 1e-5
    };
    let det4 = determinant_m3(copy_m3_m4(mat));
    let r_mat: Mat4;
    if !orthonormal || det4 < 0.0 || dot3(dscale, dscale) > 1e-8 {
        let tmp = orthogonalize_m4(base_rs, 1);
        let base_quat = mat4_to_quat(tmp);
        let mut base_r = quat_to_mat4(base_quat);
        base_r[3] = base_rs[3];
        let base_inv = invert_m4(basemat);
        r_mat = mul_m4_m4(base_r, base_inv);
        let base_r_inv = invert_m4(base_r);
        let s = mul_m4_m4(base_r_inv, base_rs);
        dq.scale = mul_m4_m4(mul_m4_m4(basemat, s), base_inv);
        dq.scale_weight = 1.0;
    } else {
        r_mat = mat;
        dq.scale_weight = 0.0;
    }
    dq.quat = mat4_to_quat(r_mat);
    let t = [r_mat[3][0], r_mat[3][1], r_mat[3][2]];
    let q = dq.quat;
    dq.trans = [
        -0.5 * (t[0] * q[1] + t[1] * q[2] + t[2] * q[3]),
        0.5 * (t[0] * q[0] + t[1] * q[3] - t[2] * q[2]),
        0.5 * (-t[0] * q[3] + t[1] * q[0] + t[2] * q[1]),
        0.5 * (t[0] * q[2] - t[1] * q[1] + t[2] * q[0]),
    ];
    dq
}
/// Original: `dquat_to_mat4(R, dq)`.
pub fn dquat_to_mat4(dq: &DualQuat) -> Mat4 {
    let (q0, len) = normalize_qt(dq.quat);
    let inv_len = if len != 0.0 { 1.0 / len } else { 0.0 };
    let mut r = quat_to_mat4(q0);
    let t = dq.trans;
    r[3][0] = 2.0 * (-t[0] * q0[1] + t[1] * q0[0] - t[2] * q0[3] + t[3] * q0[2]) * inv_len;
    r[3][1] = 2.0 * (-t[0] * q0[2] + t[1] * q0[3] + t[2] * q0[0] - t[3] * q0[1]) * inv_len;
    r[3][2] = 2.0 * (-t[0] * q0[3] - t[1] * q0[2] + t[2] * q0[1] + t[3] * q0[0]) * inv_len;
    if dq.scale_weight != 0.0 {
        r = mul_m4_m4(r, dq.scale);
    }
    r
}
/// Original: `add_weighted_dq_dq(dq_sum, dq, weight)`.
pub fn add_weighted_dq_dq(dq_sum: &mut DualQuat, dq: &DualQuat, mut weight: f32) {
    let flipped = dot_qtqt(dq.quat, dq_sum.quat) < 0.0;
    if flipped {
        weight = -weight;
    }
    for i in 0..4 {
        dq_sum.quat[i] += weight * dq.quat[i];
        dq_sum.trans[i] += weight * dq.trans[i];
    }
    if dq.scale_weight != 0.0 {
        let w = if flipped { -weight } else { weight };
        for c in 0..4 {
            for r in 0..4 {
                dq_sum.scale[c][r] += w * dq.scale[c][r];
            }
        }
        dq_sum.scale_weight += w;
    }
}
/// Original: `add_weighted_dq_dq_pivot(dq_sum, dq, pivot, weight, compute_scale_matrix)`.
pub fn add_weighted_dq_dq_pivot(
    dq_sum: &mut DualQuat,
    dq: &DualQuat,
    pivot: Vec3,
    weight: f32,
    compute_scale_matrix: bool,
) {
    if dq.scale_weight != 0.0 {
        let mut mdq = *dq;
        let dst_full = mul_m4_v3(mdq.scale, pivot);
        let dst = [
            dst_full[0] - pivot[0],
            dst_full[1] - pivot[1],
            dst_full[2] - pivot[2],
        ];
        mdq.trans[0] -= 0.5 * (mdq.quat[1] * dst[0] + mdq.quat[2] * dst[1] + mdq.quat[3] * dst[2]);
        mdq.trans[1] += 0.5 * (mdq.quat[0] * dst[0] + mdq.quat[2] * dst[2] - mdq.quat[3] * dst[1]);
        mdq.trans[2] += 0.5 * (mdq.quat[0] * dst[1] + mdq.quat[3] * dst[0] - mdq.quat[1] * dst[2]);
        mdq.trans[3] += 0.5 * (mdq.quat[0] * dst[2] + mdq.quat[1] * dst[1] - mdq.quat[2] * dst[0]);
        if compute_scale_matrix {
            for i in 0..3 {
                mdq.scale[3][i] -= dst[i];
            }
        } else {
            mdq.scale_weight = 0.0;
        }
        add_weighted_dq_dq(dq_sum, &mdq, weight);
    } else {
        add_weighted_dq_dq(dq_sum, dq, weight);
    }
}
/// Original: `normalize_dq(dq, totweight)`.
pub fn normalize_dq(dq: &mut DualQuat, totweight: f32) {
    let scale = 1.0 / totweight;
    dq.quat = mul_qt_fl(dq.quat, scale);
    dq.trans = mul_qt_fl(dq.trans, scale);
    if dq.scale_weight != 0.0 {
        let addweight = totweight - dq.scale_weight;
        if addweight != 0.0 {
            for i in 0..4 {
                dq.scale[i][i] += addweight;
            }
        }
        for c in 0..4 {
            for r in 0..4 {
                dq.scale[c][r] *= scale;
            }
        }
        dq.scale_weight = 1.0;
    }
}
/// Original: `mul_v3m3_dq(r, R, dq)` — transform point; also returns the
/// correction matrix R when requested via the second return value.
pub fn mul_v3m3_dq(r_in: Vec3, dq: &DualQuat) -> (Vec3, Mat3) {
    let (w, x, y, z) = (dq.quat[0], dq.quat[1], dq.quat[2], dq.quat[3]);
    let (t0, t1, t2, t3) = (dq.trans[0], dq.trans[1], dq.trans[2], dq.trans[3]);
    let m: Mat3 = [
        [
            w * w + x * x - y * y - z * z,
            2.0 * (x * y + w * z),
            2.0 * (x * z - w * y),
        ],
        [
            2.0 * (x * y - w * z),
            w * w + y * y - x * x - z * z,
            2.0 * (y * z + w * x),
        ],
        [
            2.0 * (x * z + w * y),
            2.0 * (y * z - w * x),
            w * w + z * z - x * x - y * y,
        ],
    ];
    let len2 = dot_qtqt(dq.quat, dq.quat);
    let inv_len2 = if len2 > 0.0 { 1.0 / len2 } else { 0.0 };
    let t = [
        2.0 * (-t0 * x + w * t1 - t2 * z + y * t3),
        2.0 * (-t0 * y + t1 * z - x * t3 + w * t2),
        2.0 * (-t0 * z + x * t2 + w * t3 - t1 * y),
    ];
    let mut r = r_in;
    if dq.scale_weight != 0.0 {
        r = mul_m4_v3(dq.scale, r);
    }
    r = mul_m3_v3(m, r);
    r = [
        (r[0] + t[0]) * inv_len2,
        (r[1] + t[1]) * inv_len2,
        (r[2] + t[2]) * inv_len2,
    ];
    let mut corr = if dq.scale_weight != 0.0 {
        mul_m3_m3(m, copy_m3_m4(dq.scale))
    } else {
        m
    };
    for c in 0..3 {
        for row in 0..3 {
            corr[c][row] *= inv_len2;
        }
    }
    (r, corr)
}
/// Original: `copy_dq_dq(r, dq)`.
pub fn copy_dq_dq(dq: &DualQuat) -> DualQuat {
    *dq
}

/* Track-axis helpers. */
/// Original: `quat_apply_track(quat, axis, upflag)`.
pub fn quat_apply_track(quat: Quat, axis_in: i16, upflag: i16) -> Quat {
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let quat_track: [Quat; 6] = [
        [s, 0.0, -s, 0.0],
        [0.5, 0.5, 0.5, 0.5],
        [s, 0.0, 0.0, s],
        [s, 0.0, s, 0.0],
        [0.5, -0.5, -0.5, 0.5],
        [0.0, s, s, 0.0],
    ];
    assert!((0..=5).contains(&axis_in) && (0..=2).contains(&upflag));
    let mut quat = mul_qt_qtqt(quat, quat_track[axis_in as usize]);
    let axis = if axis_in > 2 { axis_in - 3 } else { axis_in };
    if upflag != (2 - axis) >> 1 {
        let mut q = [s, 0.0, 0.0, 0.0];
        q[axis as usize + 1] = if axis == 1 { s } else { -s };
        quat = mul_qt_qtqt(quat, q);
    }
    quat
}
/// Original: `vec_apply_track(vec, axis)`.
pub fn vec_apply_track(vec: Vec3, axis: i16) -> Vec3 {
    assert!((0..=5).contains(&axis));
    match axis {
        0 | 3 => [vec[0], vec[2], -vec[1]],
        4 => [-vec[2], vec[1], vec[0]],
        5 => [-vec[0], -vec[1], vec[2]],
        _ => vec,
    }
}

/* Angle / focal utilities. */
/// Original: `focallength_to_fov(focal_length, sensor)`.
pub fn focallength_to_fov(focal_length: f32, sensor: f32) -> f32 {
    2.0 * ((sensor / 2.0) / focal_length).atan()
}
/// Original: `fov_to_focallength(hfov, sensor)`.
pub fn fov_to_focallength(hfov: f32, sensor: f32) -> f32 {
    (sensor / 2.0) / (hfov * 0.5).tan()
}
fn mod_inline(a: f32, b: f32) -> f32 {
    a - b * (a / b).floor()
}
/// Original: `angle_wrap_rad(angle)` — wrap to [-pi, pi).
pub fn angle_wrap_rad(angle: f32) -> f32 {
    mod_inline(angle + PI, 2.0 * PI) - PI
}
/// Original: `angle_wrap_deg(angle)` — wrap to [-180, 180).
pub fn angle_wrap_deg(angle: f32) -> f32 {
    mod_inline(angle + 180.0, 360.0) - 180.0
}
/// Original: `angle_compat_rad(angle, angle_compat)`.
pub fn angle_compat_rad(angle: f32, angle_compat: f32) -> f32 {
    angle_compat + angle_wrap_rad(angle - angle_compat)
}

/* Axis conversion (constructed from frames instead of upstream's tables;
   the resulting rotation is the unique one mapping src forward/up to dst). */
fn axis_vec(axis: i32) -> Vec3 {
    let mut v = [0.0; 3];
    v[(axis % 3) as usize] = if axis < 3 { 1.0 } else { -1.0 };
    v
}
/// Original: `mat3_from_axis_conversion(src_forward, src_up, dst_forward, dst_up, r_mat)`
/// — axes coded 0..2 = +X/+Y/+Z, 3..5 = -X/-Y/-Z. Returns (matrix, changed).
pub fn mat3_from_axis_conversion(
    src_forward: i32,
    src_up: i32,
    dst_forward: i32,
    dst_up: i32,
) -> (Mat3, bool) {
    if src_forward == dst_forward && src_up == dst_up {
        return (unit_m3(), false);
    }
    if src_forward % 3 == src_up % 3 || dst_forward % 3 == dst_up % 3 {
        return (unit_m3(), false);
    }
    let frame = |forward: i32, up: i32| -> Mat3 {
        let f = axis_vec(forward);
        let u = axis_vec(up);
        let third = cross3(f, u);
        // Columns are the frame axes expressed in world coordinates; the
        // third column completes a right-handed frame.
        let mut m = [[0.0; 3]; 3];
        // Place f, u, third by their dominant axis slots is wrong in general;
        // instead build the basis matrix directly: basis vectors are f and u
        // plus their cross product, in (forward, up, third) order.
        m[0] = f;
        m[1] = u;
        m[2] = third;
        m
    };
    let src = frame(src_forward, src_up);
    let dst = frame(dst_forward, dst_up);
    // R maps src-frame coordinates to dst-frame coordinates; both frames are
    // orthonormal, so inverse = transpose.
    let src_t: Mat3 = [
        [src[0][0], src[1][0], src[2][0]],
        [src[0][1], src[1][1], src[2][1]],
        [src[0][2], src[1][2], src[2][2]],
    ];
    (mul_m3_m3(dst, src_t), true)
}
/// Original: `mat3_from_axis_conversion_single(src_axis, dst_axis, r_mat)`.
pub fn mat3_from_axis_conversion_single(src_axis: i32, dst_axis: i32) -> (Mat3, bool) {
    if src_axis == dst_axis {
        return (unit_m3(), false);
    }
    let src_next = (src_axis + 1) % 3;
    let mut dst_next = (dst_axis + 1) % 3;
    if (src_axis < 3) != (dst_axis < 3) {
        dst_next += 3;
    }
    mat3_from_axis_conversion(src_axis, src_next, dst_axis, dst_next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }
    fn quat_approx(a: Quat, b: Quat) -> bool {
        (0..4).all(|i| approx(a[i], b[i])) || (0..4).all(|i| approx(a[i], -b[i]))
    }

    #[test]
    fn quat_mat_roundtrip() {
        let q = axis_angle_to_quat(normalize3([1.0, 2.0, 3.0]).0, 1.1);
        assert!(quat_approx(mat3_to_quat(quat_to_mat3(q)), q));
        let v = [0.3, -0.7, 1.2];
        let via_q = mul_qt_v3(q, v);
        let via_m = mul_m3_v3(quat_to_mat3(q), v);
        for i in 0..3 {
            assert!(approx(via_q[i], via_m[i]));
        }
        assert!(quat_approx(mul_qt_qtqt(q, invert_qt(q)), unit_qt()));
    }

    #[test]
    fn euler_roundtrips_all_orders() {
        let eul = [0.4, -0.3, 0.9];
        for order in [
            EulerOrder::Xyz,
            EulerOrder::Xzy,
            EulerOrder::Yxz,
            EulerOrder::Yzx,
            EulerOrder::Zxy,
            EulerOrder::Zyx,
        ] {
            let m = eulo_to_mat3(eul, order);
            let back = eulo_to_mat3(mat3_to_eulo(m, order), order);
            for c in 0..3 {
                for r in 0..3 {
                    assert!(approx(m[c][r], back[c][r]), "{order:?}");
                }
            }
            assert!(quat_approx(eulo_to_quat(eul, order), mat3_to_quat(m)));
        }
        assert!(quat_approx(eul_to_quat(eul), eulo_to_quat(eul, EulerOrder::Xyz)));
    }

    #[test]
    fn slerp_and_angles() {
        let a = unit_qt();
        let b = axis_angle_to_quat_single(b'Z', PI / 2.0);
        let mid = interp_qt_qtqt(a, b, 0.5);
        assert!(approx(angle_qt(mid), PI / 4.0));
        assert!(approx(angle_qtqt(a, b), PI / 2.0));
        assert!(approx(angle_wrap_rad(3.0 * PI), -PI));
        let (sin, cos) = sin_cos_from_fraction(1, 4);
        assert!(approx(sin, 1.0) && approx(cos, 0.0));
    }

    #[test]
    fn dual_quat_translation() {
        let mut m = quat_to_mat4(axis_angle_to_quat_single(b'Y', 0.5));
        m[3] = [1.0, 2.0, 3.0, 1.0];
        let dq = mat4_to_dquat(unit_m4(), m);
        let back = dquat_to_mat4(&dq);
        for c in 0..4 {
            for r in 0..4 {
                assert!(approx(m[c][r], back[c][r]), "{c} {r}");
            }
        }
        let (p, _) = mul_v3m3_dq([0.0, 0.0, 0.0], &dq);
        assert!(approx(p[0], 1.0) && approx(p[1], 2.0) && approx(p[2], 3.0));
    }

    #[test]
    fn axis_conversion_maps_axes() {
        // src forward -Y (4), up +Z (2) -> dst forward +Z (2), up +Y (1).
        let (m, changed) = mat3_from_axis_conversion(4, 2, 2, 1);
        assert!(changed);
        let f = mul_m3_v3(m, axis_vec(4));
        let u = mul_m3_v3(m, axis_vec(2));
        assert_eq!(f, axis_vec(2));
        assert_eq!(u, axis_vec(1));
        assert!(approx(determinant_m3(m), 1.0));
    }
}

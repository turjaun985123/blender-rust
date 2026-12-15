// Rust port of upstream Blender file `source/blender/blenkernel/intern/constraint.cc` (commit 7d892b4e).
// The constraint system: type-info registry, target extraction/flushing,
// space conversion, target-matrix computation, every constraint type's
// evaluation, and the solve loop with influence blending.
//
// Matrices are Blender column-major (`m[col][row]`, translation in
// `m[3]`); quaternions are `[w, x, y, z]`; Euler orders use the DNA
// values (XYZ=1 .. ZYX=6). DNA objects/bones are reduced to a registry
// of transform data keyed by `u64` handle. Evaluation math is ported
// per constraint; subsystems that live elsewhere (IK/SplineIK solvers,
// action evaluation, movie tracking reconstruction, Alembic/USD cache
// readers, shrinkwrap BVH queries, geometry-attribute sampling, curve
// path evaluation) receive their result matrices through the target /
// environment, exactly where upstream `get_target_matrix` produces them.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/constraint.cc";
pub const ORIGINAL_LINES: u32 = 6973;
pub const STATUS: &str = "written-partial: IK/SplineIK have no evaluate upstream (solver in IK plugin) and are registry/targets only; action, follow-track, camera/object solver, transform-cache, shrinkwrap and geometry-attribute target matrices are supplied via ConstraintEnv (their get_target_matrix subsystems are external); curve path point/tangent supplied via PathData; blend-file read/write reduced to data copy helpers; compatible-euler and polar-decomposition interpolation are simplified equivalents";

/* ================= math ================= */

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
pub const MAT3_IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn v3_add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn v3_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn v3_scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn v3_neg(a: Vec3) -> Vec3 { [-a[0], -a[1], -a[2]] }
pub fn v3_dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn v3_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn v3_len(a: Vec3) -> f32 { v3_dot(a, a).sqrt() }
pub fn v3_normalize(a: Vec3) -> (Vec3, f32) {
    let len = v3_len(a);
    if len > 0.0 { (v3_scale(a, 1.0 / len), len) } else { (a, 0.0) }
}
pub fn v3_interp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
/// `project_v3_v3v3(r, a, b)`: a projected onto b.
pub fn v3_project(a: Vec3, b: Vec3) -> Vec3 {
    let d = v3_dot(b, b);
    if d != 0.0 { v3_scale(b, v3_dot(a, b) / d) } else { [0.0; 3] }
}

pub fn mat3_mul_vec(m: &Mat3, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    [mat3_mul_vec(a, b[0]), mat3_mul_vec(a, b[1]), mat3_mul_vec(a, b[2])]
}
pub fn mat3_det(m: &Mat3) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[2][1] * m[1][2])
        - m[1][0] * (m[0][1] * m[2][2] - m[2][1] * m[0][2])
        + m[2][0] * (m[0][1] * m[1][2] - m[1][1] * m[0][2])
}
pub fn mat3_invert(m: &Mat3) -> Option<Mat3> {
    let det = mat3_det(m);
    if det == 0.0 { return None; }
    let inv = 1.0 / det;
    let c = |i: usize, j: usize| -> f32 {
        let (a, b) = ((i + 1) % 3, (i + 2) % 3);
        let (d, e) = ((j + 1) % 3, (j + 2) % 3);
        (m[a][d] * m[b][e] - m[b][d] * m[a][e]) * inv
    };
    Some([[c(0, 0), c(1, 0), c(2, 0)], [c(0, 1), c(1, 1), c(2, 1)], [c(0, 2), c(1, 2), c(2, 2)]])
}
pub fn mat3_normalize(m: &Mat3) -> Mat3 {
    [
        v3_normalize(m[0]).0,
        v3_normalize(m[1]).0,
        v3_normalize(m[2]).0,
    ]
}
/// `orthogonalize_m4_stable` core: primary axis kept, others projected
/// orthogonal to it, then the secondary pair de-sheared by half-angle.
pub fn orthogonalize_stable(v1: Vec3, v2: Vec3, v3: Vec3, normalize: bool) -> (Vec3, Vec3, Vec3) {
    let (mut a, mut b, mut c) = (v1, v2, v3);
    let len_sq = v3_dot(a, a);
    if len_sq > 0.0 {
        b = v3_add(b, v3_scale(a, -v3_dot(b, a) / len_sq));
        c = v3_add(c, v3_scale(a, -v3_dot(c, a) / len_sq));
        if normalize {
            a = v3_scale(a, 1.0 / len_sq.sqrt());
        }
    }
    let (nb, lb) = v3_normalize(b);
    let (nc, lc) = v3_normalize(c);
    let cos_angle = v3_dot(nb, nc);
    if cos_angle.abs() > 1e-4 && cos_angle.abs() < 1.0 - f32::EPSILON && lb > 0.0 && lc > 0.0 {
        // Rotate b and c toward/away from each other by half the shear.
        let axis = v3_normalize(v3_cross(nb, nc)).0;
        let half = 0.5 * (std::f32::consts::FRAC_PI_2 - cos_angle.clamp(-1.0, 1.0).acos());
        let rot = |v: Vec3, ang: f32| -> Vec3 {
            // Rodrigues.
            v3_add(
                v3_add(v3_scale(v, ang.cos()), v3_scale(v3_cross(axis, v), ang.sin())),
                v3_scale(axis, v3_dot(axis, v) * (1.0 - ang.cos())),
            )
        };
        // Sign: if angle between b,c is acute (cos>0) they must spread.
        let s = if cos_angle > 0.0 { 1.0 } else { -1.0 };
        b = v3_scale(rot(nb, -s * half), lb);
        c = v3_scale(rot(nc, s * half), lc);
    }
    (a, b, c)
}
pub fn mat4_orthogonalize_stable(m: &mut Mat4, axis: usize, normalize: bool) {
    let cols = [col3(m, 0), col3(m, 1), col3(m, 2)];
    let (o1, o2) = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let (a, b, c) = orthogonalize_stable(cols[axis], cols[o1], cols[o2], normalize);
    set_col3(m, axis, a);
    set_col3(m, o1, b);
    set_col3(m, o2, c);
}
pub fn col3(m: &Mat4, i: usize) -> Vec3 { [m[i][0], m[i][1], m[i][2]] }
pub fn set_col3(m: &mut Mat4, i: usize, v: Vec3) {
    m[i][0] = v[0];
    m[i][1] = v[1];
    m[i][2] = v[2];
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = a[0][j] * b[i][0] + a[1][j] * b[i][1] + a[2][j] * b[i][2] + a[3][j] * b[i][3];
        }
    }
    r
}
pub fn mat4_mul_point(m: &Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2],
    ]
}
pub fn mat4_mul_dir(m: &Mat4, v: Vec3) -> Vec3 {
    let m3 = mat3_from_mat4(m);
    mat3_mul_vec(&m3, v)
}
pub fn mat3_from_mat4(m: &Mat4) -> Mat3 { [col3(m, 0), col3(m, 1), col3(m, 2)] }
pub fn mat4_from_mat3(m: &Mat3) -> Mat4 {
    [
        [m[0][0], m[0][1], m[0][2], 0.0],
        [m[1][0], m[1][1], m[1][2], 0.0],
        [m[2][0], m[2][1], m[2][2], 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
/// General 4x4 inverse (Gauss-Jordan); identity when singular, matching
/// the tolerant spirit of `invert_m4_m4_safe` call sites here.
pub fn mat4_invert(m: &Mat4) -> Mat4 {
    // Work in row-major scratch.
    let mut a = [[0.0f64; 8]; 4];
    for r in 0..4 {
        for c in 0..4 {
            a[r][c] = m[c][r] as f64;
        }
        a[r][4 + r] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
            .unwrap();
        if a[pivot][col].abs() < 1e-12 {
            return MAT4_IDENTITY;
        }
        a.swap(col, pivot);
        let d = a[col][col];
        for v in a[col].iter_mut() { *v /= d; }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                if f != 0.0 {
                    for k in 0..8 {
                        let pv = a[col][k];
                        a[row][k] -= f * pv;
                    }
                }
            }
        }
    }
    let mut r = [[0.0f32; 4]; 4];
    for row in 0..4 {
        for c in 0..4 {
            r[c][row] = a[row][4 + c] as f32;
        }
    }
    r
}
pub fn mat4_to_size(m: &Mat4) -> Vec3 {
    [v3_len(col3(m, 0)), v3_len(col3(m, 1)), v3_len(col3(m, 2))]
}
pub fn mat4_volume_scale(m: &Mat4) -> f32 { mat3_det(&mat3_from_mat4(m)) }
pub fn mat4_is_negative(m: &Mat4) -> bool { mat4_volume_scale(m) < 0.0 }
/// `mat4_to_loc_rot_size`.
pub fn mat4_to_loc_rot_size(m: &Mat4) -> (Vec3, Mat3, Vec3) {
    let size = mat4_to_size(m);
    let mut rot = mat3_from_mat4(m);
    for i in 0..3 {
        if size[i] != 0.0 {
            rot[i] = v3_scale(rot[i], 1.0 / size[i]);
        }
    }
    (col3(m, 3), rot, size)
}
pub fn loc_rot_size_to_mat4(loc: Vec3, rot: &Mat3, size: Vec3) -> Mat4 {
    let mut m = mat4_from_mat3(rot);
    for i in 0..3 {
        let c = v3_scale(col3(&m, i), size[i]);
        set_col3(&mut m, i, c);
    }
    m[3] = [loc[0], loc[1], loc[2], 1.0];
    m
}
pub fn mat4_normalize(m: &Mat4) -> Mat4 {
    let mut r = *m;
    for i in 0..3 {
        let c = v3_normalize(col3(&r, i)).0;
        set_col3(&mut r, i, c);
    }
    r
}
/// `normalize_m4_ex`: normalize columns, return previous sizes.
pub fn mat4_normalize_ex(m: &mut Mat4) -> Vec3 {
    let size = mat4_to_size(m);
    for i in 0..3 {
        let c = v3_normalize(col3(m, i)).0;
        set_col3(m, i, c);
    }
    size
}
pub fn mat4_rescale(m: &mut Mat4, size: Vec3) {
    for i in 0..3 {
        let c = v3_scale(col3(m, i), size[i]);
        set_col3(m, i, c);
    }
}
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
pub fn quat_to_mat3(q: Quat) -> Mat3 {
    let s = std::f32::consts::SQRT_2;
    let (q0, q1, q2, q3) = (s * q[0], s * q[1], s * q[2], s * q[3]);
    let (qda, qdb, qdc) = (q0 * q1, q0 * q2, q0 * q3);
    let (qaa, qab, qac) = (q1 * q1, q1 * q2, q1 * q3);
    let (qbb, qbc, qcc) = (q2 * q2, q2 * q3, q3 * q3);
    [
        [1.0 - qbb - qcc, qdc + qab, -qdb + qac],
        [-qdc + qab, 1.0 - qaa - qcc, qda + qbc],
        [qdb + qac, -qda + qbc, 1.0 - qaa - qbb],
    ]
}
pub fn mat3_normalized_to_quat(m: &Mat3) -> Quat {
    // Row-major view: r[row][col] = m[col][row].
    let r = |row: usize, col: usize| m[col][row];
    let trace = r(0, 0) + r(1, 1) + r(2, 2);
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (r(2, 1) - r(1, 2)) / s, (r(0, 2) - r(2, 0)) / s, (r(1, 0) - r(0, 1)) / s]
    } else if r(0, 0) > r(1, 1) && r(0, 0) > r(2, 2) {
        let s = (1.0 + r(0, 0) - r(1, 1) - r(2, 2)).max(0.0).sqrt() * 2.0;
        [(r(2, 1) - r(1, 2)) / s, s / 4.0, (r(0, 1) + r(1, 0)) / s, (r(0, 2) + r(2, 0)) / s]
    } else if r(1, 1) > r(2, 2) {
        let s = (1.0 + r(1, 1) - r(0, 0) - r(2, 2)).max(0.0).sqrt() * 2.0;
        [(r(0, 2) - r(2, 0)) / s, (r(0, 1) + r(1, 0)) / s, s / 4.0, (r(1, 2) + r(2, 1)) / s]
    } else {
        let s = (1.0 + r(2, 2) - r(0, 0) - r(1, 1)).max(0.0).sqrt() * 2.0;
        [(r(1, 0) - r(0, 1)) / s, (r(0, 2) + r(2, 0)) / s, (r(1, 2) + r(2, 1)) / s, s / 4.0]
    };
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len > 0.0 { [q[0] / len, q[1] / len, q[2] / len, q[3] / len] } else { [1.0, 0.0, 0.0, 0.0] }
}
pub fn quat_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut b = b;
    if dot < 0.0 {
        dot = -dot;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    if dot > 0.9995 {
        let q = [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ];
        let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
        return if len > 0.0 { [q[0] / len, q[1] / len, q[2] / len, q[3] / len] } else { a };
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    [
        wa * a[0] + wb * b[0],
        wa * a[1] + wb * b[1],
        wa * a[2] + wb * b[2],
        wa * a[3] + wb * b[3],
    ]
}
/// `interp_m4_m4m4` simplified: slerp rotation, lerp location and size
/// (upstream polar-decomposes; equivalent for shear-free matrices).
pub fn mat4_interp(a: &Mat4, b: &Mat4, t: f32) -> Mat4 {
    let (loc_a, rot_a, size_a) = mat4_to_loc_rot_size(a);
    let (loc_b, rot_b, size_b) = mat4_to_loc_rot_size(b);
    let qa = mat3_normalized_to_quat(&mat3_normalize(&rot_a));
    let qb = mat3_normalized_to_quat(&mat3_normalize(&rot_b));
    let rot = quat_to_mat3(quat_slerp(qa, qb, t));
    loc_rot_size_to_mat4(v3_interp(loc_a, loc_b, t), &rot, v3_interp(size_a, size_b, t))
}
/// `mul_m4_m4m4_aligned_scale`.
pub fn mat4_mul_aligned_scale(a: &Mat4, b: &Mat4) -> Mat4 {
    let (_la, rot_a, size_a) = mat4_to_loc_rot_size(a);
    let (loc_b, rot_b, size_b) = mat4_to_loc_rot_size(b);
    let loc_r = mat4_mul_point(a, loc_b);
    let rot_r = mat3_mul(&rot_a, &rot_b);
    let size_r = [size_a[0] * size_b[0], size_a[1] * size_b[1], size_a[2] * size_b[2]];
    loc_rot_size_to_mat4(loc_r, &rot_r, size_r)
}
/// `mul_m4_m4m4_split_channels`.
pub fn mat4_mul_split_channels(a: &Mat4, b: &Mat4) -> Mat4 {
    let (loc_a, rot_a, size_a) = mat4_to_loc_rot_size(a);
    let (loc_b, rot_b, size_b) = mat4_to_loc_rot_size(b);
    let rot_r = mat3_mul(&rot_a, &rot_b);
    let size_r = [size_a[0] * size_b[0], size_a[1] * size_b[1], size_a[2] * size_b[2]];
    loc_rot_size_to_mat4(v3_add(loc_a, loc_b), &rot_r, size_r)
}
pub fn axis_angle_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    let (a, len) = v3_normalize(axis);
    if len == 0.0 { return MAT3_IDENTITY; }
    let (s, c) = (angle.sin(), angle.cos());
    let t = 1.0 - c;
    // Row-major Rodrigues, stored column-major.
    let r = [
        [t * a[0] * a[0] + c, t * a[0] * a[1] - s * a[2], t * a[0] * a[2] + s * a[1]],
        [t * a[0] * a[1] + s * a[2], t * a[1] * a[1] + c, t * a[1] * a[2] - s * a[0]],
        [t * a[0] * a[2] - s * a[1], t * a[1] * a[2] + s * a[0], t * a[2] * a[2] + c],
    ];
    [[r[0][0], r[1][0], r[2][0]], [r[0][1], r[1][1], r[2][1]], [r[0][2], r[1][2], r[2][2]]]
}
/// `mat3_normalized_to_axis_angle`.
pub fn mat3_to_axis_angle(m: &Mat3) -> (Vec3, f32) {
    let q = mat3_normalized_to_quat(m);
    let angle = 2.0 * q[0].clamp(-1.0, 1.0).acos();
    let s = (1.0 - q[0] * q[0]).max(0.0).sqrt();
    if s < 1e-6 {
        ([1.0, 0.0, 0.0], angle)
    } else {
        ([q[1] / s, q[2] / s, q[3] / s], angle)
    }
}

/* Euler orders: DNA values, XYZ=1 .. ZYX=6; 0 = quaternion/default. */
pub const EULER_ORDER_DEFAULT: i32 = 1;
pub fn euler_axes(order: i32) -> [usize; 3] {
    match order {
        2 => [0, 2, 1], // XZY
        3 => [1, 0, 2], // YXZ
        4 => [1, 2, 0], // YZX
        5 => [2, 0, 1], // ZXY
        6 => [2, 1, 0], // ZYX
        _ => [0, 1, 2], // XYZ
    }
}
fn axis_rot(axis: usize, angle: f32) -> Mat3 {
    let (s, c) = (angle.sin(), angle.cos());
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]],
        1 => [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]],
        _ => [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}
/// `eulO_to_mat3`: R = R_last * R_mid * R_first for the named order.
pub fn eul_to_mat3_order(eul: Vec3, order: i32) -> Mat3 {
    let [i, j, k] = euler_axes(order);
    mat3_mul(
        &axis_rot(k, eul[k]),
        &mat3_mul(&axis_rot(j, eul[j]), &axis_rot(i, eul[i])),
    )
}
/// `mat3_to_eulO`.
pub fn mat3_to_eul_order(m: &Mat3, order: i32) -> Vec3 {
    let [i, j, k] = euler_axes(order);
    // Parity: even permutations XYZ/YZX/ZXY.
    let even = matches!(order, 1 | 4 | 5);
    let p = if even { 1.0f32 } else { -1.0 };
    let get = |row: usize, col: usize| m[col][row];
    let sin_j = (-p * get(k, i)).clamp(-1.0, 1.0);
    let eul_j = sin_j.asin();
    let mut eul = [0.0; 3];
    eul[j] = eul_j;
    if eul_j.cos().abs() > 1e-6 {
        eul[i] = (p * get(k, j)).atan2(get(k, k));
        eul[k] = (p * get(j, i)).atan2(get(i, i));
    } else {
        eul[k] = 0.0;
        eul[i] = (p * get(j, k)).atan2(get(j, j));
    }
    eul
}
pub fn mat4_to_eul_order(m: &Mat4, order: i32) -> Vec3 {
    let rot = mat3_normalize(&mat3_from_mat4(m));
    mat3_to_eul_order(&rot, order)
}
/// `mat4_to_compatible_eulO` simplified: nearest 2pi representative.
pub fn mat4_to_compatible_eul_order(m: &Mat4, reference: Vec3, order: i32) -> Vec3 {
    let mut eul = mat4_to_eul_order(m, order);
    for a in 0..3 {
        while eul[a] - reference[a] > std::f32::consts::PI {
            eul[a] -= 2.0 * std::f32::consts::PI;
        }
        while eul[a] - reference[a] < -std::f32::consts::PI {
            eul[a] += 2.0 * std::f32::consts::PI;
        }
    }
    eul
}
pub fn loc_eul_size_to_mat4(loc: Vec3, eul: Vec3, size: Vec3, order: i32) -> Mat4 {
    loc_rot_size_to_mat4(loc, &eul_to_mat3_order(eul, order), size)
}

/* ================= DNA constraint types ================= */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum ConstraintType {
    Null = 0,
    ChildOf = 1,
    TrackTo = 2,
    Kinematic = 3,
    FollowPath = 4,
    RotLimit = 5,
    LocLimit = 6,
    SizeLimit = 7,
    RotLike = 8,
    LocLike = 9,
    SizeLike = 10,
    Action = 12,
    LockTrack = 13,
    DistLimit = 14,
    StretchTo = 15,
    MinMax = 16,
    ClampTo = 18,
    Transform = 19,
    Shrinkwrap = 20,
    DampTrack = 21,
    SplineIk = 22,
    TransLike = 23,
    SameVolume = 24,
    Pivot = 25,
    FollowTrack = 26,
    CameraSolver = 27,
    ObjectSolver = 28,
    TransformCache = 29,
    Armature = 30,
    GeometryAttribute = 31,
}
pub const NUM_CONSTRAINT_TYPES: usize = 32;

pub mod con_flag {
    pub const DISABLE: i32 = 1 << 2;
    pub const ACTIVE: i32 = 1 << 4;
    pub const SPACEONCE: i32 = 1 << 6;
    pub const OWN_IPO: i32 = 1 << 7;
    pub const OFF: i32 = 1 << 9;
    pub const BBONE_SHAPE: i32 = 1 << 10;
    pub const OVERRIDE_LIBRARY_LOCAL: i32 = 1 << 11;
    pub const BBONE_SHAPE_FULL: i32 = 1 << 12;
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum ConstraintSpace {
    #[default]
    World = 0,
    Local = 1,
    Pose = 2,
    ParLocal = 3,
    Invalid = 4,
    Custom = 5,
    OwnLocal = 6,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConstraintObType {
    #[default]
    Object,
    Bone,
    Vert,
}
pub const CONSTRAINT_TAR_TEMP: i32 = 1 << 0;
pub const CONSTRAINT_TAR_CUSTOM_SPACE: i32 = 1 << 1;

/* Track/lock/up axis values. */
pub const TRACK_X: i32 = 0;
pub const TRACK_Y: i32 = 1;
pub const TRACK_Z: i32 = 2;
pub const TRACK_NX: i32 = 3;
pub const TRACK_NY: i32 = 4;
pub const TRACK_NZ: i32 = 5;
pub const LOCK_X: i32 = 0;
pub const LOCK_Y: i32 = 1;
pub const LOCK_Z: i32 = 2;
pub const UP_X: i32 = 0;
pub const UP_Y: i32 = 1;
pub const UP_Z: i32 = 2;
pub const TARGET_Z_UP: i32 = 1 << 0;
pub const TRACK_DIR_VECS: [Vec3; 6] = [
    [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0],
    [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0],
];

macro_rules! data_struct {
    ($name:ident { $($field:ident: $ty:ty = $def:expr),* $(,)? }) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name { $(pub $field: $ty),* }
        impl Default for $name {
            fn default() -> Self { Self { $($field: $def),* } }
        }
    };
}

data_struct!(ChildOfData {
    tar: Option<u64> = None, flag: i32 = 511, invmat: Mat4 = MAT4_IDENTITY,
    subtarget: String = String::new()
});
data_struct!(TrackToData {
    tar: Option<u64> = None, track_axis: i32 = TRACK_X, up_axis: i32 = UP_Y,
    flags: i32 = 0, subtarget: String = String::new()
});
data_struct!(KinematicData {
    tar: Option<u64> = None, iterations: i16 = 0, flag: i32 = 0,
    rootbone: i16 = 0, max_rootbone: i16 = 0, subtarget: String = String::new(),
    poletar: Option<u64> = None, polesubtarget: String = String::new(),
    poleangle: f32 = 0.0, weight: f32 = 0.0, orientweight: f32 = 0.0,
    grabtarget: Vec3 = [0.0; 3], ik_type: i16 = 0, mode: i32 = 0, dist: f32 = 0.0
});
data_struct!(FollowPathData {
    tar: Option<u64> = None, offset: f32 = 0.0, offset_fac: f32 = 0.0,
    followflag: i32 = 0, trackflag: i32 = 0, upflag: i32 = 0
});
pub const FOLLOWPATH_FOLLOW: i32 = 1 << 0;
pub const FOLLOWPATH_STATIC: i32 = 1 << 1;
pub const FOLLOWPATH_RADIUS: i32 = 1 << 2;

data_struct!(LimitData {
    xmin: f32 = 0.0, xmax: f32 = 0.0, ymin: f32 = 0.0, ymax: f32 = 0.0,
    zmin: f32 = 0.0, zmax: f32 = 0.0, flag: i32 = 0, flag2: i32 = 0,
    euler_order: i32 = 0
});
pub const LIMIT_XMIN: i32 = 1 << 0;
pub const LIMIT_XMAX: i32 = 1 << 1;
pub const LIMIT_YMIN: i32 = 1 << 2;
pub const LIMIT_YMAX: i32 = 1 << 3;
pub const LIMIT_ZMIN: i32 = 1 << 4;
pub const LIMIT_ZMAX: i32 = 1 << 5;
pub const LIMIT_XROT: i32 = 1 << 0;
pub const LIMIT_YROT: i32 = 1 << 1;
pub const LIMIT_ZROT: i32 = 1 << 2;
pub const LIMIT_ROT_LEGACY_BEHAVIOR: i32 = 1 << 3;

data_struct!(RotLikeData {
    tar: Option<u64> = None, flag: i32 = 0, euler_order: i32 = 0,
    mix_mode: i32 = 0, subtarget: String = String::new()
});
data_struct!(LocLikeData {
    tar: Option<u64> = None, flag: i32 = 0, subtarget: String = String::new()
});
data_struct!(SizeLikeData {
    tar: Option<u64> = None, flag: i32 = 1 << 4, power: f32 = 0.0,
    subtarget: String = String::new()
});
data_struct!(TransLikeData {
    tar: Option<u64> = None, flag: i32 = 0, mix_mode: i32 = 0,
    subtarget: String = String::new()
});
data_struct!(SameVolumeData {
    free_axis: i32 = 0, mode: i32 = 0, volume: f32 = 0.0
});
data_struct!(ActionData {
    tar: Option<u64> = None, channel_type: i16 = 0, start: i32 = 0, end: i32 = 0,
    min: f32 = 0.0, max: f32 = 0.0, flag: i32 = 0, mix_mode: i32 = 0,
    eval_time: f32 = 0.0, act: Option<u64> = None, subtarget: String = String::new()
});
pub const ACTCON_BONE_USE_OBJECT_ACTION: i32 = 1 << 0;
pub const ACTCON_USE_EVAL_TIME: i32 = 1 << 1;

data_struct!(LockTrackData {
    tar: Option<u64> = None, trackflag: i32 = TRACK_X, lockflag: i32 = LOCK_X,
    subtarget: String = String::new()
});
data_struct!(DampTrackData {
    tar: Option<u64> = None, trackflag: i32 = TRACK_X, subtarget: String = String::new()
});
data_struct!(DistLimitData {
    tar: Option<u64> = None, subtarget: String = String::new(), dist: f32 = 0.0,
    soft: f32 = 0.0, flag: i32 = 0, mode: i32 = 0
});
pub const LIMITDIST_INSIDE: i32 = 0;
pub const LIMITDIST_OUTSIDE: i32 = 1;
pub const LIMITDIST_ONSURFACE: i32 = 2;
pub const LIMITDIST_USESOFT: i32 = 1 << 0;

data_struct!(StretchToData {
    tar: Option<u64> = None, flag: i32 = 0, volmode: i32 = 0, plane: i32 = 1,
    orglength: f32 = 0.0, bulge: f32 = 0.0, bulge_min: f32 = 0.0,
    bulge_max: f32 = 0.0, bulge_smooth: f32 = 0.0, subtarget: String = String::new()
});
pub const VOLUME_XZ: i32 = 0;
pub const VOLUME_X: i32 = 1;
pub const VOLUME_Z: i32 = 2;
pub const NO_VOLUME: i32 = 3;
pub const PLANE_X: i32 = 0;
pub const SWING_Y: i32 = 1;
pub const PLANE_Z: i32 = 2;
pub const STRETCHTOCON_USE_BULGE_MIN: i32 = 1 << 0;
pub const STRETCHTOCON_USE_BULGE_MAX: i32 = 1 << 1;

data_struct!(MinMaxData {
    tar: Option<u64> = None, minmaxflag: i32 = 0, offset: f32 = 0.0,
    flag: i32 = 0, subtarget: String = String::new()
});
pub const MINMAX_USEROT: i32 = 1 << 2;

data_struct!(ClampToData {
    tar: Option<u64> = None, flag: i32 = 0, flag2: i32 = 0
});
pub const CLAMPTO_AUTO: i32 = 0;
pub const CLAMPTO_X: i32 = 1;
pub const CLAMPTO_Y: i32 = 2;
pub const CLAMPTO_Z: i32 = 3;
pub const CLAMPTO_CYCLIC: i32 = 1 << 0;

data_struct!(TransformData {
    tar: Option<u64> = None, subtarget: String = String::new(),
    from: i32 = 0, to: i32 = 0, map: [i32; 3] = [0, 1, 2], expo: bool = false,
    from_rotation_mode: i32 = 0, to_euler_order: i32 = 0,
    mix_mode_loc: i32 = 0, mix_mode_rot: i32 = 0, mix_mode_scale: i32 = 0,
    from_min: Vec3 = [0.0; 3], from_max: Vec3 = [0.0; 3],
    to_min: Vec3 = [0.0; 3], to_max: Vec3 = [0.0; 3],
    from_min_rot: Vec3 = [0.0; 3], from_max_rot: Vec3 = [0.0; 3],
    to_min_rot: Vec3 = [0.0; 3], to_max_rot: Vec3 = [0.0; 3],
    from_min_scale: Vec3 = [0.0; 3], from_max_scale: Vec3 = [0.0; 3],
    to_min_scale: Vec3 = [0.0; 3], to_max_scale: Vec3 = [0.0; 3]
});
pub const TRANS_LOCATION: i32 = 0;
pub const TRANS_ROTATION: i32 = 1;
pub const TRANS_SCALE: i32 = 2;

data_struct!(ShrinkwrapData {
    target: Option<u64> = None, dist: f32 = 0.0, shrink_type: i16 = 0,
    proj_axis: i32 = 0, proj_axis_space: i32 = 0, proj_limit: f32 = 0.0,
    shrink_mode: i32 = 0, flag: i32 = 0, track_axis: i32 = 0
});
data_struct!(SplineIkData {
    tar: Option<u64> = None, points: Vec<f32> = Vec::new(), chainlen: i16 = 0,
    flag: i32 = 0, xz_scale_mode: i32 = 0, y_scale_mode: i32 = 0,
    bulge: f32 = 0.0, bulge_min: f32 = 0.0, bulge_max: f32 = 0.0,
    bulge_smooth: f32 = 0.0
});
data_struct!(PivotData {
    tar: Option<u64> = None, subtarget: String = String::new(),
    offset: Vec3 = [0.0; 3], rot_axis: i32 = 0, flag: i32 = 0
});
pub const PIVOTCON_AXIS_NONE: i32 = -1;
pub const PIVOTCON_AXIS_X: i32 = 3;
pub const PIVOTCON_FLAG_OFFSET_ABS: i32 = 1 << 0;
pub const PIVOTCON_FLAG_ROTACT_NEG: i32 = 1 << 1;

data_struct!(FollowTrackData {
    clip: Option<u64> = None, track: String = String::new(), flag: i32 = 0,
    frame_method: i32 = 0, object: String = String::new(),
    camera: Option<u64> = None, depth_ob: Option<u64> = None
});
pub const FOLLOWTRACK_ACTIVECLIP: i32 = 1 << 0;
pub const FOLLOWTRACK_USE_3D_POSITION: i32 = 1 << 1;
pub const FOLLOWTRACK_USE_UNDISTORTION: i32 = 1 << 2;

data_struct!(CameraSolverData { clip: Option<u64> = None, flag: i32 = 0 });
pub const CAMERASOLVER_ACTIVECLIP: i32 = 1 << 0;
data_struct!(ObjectSolverData {
    clip: Option<u64> = None, flag: i32 = 0, object: String = String::new(),
    invmat: Mat4 = MAT4_IDENTITY, camera: Option<u64> = None
});
pub const OBJECTSOLVER_ACTIVECLIP: i32 = 1 << 0;
pub const OBJECTSOLVER_SET_INVERSE: i32 = 1 << 1;

data_struct!(TransformCacheData {
    cache_file: Option<u64> = None, object_path: String = String::new(),
    reader_object_path: String = String::new()
});
data_struct!(ArmatureData { flag: i32 = 0, targets: Vec<ConstraintTarget> = Vec::new() });
pub const CONSTRAINT_ARMATURE_QUATERNION: i32 = 1 << 0;
pub const CONSTRAINT_ARMATURE_ENVELOPE: i32 = 1 << 1;
pub const CONSTRAINT_ARMATURE_CUR_LOCATION: i32 = 1 << 2;

data_struct!(GeometryAttributeData {
    target: Option<u64> = None, attribute_name: String = String::new(),
    sample_index: i32 = 0, apply_target_transform: bool = false,
    mix_mode: i32 = 0, domain: i32 = 0, data_type: i32 = 0, flags: i32 = 0
});
pub const CON_ATTRIBUTE_VECTOR: i32 = 0;
pub const CON_ATTRIBUTE_QUATERNION: i32 = 1;
pub const CON_ATTRIBUTE_4X4MATRIX: i32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub enum ConstraintData {
    Null,
    ChildOf(ChildOfData),
    TrackTo(TrackToData),
    Kinematic(KinematicData),
    FollowPath(FollowPathData),
    RotLimit(LimitData),
    LocLimit(LimitData),
    SizeLimit(LimitData),
    RotLike(RotLikeData),
    LocLike(LocLikeData),
    SizeLike(SizeLikeData),
    Action(ActionData),
    LockTrack(LockTrackData),
    DistLimit(DistLimitData),
    StretchTo(StretchToData),
    MinMax(MinMaxData),
    ClampTo(ClampToData),
    Transform(TransformData),
    Shrinkwrap(ShrinkwrapData),
    DampTrack(DampTrackData),
    SplineIk(SplineIkData),
    TransLike(TransLikeData),
    SameVolume(SameVolumeData),
    Pivot(PivotData),
    FollowTrack(FollowTrackData),
    CameraSolver(CameraSolverData),
    ObjectSolver(ObjectSolverData),
    TransformCache(TransformCacheData),
    Armature(ArmatureData),
    GeometryAttribute(GeometryAttributeData),
}

/// `bConstraint`.
#[derive(Clone, Debug, PartialEq)]
pub struct BConstraint {
    pub name: String,
    pub con_type: ConstraintType,
    pub flag: i32,
    pub ownspace: ConstraintSpace,
    pub tarspace: ConstraintSpace,
    pub ui_expand_flag: i16,
    pub space_object: Option<u64>,
    pub space_subtarget: String,
    pub enforce: f32,
    pub headtail: f32,
    pub lin_error: f32,
    pub rot_error: f32,
    pub data: ConstraintData,
}
impl BConstraint {
    /// `add_new_constraint_internal` + per-type `new_data` defaults.
    pub fn new(name: Option<&str>, con_type: ConstraintType) -> Self {
        let info = constraint_typeinfo_from_type(con_type);
        let default_name = info.map(|i| i.name).unwrap_or("Const");
        Self {
            name: name.filter(|n| !n.is_empty()).unwrap_or(default_name).to_string(),
            con_type,
            flag: con_flag::OVERRIDE_LIBRARY_LOCAL,
            ownspace: ConstraintSpace::World,
            tarspace: ConstraintSpace::World,
            ui_expand_flag: 1, // UI_PANEL_DATA_EXPAND_ROOT
            space_object: None,
            space_subtarget: String::new(),
            enforce: 1.0,
            headtail: 0.0,
            lin_error: 0.0,
            rot_error: 0.0,
            data: new_constraint_data(con_type),
        }
    }
}

/// Per-type `*_new_data` defaults.
pub fn new_constraint_data(con_type: ConstraintType) -> ConstraintData {
    use ConstraintType as T;
    match con_type {
        T::Null => ConstraintData::Null,
        T::ChildOf => ConstraintData::ChildOf(ChildOfData {
            flag: 511 | (1 << 9), // CHILDOF_ALL | CHILDOF_SET_INVERSE
            ..Default::default()
        }),
        T::TrackTo => ConstraintData::TrackTo(TrackToData {
            track_axis: TRACK_NZ,
            up_axis: UP_Y,
            ..Default::default()
        }),
        T::Kinematic => ConstraintData::Kinematic(KinematicData {
            weight: 1.0,
            orientweight: 1.0,
            iterations: 500,
            ..Default::default()
        }),
        T::FollowPath => ConstraintData::FollowPath(FollowPathData {
            trackflag: TRACK_Y,
            upflag: UP_Z,
            ..Default::default()
        }),
        T::RotLimit => ConstraintData::RotLimit(LimitData::default()),
        T::LocLimit => ConstraintData::LocLimit(LimitData::default()),
        T::SizeLimit => ConstraintData::SizeLimit(LimitData::default()),
        T::RotLike => ConstraintData::RotLike(RotLikeData { flag: 0b111, ..Default::default() }),
        T::LocLike => ConstraintData::LocLike(LocLikeData { flag: 0b111, ..Default::default() }),
        T::SizeLike => ConstraintData::SizeLike(SizeLikeData {
            flag: 0b111 | (1 << 4),
            power: 1.0,
            ..Default::default()
        }),
        T::Action => ConstraintData::Action(ActionData { channel_type: 20, ..Default::default() }),
        T::LockTrack => ConstraintData::LockTrack(LockTrackData {
            trackflag: TRACK_Y,
            lockflag: LOCK_Z,
            ..Default::default()
        }),
        T::DistLimit => ConstraintData::DistLimit(DistLimitData::default()),
        T::StretchTo => ConstraintData::StretchTo(StretchToData {
            volmode: VOLUME_XZ,
            plane: SWING_Y,
            ..Default::default()
        }),
        T::MinMax => ConstraintData::MinMax(MinMaxData {
            minmaxflag: TRACK_Z,
            ..Default::default()
        }),
        T::ClampTo => ConstraintData::ClampTo(ClampToData::default()),
        T::Transform => ConstraintData::Transform(TransformData::default()),
        T::Shrinkwrap => ConstraintData::Shrinkwrap(ShrinkwrapData {
            proj_axis: 2, // OB_POSZ
            proj_axis_space: ConstraintSpace::Local as i32,
            ..Default::default()
        }),
        T::DampTrack => ConstraintData::DampTrack(DampTrackData {
            trackflag: TRACK_Y,
            ..Default::default()
        }),
        T::SplineIk => ConstraintData::SplineIk(SplineIkData {
            chainlen: 1,
            bulge: 1.0,
            bulge_max: 1.0,
            ..Default::default()
        }),
        T::TransLike => ConstraintData::TransLike(TransLikeData::default()),
        T::SameVolume => ConstraintData::SameVolume(SameVolumeData {
            free_axis: 1, // SAMEVOL_Y
            volume: 1.0,
            ..Default::default()
        }),
        T::Pivot => ConstraintData::Pivot(PivotData::default()),
        T::FollowTrack => ConstraintData::FollowTrack(FollowTrackData {
            flag: FOLLOWTRACK_ACTIVECLIP,
            ..Default::default()
        }),
        T::CameraSolver => ConstraintData::CameraSolver(CameraSolverData {
            flag: CAMERASOLVER_ACTIVECLIP,
            ..Default::default()
        }),
        T::ObjectSolver => ConstraintData::ObjectSolver(ObjectSolverData {
            flag: OBJECTSOLVER_ACTIVECLIP,
            ..Default::default()
        }),
        T::TransformCache => ConstraintData::TransformCache(TransformCacheData::default()),
        T::Armature => ConstraintData::Armature(ArmatureData::default()),
        T::GeometryAttribute => ConstraintData::GeometryAttribute(GeometryAttributeData {
            attribute_name: "position".to_string(),
            flags: 0b111, // MIX_LOC | MIX_ROT | MIX_SCALE
            ..Default::default()
        }),
    }
}

/// `bConstraintTarget`.
#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintTarget {
    pub tar: Option<u64>,
    pub subtarget: String,
    pub matrix: Mat4,
    pub space: ConstraintSpace,
    pub flag: i32,
    pub target_type: ConstraintObType,
    pub rot_order: i32,
    pub weight: f32,
}
impl Default for ConstraintTarget {
    fn default() -> Self {
        Self {
            tar: None,
            subtarget: String::new(),
            matrix: [[0.0; 4]; 4],
            space: ConstraintSpace::World,
            flag: 0,
            target_type: ConstraintObType::Object,
            rot_order: 0,
            weight: 0.0,
        }
    }
}
impl ConstraintTarget {
    pub fn is_valid(&self) -> bool { self.tar.is_some() }
}

/* ================= object registry / cob ================= */

#[derive(Clone, Debug, Default)]
pub struct PoseChannelInfo {
    pub pose_mat: Mat4,
    pub pose_head: Vec3,
    pub pose_tail: Vec3,
    pub rotmode: i32,
    /// Bone rest matrix (`arm_mat`).
    pub arm_mat: Mat4,
    pub arm_head: Vec3,
    pub bone_segments: i32,
    pub bbone_pose_mats: Vec<Mat4>,
    /// Parent pose matrix for bone->pose conversion (rest-relative).
    pub parent_pose_mat: Option<Mat4>,
}
/// Curve path evaluation result supplier (`BKE_where_on_path`).
#[derive(Clone, Debug, Default)]
pub struct PathData {
    pub ctime: f32,
    pub pathlen: f32,
    pub cyclic: bool,
    pub clamp: bool,
    /// (curvetime) -> (position, quat, radius); sampled by caller closure
    /// in `ConstraintEnv::where_on_path` when this is present.
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
}
#[derive(Clone, Debug)]
pub struct ObjectInfo {
    pub ob_type: i16,
    pub object_to_world: Mat4,
    pub rotmode: i32,
    pub parent: Option<u64>,
    pub parentinv: Mat4,
    /// Object loc/rot/size matrix (`BKE_object_to_mat4`).
    pub to_mat4: Mat4,
    pub pose_channels: std::collections::HashMap<String, PoseChannelInfo>,
    /// Vertex-group name -> (position, normal, weight) per vertex.
    pub vertex_groups: std::collections::HashMap<String, Vec<(Vec3, Vec3, f32)>>,
    /// Lattice points + weights for a named group.
    pub lattice_groups: std::collections::HashMap<String, Vec<(Vec3, f32)>>,
    pub path: Option<PathData>,
    pub constinv: Mat4,
}
impl Default for ObjectInfo {
    fn default() -> Self {
        Self {
            ob_type: 0,
            object_to_world: MAT4_IDENTITY,
            rotmode: 0,
            parent: None,
            parentinv: MAT4_IDENTITY,
            to_mat4: MAT4_IDENTITY,
            pose_channels: Default::default(),
            vertex_groups: Default::default(),
            lattice_groups: Default::default(),
            path: None,
            constinv: MAT4_IDENTITY,
        }
    }
}
pub const OB_MESH: i16 = 1;
pub const OB_CURVES_LEGACY: i16 = 2;
pub const OB_LATTICE: i16 = 22;
pub const OB_ARMATURE: i16 = 25;
pub fn ob_type_supports_vgroup(t: i16) -> bool { matches!(t, OB_MESH | OB_LATTICE | 30) }

/// External results upstream obtains from other subsystems during
/// `get_target_matrix` / evaluation.
#[derive(Default)]
pub struct ConstraintEnv {
    pub objects: std::collections::HashMap<u64, ObjectInfo>,
    pub ctime: f32,
    /// (object, curvetime) -> (pos, Option<quat>, radius)
    pub where_on_path: Option<Box<dyn Fn(u64, f32) -> Option<(Vec3, Option<Quat>, f32)>>>,
    /// Action constraint: evaluated action matrix for the constraint.
    pub action_matrix: Option<Mat4>,
    /// Follow-track / solvers / cache / shrinkwrap / attribute matrices.
    pub external_matrix: Option<Mat4>,
    /// Scene active clip handle (follow-track/camera/object solver).
    pub scene_clip: Option<u64>,
}

/// `bConstraintOb`.
#[derive(Clone, Debug)]
pub struct ConstraintOb {
    pub matrix: Mat4,
    pub startmat: Mat4,
    pub ob: Option<u64>,
    pub pchan: Option<String>,
    pub cob_type: ConstraintObType,
    pub rot_order: i32,
    pub space_obj_world_matrix: Mat4,
}
impl Default for ConstraintOb {
    fn default() -> Self {
        Self {
            matrix: MAT4_IDENTITY,
            startmat: MAT4_IDENTITY,
            ob: None,
            pchan: None,
            cob_type: ConstraintObType::Object,
            rot_order: EULER_ORDER_DEFAULT,
            space_obj_world_matrix: MAT4_IDENTITY,
        }
    }
}

/// `BKE_constraints_make_evalob`.
pub fn constraints_make_evalob(
    env: &ConstraintEnv,
    ob: Option<u64>,
    pchan: Option<&str>,
    datatype: ConstraintObType,
) -> ConstraintOb {
    let mut cob = ConstraintOb { cob_type: datatype, ..Default::default() };
    match datatype {
        ConstraintObType::Object => {
            if let Some(id) = ob {
                cob.ob = Some(id);
                if let Some(info) = env.objects.get(&id) {
                    cob.rot_order = if info.rotmode > 0 { info.rotmode } else { EULER_ORDER_DEFAULT };
                    cob.matrix = info.object_to_world;
                }
            }
        }
        ConstraintObType::Bone => {
            if let (Some(id), Some(name)) = (ob, pchan) {
                cob.ob = Some(id);
                cob.pchan = Some(name.to_string());
                if let Some(info) = env.objects.get(&id) {
                    if let Some(pc) = info.pose_channels.get(name) {
                        cob.rot_order =
                            if pc.rotmode > 0 { pc.rotmode } else { EULER_ORDER_DEFAULT };
                        cob.matrix = mat4_mul(&info.object_to_world, &pc.pose_mat);
                    }
                }
            }
        }
        ConstraintObType::Vert => {}
    }
    cob.startmat = cob.matrix;
    cob
}

/// `BKE_constraints_clear_evalob`: write matrix + inverse-delta back.
/// Returns (object matrix or pose matrix, constinv) for the caller to
/// store, mirroring the writes into Object/bPoseChannel.
pub fn constraints_clear_evalob(
    env: &ConstraintEnv, cob: &ConstraintOb,
) -> Option<(Mat4, Mat4)> {
    let imat = mat4_invert(&cob.startmat);
    let delta = mat4_mul(&cob.matrix, &imat);
    let constinv = mat4_invert(&delta);
    match cob.cob_type {
        ConstraintObType::Object => {
            cob.ob?;
            Some((cob.matrix, constinv))
        }
        ConstraintObType::Bone => {
            let id = cob.ob?;
            cob.pchan.as_ref()?;
            let info = env.objects.get(&id)?;
            let world_to_object = mat4_invert(&info.object_to_world);
            Some((mat4_mul(&world_to_object, &cob.matrix), constinv))
        }
        ConstraintObType::Vert => None,
    }
}

/// `BKE_constraint_unique_name` (`BLI_uniquename` with '.' separator).
pub fn constraint_unique_name(con: &mut BConstraint, list: &[BConstraint]) {
    let base = if con.name.is_empty() { "Const".to_string() } else { con.name.clone() };
    let taken = |name: &str| list.iter().any(|c| c.name == name && !std::ptr::eq(c, con));
    if !taken(&base) {
        con.name = base;
        return;
    }
    for i in 1..1000 {
        let candidate = format!("{base}.{i:03}");
        if !taken(&candidate) {
            con.name = candidate;
            return;
        }
    }
}

/* ================= type info ================= */

#[derive(Clone, Copy, Debug)]
pub struct ConstraintTypeInfo {
    pub con_type: ConstraintType,
    pub name: &'static str,
    pub struct_name: &'static str,
    pub has_evaluate: bool,
    pub has_targets: bool,
}
const fn cti(
    con_type: ConstraintType, name: &'static str, struct_name: &'static str,
    has_evaluate: bool, has_targets: bool,
) -> Option<ConstraintTypeInfo> {
    Some(ConstraintTypeInfo { con_type, name, struct_name, has_evaluate, has_targets })
}
/// `constraintsTypeInfo` table (index = type value; 0/11/17 are null).
pub fn constraint_typeinfo_from_type(con_type: ConstraintType) -> Option<ConstraintTypeInfo> {
    use ConstraintType as T;
    match con_type {
        T::Null => None,
        T::ChildOf => cti(con_type, "Child Of", "bChildOfConstraint", true, true),
        T::TrackTo => cti(con_type, "Track To", "bTrackToConstraint", true, true),
        T::Kinematic => cti(con_type, "Inverse Kinematics", "bKinematicConstraint", false, true),
        T::FollowPath => cti(con_type, "Follow Path", "bFollowPathConstraint", true, true),
        T::RotLimit => cti(con_type, "Limit Rotation", "bRotLimitConstraint", true, false),
        T::LocLimit => cti(con_type, "Limit Location", "bLocLimitConstraint", true, false),
        T::SizeLimit => cti(con_type, "Limit Scale", "bSizeLimitConstraint", true, false),
        T::RotLike => cti(con_type, "Copy Rotation", "bRotateLikeConstraint", true, true),
        T::LocLike => cti(con_type, "Copy Location", "bLocateLikeConstraint", true, true),
        T::SizeLike => cti(con_type, "Copy Scale", "bSizeLikeConstraint", true, true),
        T::Action => cti(con_type, "Action", "bActionConstraint", true, true),
        T::LockTrack => cti(con_type, "Locked Track", "bLockTrackConstraint", true, true),
        T::DistLimit => cti(con_type, "Limit Distance", "bDistLimitConstraint", true, true),
        T::StretchTo => cti(con_type, "Stretch To", "bStretchToConstraint", true, true),
        T::MinMax => cti(con_type, "Floor", "bMinMaxConstraint", true, true),
        T::ClampTo => cti(con_type, "Clamp To", "bClampToConstraint", true, true),
        T::Transform => cti(con_type, "Transformation", "bTransformConstraint", true, true),
        T::Shrinkwrap => cti(con_type, "Shrinkwrap", "bShrinkwrapConstraint", true, true),
        T::DampTrack => cti(con_type, "Damped Track", "bDampTrackConstraint", true, true),
        T::SplineIk => cti(con_type, "Spline IK", "bSplineIKConstraint", false, true),
        T::TransLike => cti(con_type, "Copy Transforms", "bTransLikeConstraint", true, true),
        T::SameVolume => cti(con_type, "Maintain Volume", "bSameVolumeConstraint", true, false),
        T::Pivot => cti(con_type, "Pivot", "bPivotConstraint", true, true),
        T::FollowTrack => cti(con_type, "Follow Track", "bFollowTrackConstraint", true, false),
        T::CameraSolver => cti(con_type, "Camera Solver", "bCameraSolverConstraint", true, false),
        T::ObjectSolver => cti(con_type, "Object Solver", "bObjectSolverConstraint", true, false),
        T::TransformCache => {
            cti(con_type, "Transform Cache", "bTransformCacheConstraint", true, false)
        }
        T::Armature => cti(con_type, "Armature", "bArmatureConstraint", true, true),
        T::GeometryAttribute => {
            cti(con_type, "Geometry Attribute", "bGeometryAttributeConstraint", true, true)
        }
    }
}
pub fn constraint_typeinfo_get(con: &BConstraint) -> Option<ConstraintTypeInfo> {
    constraint_typeinfo_from_type(con.con_type)
}
pub fn is_custom_space_needed(con: &BConstraint) -> bool {
    con.ownspace == ConstraintSpace::Custom || con.tarspace == ConstraintSpace::Custom
}

/// `BKE_constraint_has_influence`.
pub fn constraint_has_influence(con: &BConstraint) -> bool {
    if con.flag & con_flag::OFF != 0 {
        return false;
    }
    if con.enforce == 0.0 {
        return false;
    }
    if con.flag & con_flag::DISABLE != 0 {
        if con.con_type != ConstraintType::Kinematic {
            return false;
        }
        if let ConstraintData::Kinematic(d) = &con.data {
            // CONSTRAINT_IK_AUTO | CONSTRAINT_IK_TEMP
            if d.flag & ((1 << 2) | (1 << 3)) == 0 {
                return false;
            }
        }
    }
    true
}

/* ================= targets get/flush/id-loop ================= */

fn single_target(
    env: &ConstraintEnv, con: &BConstraint, tar: Option<u64>, subtarget: &str,
) -> ConstraintTarget {
    let mut ct = ConstraintTarget {
        tar,
        subtarget: subtarget.to_string(),
        space: con.tarspace,
        flag: CONSTRAINT_TAR_TEMP,
        ..Default::default()
    };
    if let Some(id) = tar {
        if let Some(info) = env.objects.get(&id) {
            if info.ob_type == OB_ARMATURE && !subtarget.is_empty() {
                ct.target_type = ConstraintObType::Bone;
                ct.rot_order = info
                    .pose_channels
                    .get(subtarget)
                    .map(|p| p.rotmode)
                    .unwrap_or(EULER_ORDER_DEFAULT);
            } else if ob_type_supports_vgroup(info.ob_type) && !subtarget.is_empty() {
                ct.target_type = ConstraintObType::Vert;
                ct.rot_order = EULER_ORDER_DEFAULT;
            } else {
                ct.target_type = ConstraintObType::Object;
                ct.rot_order = info.rotmode;
            }
        }
    }
    ct
}
fn single_target_ns(
    con: &BConstraint, tar: Option<u64>,
) -> ConstraintTarget {
    ConstraintTarget {
        tar,
        space: con.tarspace,
        flag: CONSTRAINT_TAR_TEMP,
        target_type: ConstraintObType::Object,
        ..Default::default()
    }
}

/// `get_constraint_targets` per type (without custom-space extra).
pub fn constraint_get_targets(
    env: &ConstraintEnv, con: &BConstraint,
) -> Vec<ConstraintTarget> {
    use ConstraintData as D;
    let one = |tar: Option<u64>, sub: &str| vec![single_target(env, con, tar, sub)];
    match &con.data {
        D::Null | D::RotLimit(_) | D::LocLimit(_) | D::SizeLimit(_) | D::SameVolume(_)
        | D::FollowTrack(_) | D::CameraSolver(_) | D::ObjectSolver(_)
        | D::TransformCache(_) => Vec::new(),
        D::ChildOf(d) => one(d.tar, &d.subtarget),
        D::TrackTo(d) => one(d.tar, &d.subtarget),
        D::Kinematic(d) => one(d.tar, &d.subtarget),
        D::FollowPath(d) => vec![single_target_ns(con, d.tar)],
        D::RotLike(d) => one(d.tar, &d.subtarget),
        D::LocLike(d) => one(d.tar, &d.subtarget),
        D::SizeLike(d) => one(d.tar, &d.subtarget),
        D::Action(d) => one(d.tar, &d.subtarget),
        D::LockTrack(d) => one(d.tar, &d.subtarget),
        D::DistLimit(d) => one(d.tar, &d.subtarget),
        D::StretchTo(d) => one(d.tar, &d.subtarget),
        D::MinMax(d) => one(d.tar, &d.subtarget),
        D::ClampTo(d) => vec![single_target_ns(con, d.tar)],
        D::Transform(d) => one(d.tar, &d.subtarget),
        D::Shrinkwrap(d) => vec![single_target_ns(con, d.target)],
        D::DampTrack(d) => one(d.tar, &d.subtarget),
        D::SplineIk(d) => vec![single_target_ns(con, d.tar)],
        D::TransLike(d) => one(d.tar, &d.subtarget),
        D::Pivot(d) => one(d.tar, &d.subtarget),
        D::Armature(d) => d.targets.clone(),
        D::GeometryAttribute(d) => vec![single_target_ns(con, d.target)],
    }
}

/// `BKE_constraint_targets_get` (adds custom-space target).
pub fn constraint_targets_get(
    env: &ConstraintEnv, con: &BConstraint,
) -> Vec<ConstraintTarget> {
    if constraint_typeinfo_get(con).is_none() {
        return Vec::new();
    }
    let mut targets = constraint_get_targets(env, con);
    if is_custom_space_needed(con) {
        let mut ct = single_target(env, con, con.space_object, &con.space_subtarget.clone());
        ct.space = ConstraintSpace::World;
        ct.flag |= CONSTRAINT_TAR_CUSTOM_SPACE;
        targets.push(ct);
    }
    targets
}

/// `flush_constraint_targets`: copy target back into data unless `no_copy`.
pub fn constraint_flush_targets(
    con: &mut BConstraint, targets: &[ConstraintTarget], no_copy: bool,
) {
    if no_copy {
        return;
    }
    use ConstraintData as D;
    let first = targets.first();
    macro_rules! flush {
        ($d:expr) => {
            if let Some(ct) = first {
                $d.tar = ct.tar;
                $d.subtarget = ct.subtarget.clone();
                con.tarspace = ct.space;
            }
        };
    }
    macro_rules! flush_ns {
        ($d:expr) => {
            if let Some(ct) = first {
                $d.tar = ct.tar;
                con.tarspace = ct.space;
            }
        };
    }
    match &mut con.data {
        D::ChildOf(d) => flush!(d),
        D::TrackTo(d) => flush!(d),
        D::Kinematic(d) => flush!(d),
        D::FollowPath(d) => flush_ns!(d),
        D::RotLike(d) => flush!(d),
        D::LocLike(d) => flush!(d),
        D::SizeLike(d) => flush!(d),
        D::Action(d) => flush!(d),
        D::LockTrack(d) => flush!(d),
        D::DistLimit(d) => flush!(d),
        D::StretchTo(d) => flush!(d),
        D::MinMax(d) => flush!(d),
        D::ClampTo(d) => flush_ns!(d),
        D::Transform(d) => flush!(d),
        D::Shrinkwrap(d) => {
            if let Some(ct) = first {
                d.target = ct.tar;
                con.tarspace = ct.space;
            }
        }
        D::DampTrack(d) => flush!(d),
        D::SplineIk(d) => flush_ns!(d),
        D::TransLike(d) => flush!(d),
        D::Pivot(d) => flush!(d),
        D::Armature(d) => d.targets = targets.to_vec(),
        D::GeometryAttribute(d) => {
            if let Some(ct) = first {
                d.target = ct.tar;
                con.tarspace = ct.space;
            }
        }
        _ => {}
    }
}

/// ID references visited by `id_looper` per type: (handle, is_clip/action).
pub fn constraint_id_refs(con: &BConstraint) -> Vec<Option<u64>> {
    use ConstraintData as D;
    let mut refs = Vec::new();
    match &con.data {
        D::ChildOf(d) => refs.push(d.tar),
        D::TrackTo(d) => refs.push(d.tar),
        D::Kinematic(d) => {
            refs.push(d.tar);
            refs.push(d.poletar);
        }
        D::FollowPath(d) => refs.push(d.tar),
        D::RotLike(d) => refs.push(d.tar),
        D::LocLike(d) => refs.push(d.tar),
        D::SizeLike(d) => refs.push(d.tar),
        D::Action(d) => {
            refs.push(d.tar);
            refs.push(d.act);
        }
        D::LockTrack(d) => refs.push(d.tar),
        D::DistLimit(d) => refs.push(d.tar),
        D::StretchTo(d) => refs.push(d.tar),
        D::MinMax(d) => refs.push(d.tar),
        D::ClampTo(d) => refs.push(d.tar),
        D::Transform(d) => refs.push(d.tar),
        D::Shrinkwrap(d) => refs.push(d.target),
        D::DampTrack(d) => refs.push(d.tar),
        D::SplineIk(d) => refs.push(d.tar),
        D::TransLike(d) => refs.push(d.tar),
        D::Pivot(d) => refs.push(d.tar),
        D::FollowTrack(d) => {
            refs.push(d.clip);
            refs.push(d.camera);
            refs.push(d.depth_ob);
        }
        D::CameraSolver(d) => refs.push(d.clip),
        D::ObjectSolver(d) => {
            refs.push(d.clip);
            refs.push(d.camera);
        }
        D::TransformCache(d) => refs.push(d.cache_file),
        D::Armature(d) => refs.extend(d.targets.iter().map(|t| t.tar)),
        D::GeometryAttribute(d) => refs.push(d.target),
        _ => {}
    }
    refs
}

/// `BKE_constraints_id_loop`: visit every ID ref (incl. space object),
/// allowing remapping; `None` from the callback unlinks.
pub fn constraints_id_loop(
    list: &mut [BConstraint], func: &mut dyn FnMut(Option<u64>) -> Option<u64>,
) {
    for con in list.iter_mut() {
        if con.space_object.is_some() {
            con.space_object = func(con.space_object);
        }
        // Remap through a rebuilt target list where possible.
        use ConstraintData as D;
        match &mut con.data {
            D::ChildOf(d) => d.tar = func(d.tar),
            D::TrackTo(d) => d.tar = func(d.tar),
            D::Kinematic(d) => {
                d.tar = func(d.tar);
                d.poletar = func(d.poletar);
            }
            D::FollowPath(d) => d.tar = func(d.tar),
            D::RotLike(d) => d.tar = func(d.tar),
            D::LocLike(d) => d.tar = func(d.tar),
            D::SizeLike(d) => d.tar = func(d.tar),
            D::Action(d) => {
                d.tar = func(d.tar);
                d.act = func(d.act);
            }
            D::LockTrack(d) => d.tar = func(d.tar),
            D::DistLimit(d) => d.tar = func(d.tar),
            D::StretchTo(d) => d.tar = func(d.tar),
            D::MinMax(d) => d.tar = func(d.tar),
            D::ClampTo(d) => d.tar = func(d.tar),
            D::Transform(d) => d.tar = func(d.tar),
            D::Shrinkwrap(d) => d.target = func(d.target),
            D::DampTrack(d) => d.tar = func(d.tar),
            D::SplineIk(d) => d.tar = func(d.tar),
            D::TransLike(d) => d.tar = func(d.tar),
            D::Pivot(d) => d.tar = func(d.tar),
            D::FollowTrack(d) => {
                d.clip = func(d.clip);
                d.camera = func(d.camera);
                d.depth_ob = func(d.depth_ob);
            }
            D::CameraSolver(d) => d.clip = func(d.clip),
            D::ObjectSolver(d) => {
                d.clip = func(d.clip);
                d.camera = func(d.camera);
            }
            D::TransformCache(d) => d.cache_file = func(d.cache_file),
            D::Armature(d) => {
                for t in d.targets.iter_mut() {
                    t.tar = func(t.tar);
                }
            }
            D::GeometryAttribute(d) => d.target = func(d.target),
            _ => {}
        }
    }
}

/* ================= space conversion ================= */

fn bone_pose_to_local(pc: &PoseChannelInfo, mat: Mat4) -> Mat4 {
    // BKE_armature_mat_pose_to_bone: inv(arm_mat) * pose-space mat,
    // with parent rest offset folded into arm_mat by the caller model.
    mat4_mul(&mat4_invert(&pc.arm_mat), &mat)
}
fn bone_local_to_pose(pc: &PoseChannelInfo, mat: Mat4) -> Mat4 {
    mat4_mul(&pc.arm_mat, &mat)
}

/// `BKE_constraint_mat_convertspace`.
#[allow(clippy::too_many_arguments)]
pub fn constraint_mat_convertspace(
    env: &ConstraintEnv,
    ob: Option<u64>,
    pchan: Option<&str>,
    cob: Option<&ConstraintOb>,
    mat: &mut Mat4,
    from: ConstraintSpace,
    to: ConstraintSpace,
    keep_scale: bool,
) {
    use ConstraintSpace as S;
    let Some(ob_id) = ob else { return };
    if from == to {
        return;
    }
    let Some(info) = env.objects.get(&ob_id) else { return };
    if let Some(pchan_name) = pchan {
        let pc = info.pose_channels.get(pchan_name);
        match from {
            S::World => {
                if to == S::Custom {
                    if let Some(cob) = cob {
                        *mat = mat4_mul(&mat4_invert(&cob.space_obj_world_matrix), mat);
                    }
                } else {
                    *mat = mat4_mul(&mat4_invert(&info.object_to_world), mat);
                    if matches!(to, S::Local | S::ParLocal | S::OwnLocal) {
                        constraint_mat_convertspace(
                            env, ob, pchan, cob, mat, S::Pose, to, keep_scale,
                        );
                    }
                }
            }
            S::Pose => {
                if to == S::Local {
                    if let Some(pc) = pc {
                        *mat = bone_pose_to_local(pc, *mat);
                    }
                } else if to == S::OwnLocal {
                    if let Some(pc) = pc {
                        *mat = bone_pose_to_local(pc, *mat);
                    }
                    constraint_mat_convertspace(
                        env, ob, pchan, cob, mat, S::Local, to, keep_scale,
                    );
                } else if to == S::ParLocal {
                    if let Some(pc) = pc {
                        *mat = mat4_mul(&mat4_invert(&pc.arm_mat), mat);
                    }
                } else {
                    *mat = mat4_mul(&info.object_to_world, mat);
                    if to != S::World {
                        constraint_mat_convertspace(
                            env, ob, pchan, cob, mat, S::World, to, keep_scale,
                        );
                    }
                }
            }
            S::Local => {
                if to == S::OwnLocal {
                    if let Some(pc) = pc {
                        let mut diff = pc.arm_mat;
                        if let Some(cob) = cob {
                            if let (Some(cob_ob), Some(cob_pc)) = (cob.ob, &cob.pchan) {
                                if let Some(cob_bone) = env
                                    .objects
                                    .get(&cob_ob)
                                    .and_then(|o| o.pose_channels.get(cob_pc))
                                {
                                    diff = mat4_mul(&mat4_invert(&cob_bone.arm_mat), &diff);
                                }
                            }
                        }
                        diff[3] = [0.0, 0.0, 0.0, diff[3][3]];
                        let imat = mat4_invert(&diff);
                        *mat = mat4_mul(&mat4_mul(&diff, mat), &imat);
                    }
                } else {
                    if let Some(pc) = pc {
                        *mat = bone_local_to_pose(pc, *mat);
                    }
                    if matches!(to, S::World | S::ParLocal | S::Custom) {
                        constraint_mat_convertspace(
                            env, ob, pchan, cob, mat, S::Pose, to, keep_scale,
                        );
                    }
                }
            }
            S::OwnLocal => {
                if let Some(pc) = pc {
                    let mut diff = pc.arm_mat;
                    if let Some(cob) = cob {
                        if let (Some(cob_ob), Some(cob_pc)) = (cob.ob, &cob.pchan) {
                            if let Some(cob_bone) = env
                                .objects
                                .get(&cob_ob)
                                .and_then(|o| o.pose_channels.get(cob_pc))
                            {
                                diff = mat4_mul(&mat4_invert(&cob_bone.arm_mat), &diff);
                            }
                        }
                    }
                    diff[3] = [0.0, 0.0, 0.0, diff[3][3]];
                    let imat = mat4_invert(&diff);
                    *mat = mat4_mul(&mat4_mul(&imat, mat), &diff);
                }
                if to != S::Local {
                    constraint_mat_convertspace(
                        env, ob, pchan, cob, mat, S::Local, to, keep_scale,
                    );
                }
            }
            S::ParLocal => {
                if let Some(pc) = pc {
                    *mat = mat4_mul(&pc.arm_mat, mat);
                }
                if matches!(to, S::World | S::Local | S::OwnLocal | S::Custom) {
                    constraint_mat_convertspace(
                        env, ob, pchan, cob, mat, S::Pose, to, keep_scale,
                    );
                }
            }
            S::Custom => {
                if let Some(cob) = cob {
                    *mat = mat4_mul(&cob.space_obj_world_matrix, mat);
                }
                if to != S::World {
                    constraint_mat_convertspace(
                        env, ob, pchan, cob, mat, S::World, to, keep_scale,
                    );
                }
            }
            S::Invalid => {}
        }
    } else {
        // Objects.
        if from == S::World {
            if to == S::Local {
                if let Some(parent) = info.parent {
                    if let Some(pinfo) = env.objects.get(&parent) {
                        let diff = mat4_mul(&pinfo.object_to_world, &info.parentinv);
                        *mat = mat4_mul(&mat4_invert(&diff), mat);
                    }
                } else {
                    let mut diff = info.to_mat4;
                    if !keep_scale {
                        diff = mat4_normalize(&diff);
                    }
                    diff[3] = [0.0, 0.0, 0.0, diff[3][3]];
                    *mat = mat4_mul(&mat4_invert(&diff), mat);
                }
            } else if to == S::Custom {
                if let Some(cob) = cob {
                    *mat = mat4_mul(&mat4_invert(&cob.space_obj_world_matrix), mat);
                }
            }
        } else if from == S::Local {
            if let Some(parent) = info.parent {
                if let Some(pinfo) = env.objects.get(&parent) {
                    let diff = mat4_mul(&pinfo.object_to_world, &info.parentinv);
                    *mat = mat4_mul(&diff, mat);
                }
            } else {
                let mut diff = info.to_mat4;
                if !keep_scale {
                    diff = mat4_normalize(&diff);
                }
                diff[3] = [0.0, 0.0, 0.0, diff[3][3]];
                *mat = mat4_mul(&diff, mat);
            }
            if to == S::Custom {
                if let Some(cob) = cob {
                    *mat = mat4_mul(&mat4_invert(&cob.space_obj_world_matrix), mat);
                }
            }
        } else if from == S::Custom {
            if let Some(cob) = cob {
                *mat = mat4_mul(&cob.space_obj_world_matrix, mat);
            }
            if to != S::World {
                constraint_mat_convertspace(
                    env, ob, pchan, cob, mat, S::World, to, keep_scale,
                );
            }
        }
    }
}

/* ================= target matrices ================= */

/// `contarget_get_mesh_mat`: weighted-average vertex-group position and
/// normal-derived orientation.
pub fn contarget_get_mesh_mat(info: &ObjectInfo, substring: &str) -> Mat4 {
    let mut mat = info.object_to_world;
    let Some(verts) = info.vertex_groups.get(substring) else {
        return mat;
    };
    let mut vec = [0.0; 3];
    let mut normal = [0.0; 3];
    let mut weightsum = 0.0f32;
    for (co, no, weight) in verts {
        if *weight > 0.0 {
            vec = v3_add(vec, v3_scale(*co, *weight));
            normal = v3_add(normal, v3_scale(*no, *weight));
            weightsum += weight;
        }
    }
    if weightsum > 0.0 {
        vec = v3_scale(vec, 1.0 / weightsum);
        normal = v3_scale(normal, 1.0 / weightsum);
    }
    // Normal transform: transpose of inverse 3x3.
    let imat = mat3_from_mat4(&info.object_to_world);
    let tmat = mat3_invert(&imat).unwrap_or(MAT3_IDENTITY);
    // transpose
    let tmat_t = [
        [tmat[0][0], tmat[1][0], tmat[2][0]],
        [tmat[0][1], tmat[1][1], tmat[2][1]],
        [tmat[0][2], tmat[1][2], tmat[2][2]],
    ];
    normal = v3_normalize(mat3_mul_vec(&tmat_t, normal)).0;
    let mut plane = tmat_t[1];
    let mut x_axis = v3_cross(normal, plane);
    if v3_dot(x_axis, x_axis) < 1e-6 {
        plane = tmat_t[0];
        x_axis = v3_cross(normal, plane);
    }
    set_col3(&mut mat, 0, x_axis);
    set_col3(&mut mat, 2, normal);
    let y_axis = v3_cross(col3(&mat, 2), col3(&mat, 0));
    set_col3(&mut mat, 1, y_axis);
    mat = mat4_normalize(&mat);
    let loc = mat4_mul_point(&info.object_to_world, vec);
    mat[3] = [loc[0], loc[1], loc[2], 1.0];
    mat
}
/// `contarget_get_lattice_mat`.
pub fn contarget_get_lattice_mat(info: &ObjectInfo, substring: &str) -> Mat4 {
    let mut mat = info.object_to_world;
    let Some(points) = info.lattice_groups.get(substring) else {
        return mat;
    };
    let mut vec = [0.0; 3];
    let mut grouped = 0;
    for (co, weight) in points {
        if *weight > 0.0 {
            vec = v3_add(vec, *co);
            grouped += 1;
        }
    }
    if grouped > 0 {
        vec = v3_scale(vec, 1.0 / grouped as f32);
    }
    let loc = mat4_mul_point(&info.object_to_world, vec);
    mat[3] = [loc[0], loc[1], loc[2], 1.0];
    mat
}

/// `constraint_target_to_mat4`.
#[allow(clippy::too_many_arguments)]
pub fn constraint_target_to_mat4(
    env: &ConstraintEnv,
    ob: u64,
    substring: &str,
    cob: Option<&ConstraintOb>,
    from: ConstraintSpace,
    to: ConstraintSpace,
    flag: i32,
    headtail: f32,
) -> Mat4 {
    let Some(info) = env.objects.get(&ob) else {
        return MAT4_IDENTITY;
    };
    if substring.is_empty() {
        let mut mat = info.object_to_world;
        constraint_mat_convertspace(env, Some(ob), None, cob, &mut mat, from, to, false);
        return mat;
    }
    if info.ob_type == OB_MESH {
        let mut mat = contarget_get_mesh_mat(info, substring);
        constraint_mat_convertspace(env, Some(ob), None, cob, &mut mat, from, to, false);
        return mat;
    }
    if info.ob_type == OB_LATTICE {
        let mut mat = contarget_get_lattice_mat(info, substring);
        constraint_mat_convertspace(env, Some(ob), None, cob, &mut mat, from, to, false);
        return mat;
    }
    // Bone.
    let mut mat;
    let mut pchan_name: Option<&str> = None;
    if let Some(pc) = info.pose_channels.get(substring) {
        pchan_name = Some(substring);
        let is_bbone = pc.bone_segments > 1 && flag & con_flag::BBONE_SHAPE != 0;
        let full_bbone = flag & con_flag::BBONE_SHAPE_FULL != 0;
        if headtail < 0.000001 && !(is_bbone && full_bbone) {
            mat = mat4_mul(&info.object_to_world, &pc.pose_mat);
        } else if is_bbone && pc.bbone_pose_mats.len() > 1 {
            let segs = pc.bbone_pose_mats.len() - 1;
            let scaled = headtail.clamp(0.0, 1.0) * segs as f32;
            let index = (scaled.floor() as usize).min(segs - 1);
            let fac = scaled - index as f32;
            let tempmat = if full_bbone {
                let interp = mat4_interp(
                    &pc.bbone_pose_mats[index],
                    &pc.bbone_pose_mats[index + 1],
                    fac,
                );
                mat4_mul(&pc.pose_mat, &interp)
            } else {
                let loc = v3_interp(
                    col3(&pc.bbone_pose_mats[index], 3),
                    col3(&pc.bbone_pose_mats[index + 1], 3),
                    fac,
                );
                let mut t = pc.pose_mat;
                let new_loc = mat4_mul_point(&pc.pose_mat, loc);
                t[3] = [new_loc[0], new_loc[1], new_loc[2], 1.0];
                t
            };
            mat = mat4_mul(&info.object_to_world, &tempmat);
        } else {
            let loc = v3_interp(pc.pose_head, pc.pose_tail, headtail);
            let mut tempmat = pc.pose_mat;
            tempmat[3] = [loc[0], loc[1], loc[2], 1.0];
            mat = mat4_mul(&info.object_to_world, &tempmat);
        }
    } else {
        mat = info.object_to_world;
    }
    constraint_mat_convertspace(env, Some(ob), pchan_name, cob, &mut mat, from, to, false);
    mat
}

/// `default_get_tarmat` / full-bbone variant.
pub fn default_get_tarmat(
    env: &ConstraintEnv,
    con: &BConstraint,
    cob: Option<&ConstraintOb>,
    ct: &mut ConstraintTarget,
    full_bbone: bool,
) -> bool {
    if !ct.is_valid() {
        ct.matrix = MAT4_IDENTITY;
        return false;
    }
    let flag = if full_bbone {
        con.flag | con_flag::BBONE_SHAPE_FULL
    } else {
        con.flag
    };
    ct.matrix = constraint_target_to_mat4(
        env,
        ct.tar.unwrap(),
        &ct.subtarget.clone(),
        cob,
        ConstraintSpace::World,
        ct.space,
        flag,
        con.headtail,
    );
    true
}

/// `BKE_constraint_custom_object_space_init`.
pub fn constraint_custom_object_space_init(
    env: &ConstraintEnv, cob: &mut ConstraintOb, con: &BConstraint,
) {
    if is_custom_space_needed(con) {
        if let Some(space_ob) = con.space_object {
            cob.space_obj_world_matrix = constraint_target_to_mat4(
                env,
                space_ob,
                &con.space_subtarget,
                Some(cob),
                ConstraintSpace::World,
                ConstraintSpace::World,
                con.flag,
                con.headtail,
            );
            return;
        }
    }
    cob.space_obj_world_matrix = MAT4_IDENTITY;
}

/* ================= evaluation ================= */

fn first_valid(targets: &[ConstraintTarget]) -> Option<&ConstraintTarget> {
    targets.first().filter(|ct| ct.is_valid())
}

pub fn childof_evaluate(
    env: &ConstraintEnv,
    con: &mut BConstraint,
    cob: &mut ConstraintOb,
    targets: &[ConstraintTarget],
) {
    let Some(ct) = first_valid(targets) else {
        con.flag &= !con_flag::SPACEONCE;
        return;
    };
    con.flag |= con_flag::SPACEONCE;
    let ConstraintData::ChildOf(data) = &mut con.data else { return };
    let (parmat, mut inverse_matrix) = if data.flag & 511 == 511 {
        (ct.matrix, data.invmat)
    } else {
        let mut loc = col3(&ct.matrix, 3);
        let mut eul = mat4_to_eul_order(&ct.matrix, ct.rot_order);
        let mut size = mat4_to_size(&ct.matrix);
        let mut loco = col3(&data.invmat, 3);
        let mut eulo = mat4_to_eul_order(&data.invmat, cob.rot_order);
        let mut sizeo = mat4_to_size(&data.invmat);
        for i in 0..3 {
            if data.flag & (1 << i) == 0 {
                loc[i] = 0.0;
                loco[i] = 0.0;
            }
            if data.flag & (1 << (3 + i)) == 0 {
                eul[i] = 0.0;
                eulo[i] = 0.0;
            }
            if data.flag & (1 << (6 + i)) == 0 {
                size[i] = 1.0;
                sizeo[i] = 1.0;
            }
        }
        (
            loc_eul_size_to_mat4(loc, eul, size, ct.rot_order),
            loc_eul_size_to_mat4(loco, eulo, sizeo, cob.rot_order),
        )
    };
    if data.flag & (1 << 9) != 0 {
        // CHILDOF_SET_INVERSE
        data.invmat = mat4_invert(&parmat);
        if cob.pchan.is_some() {
            if let Some(info) = cob.ob.and_then(|id| env.objects.get(&id)) {
                data.invmat = mat4_mul(&data.invmat, &info.object_to_world);
            }
        }
        inverse_matrix = data.invmat;
        data.flag &= !(1 << 9);
    }
    let orig = cob.matrix;
    cob.matrix = mat4_mul(&mat4_mul(&parmat, &inverse_matrix), &orig);
    for i in 0..3 {
        if data.flag & (1 << i) == 0 {
            cob.matrix[3][i] = orig[3][i];
        }
    }
}

fn basis_cross(n: i32, m: i32) -> i32 {
    match n - m {
        1 | -2 => 1,
        -1 | 2 => -1,
        _ => 0,
    }
}
/// `vectomat` (TrackTo).
pub fn vectomat(vec: Vec3, target_up: Vec3, axis_in: i32, upflag: i32, flags: i32) -> Mat3 {
    let (mut n, len) = v3_normalize(vec);
    if len == 0.0 {
        n = [0.0, 0.0, 1.0];
    }
    let mut axis = axis_in;
    if axis > 2 {
        axis -= 3;
    } else {
        n = v3_neg(n);
    }
    let u = if flags & TARGET_Z_UP != 0 { target_up } else { [0.0, 0.0, 1.0] };
    let proj0 = v3_project(u, n);
    let (mut proj, plen) = v3_normalize(v3_sub(u, proj0));
    if plen == 0.0 {
        proj = [0.0, 1.0, 0.0];
    }
    let right = v3_normalize(v3_cross(proj, n)).0;
    if axis != upflag {
        let right_index = (3 - axis - upflag) as usize;
        let neg = basis_cross(axis, upflag) as f32;
        let mut m = MAT3_IDENTITY;
        m[right_index] = v3_scale(right, neg);
        m[upflag as usize] = proj;
        m[axis as usize] = n;
        m
    } else {
        MAT3_IDENTITY
    }
}
pub fn trackto_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::TrackTo(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let size = mat4_to_size(&cob.matrix);
    let loc = col3(&cob.matrix, 3);
    cob.matrix = loc_rot_size_to_mat4(loc, &MAT3_IDENTITY, size);
    let vec = v3_sub(col3(&cob.matrix, 3), col3(&ct.matrix, 3));
    let totmat = vectomat(
        vec,
        col3(&ct.matrix, 2),
        data.track_axis.clamp(0, 5),
        data.up_axis.clamp(0, 2),
        data.flags,
    );
    let rot4 = mat4_from_mat3(&totmat);
    cob.matrix = mat4_mul(&rot4, &cob.matrix);
}

/// `followpath_get_tarmat`.
pub fn followpath_get_tarmat(
    env: &ConstraintEnv,
    con: &BConstraint,
    ct: &mut ConstraintTarget,
) -> bool {
    let ConstraintData::FollowPath(data) = &con.data else { return false };
    if !ct.is_valid() {
        ct.matrix = MAT4_IDENTITY;
        return false;
    }
    let tar = ct.tar.unwrap();
    let Some(info) = env.objects.get(&tar) else {
        ct.matrix = MAT4_IDENTITY;
        return false;
    };
    if info.ob_type != OB_CURVES_LEGACY {
        ct.matrix = MAT4_IDENTITY;
        return false;
    }
    let Some(path) = &info.path else {
        ct.matrix = MAT4_IDENTITY;
        return false;
    };
    let curvetime = if data.followflag & FOLLOWPATH_STATIC != 0 {
        data.offset_fac
    } else {
        let mut t = (path.ctime - data.offset) / path.pathlen;
        if !path.cyclic && path.clamp {
            t = t.clamp(0.0, 1.0);
        }
        t
    };
    let Some(where_on_path) = &env.where_on_path else { return false };
    let Some((vec, quat, radius)) = where_on_path(tar, curvetime) else {
        return false;
    };
    let mut totmat = MAT4_IDENTITY;
    if data.followflag & FOLLOWPATH_FOLLOW != 0 {
        if let Some(mut q) = quat {
            q = quat_apply_track(q, data.trackflag.clamp(0, 5), data.upflag.clamp(0, 2));
            totmat = mat4_from_mat3(&quat_to_mat3(q));
        }
    }
    if data.followflag & FOLLOWPATH_RADIUS != 0 {
        let mut scale = MAT4_IDENTITY;
        for i in 0..3 {
            scale[i][i] = radius;
        }
        totmat = mat4_mul(&scale, &totmat);
    }
    totmat[3] = [vec[0], vec[1], vec[2], 1.0];
    ct.matrix = mat4_mul(&info.object_to_world, &totmat);
    true
}
/// `quat_apply_track`: permute/flip quat axes for track/up selection.
pub fn quat_apply_track(q: Quat, track_axis: i32, up_axis: i32) -> Quat {
    // Build rotation that maps Y-forward path frame to requested axes via
    // vectomat on the track direction, then compose.
    let track_vec = TRACK_DIR_VECS[track_axis.clamp(0, 5) as usize];
    let m = vectomat(v3_neg(track_vec), [0.0, 0.0, 1.0], track_axis, up_axis, 0);
    let adjust = mat3_normalized_to_quat(&m);
    quat_mul(q, adjust)
}
pub fn followpath_evaluate(
    con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget],
) {
    let ConstraintData::FollowPath(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let obmat = cob.matrix;
    let size = mat4_to_size(&cob.matrix);
    cob.matrix = mat4_mul(&ct.matrix, &obmat);
    if data.followflag & FOLLOWPATH_RADIUS == 0 {
        let obsize = mat4_to_size(&cob.matrix);
        for i in 0..3 {
            if obsize[i] != 0.0 {
                let c = v3_scale(col3(&cob.matrix, i), size[i] / obsize[i]);
                set_col3(&mut cob.matrix, i, c);
            }
        }
    }
}

pub fn loclimit_evaluate(con: &BConstraint, cob: &mut ConstraintOb) {
    let ConstraintData::LocLimit(data) = &con.data else { return };
    let mins = [data.xmin, data.ymin, data.zmin];
    let maxs = [data.xmax, data.ymax, data.zmax];
    for i in 0..3 {
        if data.flag & (1 << (2 * i)) != 0 {
            cob.matrix[3][i] = cob.matrix[3][i].max(mins[i]);
        }
        if data.flag & (1 << (2 * i + 1)) != 0 {
            cob.matrix[3][i] = cob.matrix[3][i].min(maxs[i]);
        }
    }
}
pub fn wrap_rad_angle(angle: f32) -> f32 {
    let b = angle * (0.5 / std::f32::consts::PI) + 0.5;
    ((b - b.floor()) - 0.5) * (2.0 * std::f32::consts::PI)
}
/// `clamp_angle`: cyclic-space angle clamping.
pub fn clamp_angle(angle: f32, min: f32, max: f32) -> f32 {
    if max - min >= 2.0 * std::f32::consts::PI {
        return angle;
    }
    if max <= min {
        return min;
    }
    let min_wrapped = wrap_rad_angle(min - angle);
    let max_wrapped = wrap_rad_angle(max - angle);
    if min_wrapped < max_wrapped {
        return angle + 0.0f32.clamp(min_wrapped, max_wrapped);
    }
    if max_wrapped >= 0.0 || min_wrapped <= 0.0 {
        return angle;
    }
    if max_wrapped.abs() < min_wrapped.abs() {
        angle + max_wrapped
    } else {
        angle + min_wrapped
    }
}
pub fn rotlimit_evaluate(con: &BConstraint, cob: &mut ConstraintOb) {
    let ConstraintData::RotLimit(data) = &con.data else { return };
    mat4_orthogonalize_stable(&mut cob.matrix, 1, false);
    if data.flag & (LIMIT_XROT | LIMIT_YROT | LIMIT_ZROT) == 0 {
        return;
    }
    let rot_order = if data.euler_order != 0 { data.euler_order } else { cob.rot_order };
    let loc = col3(&cob.matrix, 3);
    let size = mat4_to_size(&cob.matrix);
    let mut eul = mat4_to_eul_order(&cob.matrix, rot_order);
    let mins = [data.xmin, data.ymin, data.zmin];
    let maxs = [data.xmax, data.ymax, data.zmax];
    for i in 0..3 {
        if data.flag & (1 << i) != 0 {
            eul[i] = if data.flag & LIMIT_ROT_LEGACY_BEHAVIOR != 0 {
                eul[i].clamp(mins[i], maxs[i])
            } else {
                clamp_angle(eul[i], mins[i], maxs[i])
            };
        }
    }
    cob.matrix = loc_eul_size_to_mat4(loc, eul, size, rot_order);
}
pub fn sizelimit_evaluate(con: &BConstraint, cob: &mut ConstraintOb) {
    let ConstraintData::SizeLimit(data) = &con.data else { return };
    let obsize = mat4_to_size(&cob.matrix);
    let mut size = obsize;
    let mins = [data.xmin, data.ymin, data.zmin];
    let maxs = [data.xmax, data.ymax, data.zmax];
    for i in 0..3 {
        if data.flag & (1 << (2 * i)) != 0 {
            size[i] = size[i].max(mins[i]);
        }
        if data.flag & (1 << (2 * i + 1)) != 0 {
            size[i] = size[i].min(maxs[i]);
        }
    }
    for i in 0..3 {
        if obsize[i] != 0.0 {
            let c = v3_scale(col3(&cob.matrix, i), size[i] / obsize[i]);
            set_col3(&mut cob.matrix, i, c);
        }
    }
}

pub fn loclike_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::LocLike(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let offset = if data.flag & (1 << 7) != 0 { col3(&cob.matrix, 3) } else { [0.0; 3] };
    for i in 0..3 {
        if data.flag & (1 << i) != 0 {
            cob.matrix[3][i] = ct.matrix[3][i];
            if data.flag & (1 << (4 + i)) != 0 {
                cob.matrix[3][i] *= -1.0;
            }
            cob.matrix[3][i] += offset[i];
        }
    }
}
pub fn rotlike_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::RotLike(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let (loc, oldrot, size) = mat4_to_loc_rot_size(&cob.matrix);
    let rot_order = if data.euler_order != 0 { data.euler_order } else { cob.rot_order };
    let obeul = mat4_to_eul_order(&cob.matrix, rot_order);
    let mut mat = ct.matrix;
    mat4_orthogonalize_stable(&mut mat, 1, true);
    let mut eul = mat4_to_compatible_eul_order(&mat, obeul, rot_order);
    let legacy_offset = data.mix_mode == 1;
    let defeul = if matches!(data.mix_mode, 0 | 1) { obeul } else { [0.0; 3] };
    for i in 0..3 {
        if data.flag & (1 << i) == 0 {
            eul[i] = defeul[i];
        } else {
            if legacy_offset {
                eul[i] += obeul[i];
            }
            if data.flag & (1 << (4 + i)) != 0 {
                eul[i] *= -1.0;
            }
        }
    }
    if data.mix_mode == 2 {
        // ROTLIKE_MIX_ADD
        eul = v3_add(eul, obeul);
    }
    let mut newrot = eul_to_mat3_order(eul, rot_order);
    match data.mix_mode {
        3 => newrot = mat3_mul(&newrot, &oldrot), // BEFORE
        4 => newrot = mat3_mul(&oldrot, &newrot), // AFTER
        _ => {}
    }
    cob.matrix = loc_rot_size_to_mat4(loc, &newrot, size);
}
pub fn sizelike_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::SizeLike(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let obsize = mat4_to_size(&cob.matrix);
    let uniform = data.flag & (1 << 5) != 0;
    let mut size = if uniform {
        let all_axes = 0b111;
        let total = if data.flag & all_axes == all_axes {
            mat4_volume_scale(&ct.matrix).abs()
        } else {
            let s = mat4_to_size(&ct.matrix);
            let mut total = 1.0f32;
            for i in 0..3 {
                if data.flag & (1 << i) != 0 {
                    total *= s[i];
                }
            }
            total
        };
        [total.cbrt(); 3]
    } else {
        mat4_to_size(&ct.matrix)
    };
    for s in size.iter_mut() {
        *s = s.powf(data.power);
    }
    if data.flag & (1 << 3) != 0 {
        // SIZELIKE_OFFSET
        if data.flag & (1 << 4) != 0 {
            for i in 0..3 {
                size[i] *= obsize[i];
            }
        } else {
            for i in 0..3 {
                size[i] += obsize[i] - 1.0;
            }
        }
    }
    for i in 0..3 {
        if (data.flag & ((1 << i) | (1 << 5))) != 0 && obsize[i] != 0.0 {
            let c = v3_scale(col3(&cob.matrix, i), size[i] / obsize[i]);
            set_col3(&mut cob.matrix, i, c);
        }
    }
}
fn combine_mix(cob: &mut ConstraintOb, target_mat: Mat4, mix_mode: i32, kind: &str) {
    // Shared mix-mode numbering differs per constraint; caller maps.
    let _ = kind;
    cob.matrix = match mix_mode {
        0 => target_mat,                                        // replace/full-after handled by caller mapping
        1 => mat4_mul(&target_mat, &cob.matrix),                // before full
        2 => mat4_mul(&cob.matrix, &target_mat),                // after full
        3 => mat4_mul_aligned_scale(&target_mat, &cob.matrix),  // before
        4 => mat4_mul_aligned_scale(&cob.matrix, &target_mat),  // after
        5 => mat4_mul_split_channels(&target_mat, &cob.matrix), // before split
        6 => mat4_mul_split_channels(&cob.matrix, &target_mat), // after split
        _ => cob.matrix,
    };
}
pub fn translike_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::TransLike(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let mut target_mat = ct.matrix;
    if data.flag & 1 != 0 {
        mat4_orthogonalize_stable(&mut target_mat, 1, false);
    }
    // TRANSLIKE mix: 0 replace,1 before,2 after,3 before-split,4 after-split,
    // 5 before-full,6 after-full -> combine_mix mapping.
    let mapped = match data.mix_mode {
        0 => 0,
        1 => 3,
        2 => 4,
        3 => 5,
        4 => 6,
        5 => 1,
        6 => 2,
        _ => -1,
    };
    combine_mix(cob, target_mat, mapped, "translike");
}
pub fn samevolume_evaluate(con: &BConstraint, cob: &mut ConstraintOb) {
    let ConstraintData::SameVolume(data) = &con.data else { return };
    let obsize = mat4_to_size(&cob.matrix);
    let free = data.free_axis.clamp(0, 2) as usize;
    let total_scale = match data.mode {
        0 => obsize[0] * obsize[1] * obsize[2],       // STRICT
        1 => obsize[free].powi(3),                    // UNIFORM
        _ => obsize[free],                            // SINGLE_AXIS
    };
    let fac = if total_scale != 0.0 {
        (data.volume / total_scale).sqrt()
    } else {
        1.0
    };
    for i in 0..3 {
        if i != free {
            let c = v3_scale(col3(&cob.matrix, i), fac);
            set_col3(&mut cob.matrix, i, c);
        }
    }
}

/// Armature constraint: weighted blend of target bone matrices.
/// Envelope/b-bone weighting is precomputed into target weights by the
/// caller (upstream `armdef_accumulate_bone`); matrix/dual-quat blending
/// and application are ported.
pub fn armature_evaluate(
    con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget],
) {
    let ConstraintData::Armature(data) = &con.data else { return };
    let use_quat = data.flag & CONSTRAINT_ARMATURE_QUATERNION != 0;
    let mut sum_mat = [[0.0f32; 4]; 4];
    let mut sum_dq = [0.0f32; 8];
    let mut weight = 0.0f32;
    for ct in targets {
        if ct.weight <= 0.0 {
            continue;
        }
        if !ct.is_valid() {
            return;
        }
        weight += ct.weight;
        if use_quat {
            let (loc, rot, _size) = mat4_to_loc_rot_size(&ct.matrix);
            let q = mat3_normalized_to_quat(&mat3_normalize(&rot));
            // Dual part: 0.5 * t_quat * q.
            let tq = [0.0, loc[0], loc[1], loc[2]];
            let dq = quat_mul(tq, q);
            let sign = if sum_dq[0] * q[0] + sum_dq[1] * q[1] + sum_dq[2] * q[2]
                + sum_dq[3] * q[3]
                < 0.0
            {
                -1.0
            } else {
                1.0
            };
            for i in 0..4 {
                sum_dq[i] += sign * ct.weight * q[i];
                sum_dq[4 + i] += sign * ct.weight * 0.5 * dq[i];
            }
        } else {
            for c in 0..4 {
                for r in 0..4 {
                    sum_mat[c][r] += ct.weight * ct.matrix[c][r];
                }
            }
        }
    }
    if weight > 0.0 {
        let blend = if use_quat {
            // normalize_dq + dquat_to_mat4.
            let qlen = (sum_dq[0].powi(2) + sum_dq[1].powi(2) + sum_dq[2].powi(2)
                + sum_dq[3].powi(2))
            .sqrt();
            if qlen == 0.0 {
                return;
            }
            let q = [
                sum_dq[0] / qlen,
                sum_dq[1] / qlen,
                sum_dq[2] / qlen,
                sum_dq[3] / qlen,
            ];
            let dq = [
                sum_dq[4] / qlen,
                sum_dq[5] / qlen,
                sum_dq[6] / qlen,
                sum_dq[7] / qlen,
            ];
            // t = 2 * dq * conj(q), vector part.
            let t = quat_mul(dq, [q[0], -q[1], -q[2], -q[3]]);
            let mut m = mat4_from_mat3(&quat_to_mat3(q));
            m[3] = [2.0 * t[1], 2.0 * t[2], 2.0 * t[3], 1.0];
            m
        } else {
            let mut m = sum_mat;
            for c in 0..4 {
                for r in 0..4 {
                    m[c][r] /= weight;
                }
            }
            m
        };
        cob.matrix = mat4_mul(&blend, &cob.matrix);
    }
}

/// `actcon_get_tarmat` frame mapping: target channel value -> action frame
/// in [start, end]. Returns None when the range is degenerate.
pub fn action_constraint_frame(data: &ActionData, target_value: f32) -> Option<f32> {
    let range = data.max - data.min;
    if range == 0.0 {
        return None;
    }
    let fac = (target_value - data.min) / range;
    Some(data.start as f32 + fac * (data.end - data.start) as f32)
}
pub fn action_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::Action(data) = &con.data else { return };
    let ct = targets.first();
    let valid = ct.map(|c| c.is_valid()).unwrap_or(false);
    if valid || data.flag & ACTCON_USE_EVAL_TIME != 0 {
        let Some(ct) = ct else { return };
        // ACTCON mix: 6 replace,0 after-full,3 before-full,1 after,2 before,
        // 4 after-split,5 before-split.
        let mapped = match data.mix_mode {
            6 => 0,
            3 => 1,
            0 => 2,
            2 => 3,
            1 => 4,
            5 => 5,
            4 => 6,
            _ => -1,
        };
        combine_mix(cob, ct.matrix, mapped, "action");
    }
}

pub fn locktrack_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::LockTrack(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let lock = data.lockflag.clamp(0, 2) as usize;
    let track = data.trackflag.clamp(0, 5);
    let track_axis = (track % 3) as usize;
    if track_axis == lock {
        return; // upstream: identity totmat, then heading block (no-op-ish)
    }
    let vec = v3_sub(col3(&ct.matrix, 3), col3(&cob.matrix, 3));
    let lock_vec = col3(&cob.matrix, lock);
    let proj = v3_project(vec, lock_vec);
    let mut track_vec = v3_normalize(v3_sub(vec, proj)).0;
    if track > 2 {
        track_vec = v3_neg(track_vec);
    }
    let mut totmat = MAT3_IDENTITY;
    totmat[lock] = v3_normalize(lock_vec).0;
    totmat[track_axis] = track_vec;
    let third = 3 - lock - track_axis;
    // Cross order preserving handedness: axis_i = axis_j x axis_k cyclic.
    totmat[third] = if (lock + 1) % 3 == track_axis {
        v3_cross(totmat[lock], totmat[track_axis])
    } else {
        v3_cross(totmat[track_axis], totmat[lock])
    };
    // Heading block: totmat = totmat * inverse(normalized current rot).
    let cur = mat3_normalize(&mat3_from_mat4(&cob.matrix));
    if let Some(inv) = mat3_invert(&cur) {
        totmat = mat3_mul(&totmat, &inv);
    }
    if mat3_det(&totmat) == 0.0 {
        totmat = MAT3_IDENTITY;
    }
    cob.matrix = mat4_mul(&mat4_from_mat3(&totmat), &cob.matrix);
}

pub fn distlimit_evaluate(
    con: &mut BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget],
) {
    let Some(ct) = first_valid(targets) else { return };
    let target_loc = col3(&ct.matrix, 3);
    let ConstraintData::DistLimit(data) = &mut con.data else { return };
    let dist = v3_len(v3_sub(col3(&cob.matrix, 3), target_loc));
    if data.dist == 0.0 {
        data.dist = dist;
    }
    let mut clamp_surf = false;
    let mut sfac = 1.0f32;
    match data.mode {
        LIMITDIST_OUTSIDE => {
            if dist <= data.dist {
                clamp_surf = true;
                if dist != 0.0 {
                    sfac = data.dist / dist;
                }
            }
        }
        LIMITDIST_INSIDE => {
            if dist >= data.dist {
                clamp_surf = true;
                if dist != 0.0 {
                    sfac = data.dist / dist;
                }
            } else if data.flag & LIMITDIST_USESOFT != 0 && dist >= data.dist - data.soft {
                sfac = data.soft * (1.0 - (-(dist - data.dist) / data.soft).exp()) + data.dist;
                if dist != 0.0 {
                    sfac /= dist;
                }
                clamp_surf = true;
            }
        }
        _ => {
            if (dist - data.dist).abs() > f32::EPSILON {
                clamp_surf = true;
                if dist != 0.0 {
                    sfac = data.dist / dist;
                }
            }
        }
    }
    if clamp_surf {
        let loc = v3_interp(target_loc, col3(&cob.matrix, 3), sfac);
        cob.matrix[3] = [loc[0], loc[1], loc[2], 1.0];
    }
}

pub fn stretchto_evaluate(
    con: &mut BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget],
) {
    let Some(ct) = first_valid(targets) else { return };
    let target_loc = col3(&ct.matrix, 3);
    let ConstraintData::StretchTo(data) = &mut con.data else { return };
    if data.plane == SWING_Y {
        mat4_orthogonalize_stable(&mut cob.matrix, 1, false);
    }
    let mut size = mat4_normalize_ex(&mut cob.matrix);
    let xx = col3(&cob.matrix, 0);
    let zz = col3(&cob.matrix, 2);
    let vec_raw = v3_sub(target_loc, col3(&cob.matrix, 3));
    let (vec, mut dist) = v3_normalize(vec_raw);
    dist = if size[1] != 0.0 { dist / size[1] } else { 0.0 };
    if data.orglength == 0.0 {
        data.orglength = dist;
    }
    if data.orglength == 0.0 || dist == 0.0 {
        return;
    }
    let mut scale = [1.0f32; 3];
    scale[1] = dist / data.orglength;
    let mut bulge = (data.orglength / dist).powf(data.bulge);
    if bulge > 1.0 && data.flag & STRETCHTOCON_USE_BULGE_MAX != 0 {
        let bulge_max = data.bulge_max.max(1.0);
        let hard = bulge.min(bulge_max);
        let range = bulge_max - 1.0;
        let scale_fac = if range > 0.0 { 1.0 / range } else { 0.0 };
        let soft = 1.0 + range * ((bulge - 1.0) * scale_fac).atan() / std::f32::consts::FRAC_PI_2;
        bulge = hard + (soft - hard) * data.bulge_smooth;
    }
    if bulge < 1.0 && data.flag & STRETCHTOCON_USE_BULGE_MIN != 0 {
        let bulge_min = data.bulge_min.clamp(0.0, 1.0);
        let hard = bulge.max(bulge_min);
        let range = 1.0 - bulge_min;
        let scale_fac = if range > 0.0 { 1.0 / range } else { 0.0 };
        let soft = 1.0 - range * ((1.0 - bulge) * scale_fac).atan() / std::f32::consts::FRAC_PI_2;
        bulge = hard + (soft - hard) * data.bulge_smooth;
    }
    match data.volmode {
        VOLUME_XZ => {
            scale[0] = bulge.sqrt();
            scale[2] = scale[0];
        }
        VOLUME_X => {
            scale[0] = bulge;
            scale[2] = 1.0;
        }
        VOLUME_Z => {
            scale[0] = 1.0;
            scale[2] = bulge;
        }
        NO_VOLUME => {
            scale[0] = 1.0;
            scale[2] = 1.0;
        }
        _ => return,
    }
    for i in 0..3 {
        size[i] *= scale[i];
    }
    match data.plane {
        SWING_Y => damptrack_do_transform(&mut cob.matrix, vec, TRACK_Y),
        PLANE_X => {
            set_col3(&mut cob.matrix, 1, vec);
            let orth = v3_normalize(v3_cross(xx, vec)).0;
            set_col3(&mut cob.matrix, 2, orth);
            let new_x = v3_normalize(v3_cross(vec, orth)).0;
            set_col3(&mut cob.matrix, 0, new_x);
        }
        PLANE_Z => {
            set_col3(&mut cob.matrix, 1, vec);
            let orth = v3_normalize(v3_cross(zz, vec)).0;
            set_col3(&mut cob.matrix, 0, v3_neg(orth));
            let new_z = v3_normalize(v3_cross(vec, orth)).0;
            set_col3(&mut cob.matrix, 2, new_z);
        }
        _ => {}
    }
    mat4_rescale(&mut cob.matrix, size);
}

pub fn minmax_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::MinMax(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let mut obmat = cob.matrix;
    let mut tarmat = ct.matrix;
    if data.flag & MINMAX_USEROT != 0 {
        obmat = mat4_mul(&mat4_invert(&tarmat), &obmat);
        tarmat = MAT4_IDENTITY;
    }
    let (val1, val2, index) = match data.minmaxflag {
        TRACK_Z => (tarmat[3][2], obmat[3][2] - data.offset, 2),
        TRACK_Y => (tarmat[3][1], obmat[3][1] - data.offset, 1),
        TRACK_X => (tarmat[3][0], obmat[3][0] - data.offset, 0),
        TRACK_NZ => (obmat[3][2] - data.offset, tarmat[3][2], 2),
        TRACK_NY => (obmat[3][1] - data.offset, tarmat[3][1], 1),
        TRACK_NX => (obmat[3][0] - data.offset, tarmat[3][0], 0),
        _ => return,
    };
    // Negative axes already swapped val1/val2 above (ceiling vs floor).
    if val1 > val2 {
        obmat[3][index] = tarmat[3][index] + data.offset;
        if data.flag & MINMAX_USEROT != 0 {
            cob.matrix = mat4_mul(&ct.matrix, &obmat);
        } else {
            cob.matrix[3] = obmat[3];
        }
    }
}

/// `clampto_evaluate` curvetime computation (path sampling via env).
pub fn clampto_curvetime(
    data: &ClampToData, own_loc: Vec3, curve_min: Vec3, curve_max: Vec3,
) -> f32 {
    let clamp_axis = if data.flag == CLAMPTO_AUTO {
        let size = v3_sub(curve_max, curve_min);
        if size[2] > size[0] && size[2] > size[1] {
            2
        } else if size[1] > size[0] && size[1] > size[2] {
            1
        } else {
            0
        }
    } else {
        (data.flag - 1).clamp(0, 2) as usize
    };
    let len = curve_max[clamp_axis] - curve_min[clamp_axis];
    if data.flag2 & CLAMPTO_CYCLIC != 0 {
        if len.abs() <= f32::EPSILON {
            return 0.0;
        }
        if own_loc[clamp_axis] < curve_min[clamp_axis] {
            let offset =
                curve_min[clamp_axis] - ((curve_min[clamp_axis] - own_loc[clamp_axis]) / len).ceil() * len;
            (own_loc[clamp_axis] - offset) / len
        } else if own_loc[clamp_axis] > curve_max[clamp_axis] {
            let offset = curve_max[clamp_axis]
                + ((own_loc[clamp_axis] - curve_max[clamp_axis]) / len) as i32 as f32 * len;
            (own_loc[clamp_axis] - offset) / len
        } else {
            (own_loc[clamp_axis] - curve_min[clamp_axis]) / len
        }
    } else if own_loc[clamp_axis] <= curve_min[clamp_axis] {
        0.0
    } else if own_loc[clamp_axis] >= curve_max[clamp_axis] {
        1.0
    } else if len.abs() > f32::EPSILON {
        (own_loc[clamp_axis] - curve_min[clamp_axis]) / len
    } else {
        0.0
    }
}
pub fn clampto_evaluate(
    env: &ConstraintEnv,
    con: &BConstraint,
    cob: &mut ConstraintOb,
    targets: &[ConstraintTarget],
) {
    let ConstraintData::ClampTo(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let tar = ct.tar.unwrap();
    let Some(info) = env.objects.get(&tar) else { return };
    if info.ob_type != OB_CURVES_LEGACY {
        return;
    }
    let mut target_loc = [0.0; 3];
    if let (Some(path), Some(where_on_path)) = (&info.path, &env.where_on_path) {
        let curvetime = clampto_curvetime(
            data,
            col3(&cob.matrix, 3),
            path.bounds_min,
            path.bounds_max,
        );
        if let Some((vec, _, _)) = where_on_path(tar, curvetime) {
            let mut totmat = MAT4_IDENTITY;
            totmat[3] = [vec[0], vec[1], vec[2], 1.0];
            target_loc = col3(&mat4_mul(&info.object_to_world, &totmat), 3);
        }
    }
    cob.matrix[3] = [target_loc[0], target_loc[1], target_loc[2], 1.0];
}

pub fn transform_evaluate(
    con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget],
) {
    let ConstraintData::Transform(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let (mut dvec, from_min, from_max) = match data.from {
        TRANS_SCALE => {
            let mut s = mat4_to_size(&ct.matrix);
            if mat4_is_negative(&ct.matrix) {
                s = v3_neg(s);
            }
            (s, data.from_min_scale, data.from_max_scale)
        }
        TRANS_ROTATION => (
            mat4_to_eul_order(&ct.matrix, cob.rot_order),
            data.from_min_rot,
            data.from_max_rot,
        ),
        _ => (col3(&ct.matrix, 3), data.from_min, data.from_max),
    };
    let rot_order = if data.to == TRANS_ROTATION && data.to_euler_order != 0 {
        data.to_euler_order
    } else {
        cob.rot_order
    };
    let (mut loc, mut rot, mut size) = mat4_to_loc_rot_size(&cob.matrix);
    let mut sval = [0.0f32; 3];
    for i in 0..3 {
        if !data.expo {
            // CLAMP with possibly inverted range: upstream CLAMP macro
            // assumes min<max; guard accordingly.
            let (lo, hi) = if from_min[i] <= from_max[i] {
                (from_min[i], from_max[i])
            } else {
                (from_max[i], from_min[i])
            };
            dvec[i] = dvec[i].clamp(lo, hi);
        }
        sval[i] = if from_max[i] - from_min[i] != 0.0 {
            (dvec[i] - from_min[i]) / (from_max[i] - from_min[i])
        } else {
            0.0
        };
    }
    let mapped = |i: usize| sval[data.map[i].clamp(0, 2) as usize];
    match data.to {
        TRANS_SCALE => {
            let mut newsize = [0.0; 3];
            for i in 0..3 {
                newsize[i] =
                    data.to_min_scale[i] + mapped(i) * (data.to_max_scale[i] - data.to_min_scale[i]);
            }
            if data.mix_mode_scale == 1 {
                for i in 0..3 {
                    size[i] *= newsize[i];
                }
            } else {
                size = newsize;
            }
        }
        TRANS_ROTATION => {
            let mut neweul = [0.0; 3];
            for i in 0..3 {
                neweul[i] =
                    data.to_min_rot[i] + mapped(i) * (data.to_max_rot[i] - data.to_min_rot[i]);
            }
            match data.mix_mode_rot {
                1 => rot = eul_to_mat3_order(neweul, rot_order), // REPLACE
                2 => rot = mat3_mul(&eul_to_mat3_order(neweul, rot_order), &rot), // BEFORE
                3 => rot = mat3_mul(&rot, &eul_to_mat3_order(neweul, rot_order)), // AFTER
                _ => {
                    let oldeul = mat3_to_eul_order(&rot, rot_order);
                    rot = eul_to_mat3_order(v3_add(neweul, oldeul), rot_order);
                }
            }
        }
        _ => {
            let mut newloc = [0.0; 3];
            for i in 0..3 {
                newloc[i] = data.to_min[i] + mapped(i) * (data.to_max[i] - data.to_min[i]);
            }
            if data.mix_mode_loc == 1 {
                loc = newloc;
            } else {
                loc = v3_add(loc, newloc);
            }
        }
    }
    cob.matrix = loc_rot_size_to_mat4(loc, &rot, size);
}

pub fn shrinkwrap_evaluate(cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    if let Some(ct) = first_valid(targets) {
        cob.matrix = ct.matrix;
    }
}

/// `damptrack_do_transform`.
pub fn damptrack_do_transform(matrix: &mut Mat4, tarvec_in: Vec3, track_axis: i32) {
    let (tarvec, len) = v3_normalize(tarvec_in);
    if len == 0.0 {
        return;
    }
    let track_axis = track_axis.clamp(0, 5);
    let mut obvec = mat4_mul_dir(matrix, TRACK_DIR_VECS[track_axis as usize]);
    let (n, nlen) = v3_normalize(obvec);
    obvec = if nlen == 0.0 { TRACK_DIR_VECS[track_axis as usize] } else { n };
    let obloc = col3(matrix, 3);
    let mut raxis = v3_cross(obvec, tarvec);
    let mut rangle = v3_dot(obvec, tarvec).clamp(-1.0, 1.0).acos();
    let (axis_n, norm) = v3_normalize(raxis);
    raxis = axis_n;
    if norm < f32::EPSILON {
        if rangle.abs() < std::f32::consts::PI - 0.01 {
            return;
        }
        rangle = std::f32::consts::PI;
        let tmpvec = mat4_mul_dir(matrix, TRACK_DIR_VECS[((track_axis + 1) % 6) as usize]);
        raxis = v3_cross(obvec, tmpvec);
        let (n2, l2) = v3_normalize(raxis);
        if l2 == 0.0 {
            return;
        }
        raxis = n2;
    } else if norm < 0.1 {
        rangle = if rangle > std::f32::consts::FRAC_PI_2 {
            std::f32::consts::PI - norm.asin()
        } else {
            norm.asin()
        };
    }
    let rmat = axis_angle_to_mat3(raxis, rangle);
    *matrix = mat4_mul(&mat4_from_mat3(&rmat), matrix);
    matrix[3] = [obloc[0], obloc[1], obloc[2], 1.0];
}
pub fn damptrack_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::DampTrack(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let tarvec = v3_sub(col3(&ct.matrix, 3), col3(&cob.matrix, 3));
    damptrack_do_transform(&mut cob.matrix, tarvec, data.trackflag.clamp(0, 5));
}

pub fn pivot_evaluate(con: &BConstraint, cob: &mut ConstraintOb, targets: &[ConstraintTarget]) {
    let ConstraintData::Pivot(data) = &con.data else { return };
    let rot_axis = data.rot_axis.clamp(PIVOTCON_AXIS_NONE, 5);
    if rot_axis != PIVOTCON_AXIS_NONE {
        let rot = mat4_to_eul_order(&cob.matrix, cob.rot_order);
        if rot_axis < PIVOTCON_AXIS_X {
            if rot[rot_axis as usize] > 0.0 {
                return;
            }
        } else if rot[(rot_axis - PIVOTCON_AXIS_X) as usize] < 0.0 {
            return;
        }
    }
    let mut pivot = if let Some(ct) = first_valid(targets) {
        v3_add(col3(&ct.matrix, 3), data.offset)
    } else if data.flag & PIVOTCON_FLAG_OFFSET_ABS == 0 {
        v3_add(col3(&cob.matrix, 3), data.offset)
    } else {
        data.offset
    };
    let rot_mat = mat3_normalize(&mat3_from_mat4(&cob.matrix));
    let (axis, angle) = mat3_to_axis_angle(&rot_mat);
    if angle != 0.0 {
        let vec = v3_sub(pivot, col3(&cob.matrix, 3));
        let dvec = v3_project(vec, axis);
        pivot = v3_sub(pivot, dvec);
    }
    let vec = v3_sub(col3(&cob.matrix, 3), pivot);
    let vec = mat3_mul_vec(&rot_mat, vec);
    let loc = v3_add(pivot, vec);
    cob.matrix[3] = [loc[0], loc[1], loc[2], 1.0];
}

/// Follow-track / camera-solver / object-solver / transform-cache:
/// external matrix supplied via env (tracking reconstruction / cache read).
pub fn external_matrix_evaluate(
    env: &ConstraintEnv,
    con: &BConstraint,
    cob: &mut ConstraintOb,
    targets: &[ConstraintTarget],
) {
    match &con.data {
        ConstraintData::CameraSolver(_) => {
            if let Some(mat) = env.external_matrix {
                cob.matrix = mat4_mul(&cob.matrix, &mat);
            }
        }
        ConstraintData::ObjectSolver(data) => {
            if let Some(mat) = env.external_matrix {
                let mut m = mat4_mul(&mat, &data.invmat);
                if data.flag & OBJECTSOLVER_SET_INVERSE != 0 {
                    m = mat4_mul(&m, &cob.matrix);
                }
                cob.matrix = m;
            }
        }
        ConstraintData::FollowTrack(_) => {
            if let Some(ct) = first_valid(targets) {
                cob.matrix = ct.matrix;
            } else if let Some(mat) = env.external_matrix {
                cob.matrix = mat;
            }
        }
        ConstraintData::TransformCache(_) => {
            if let Some(mat) = env.external_matrix {
                cob.matrix = mat;
            }
        }
        _ => {}
    }
}

/// Geometry-attribute evaluate: target matrix already sampled; channel
/// selection + mix modes ported.
pub fn geometry_attribute_evaluate(
    env: &ConstraintEnv,
    con: &BConstraint,
    cob: &mut ConstraintOb,
    targets: &[ConstraintTarget],
) {
    let ConstraintData::GeometryAttribute(data) = &con.data else { return };
    let Some(ct) = first_valid(targets) else { return };
    let mut target_mat = cob.matrix;
    let (prev_loc, prev_rot, prev_size) = mat4_to_loc_rot_size(&target_mat);
    let (next_loc, next_rot, next_size) = mat4_to_loc_rot_size(&ct.matrix);
    match data.data_type {
        CON_ATTRIBUTE_VECTOR => {
            target_mat = loc_rot_size_to_mat4(next_loc, &prev_rot, prev_size);
        }
        CON_ATTRIBUTE_QUATERNION => {
            target_mat = loc_rot_size_to_mat4(prev_loc, &next_rot, prev_size);
        }
        CON_ATTRIBUTE_4X4MATRIX => {
            if data.flags & 0b111 == 0b111 {
                target_mat = ct.matrix;
            } else {
                let loc = if data.flags & 1 != 0 { next_loc } else { prev_loc };
                let rot = if data.flags & 2 != 0 { next_rot } else { prev_rot };
                let size = if data.flags & 4 != 0 { next_size } else { prev_size };
                target_mat = loc_rot_size_to_mat4(loc, &rot, size);
            }
        }
        _ => {}
    }
    // MIX: 0 replace, 1 before-full, 2 after-full, 3 before-split, 4 after-split
    let mapped = match data.mix_mode {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 5,
        4 => 6,
        _ => -1,
    };
    combine_mix(cob, target_mat, mapped, "attribute");
    if data.apply_target_transform {
        if let Some(info) = ct.tar.and_then(|id| env.objects.get(&id)) {
            cob.matrix = mat4_mul(&info.object_to_world, &cob.matrix);
        }
    }
}

/// Dispatch `evaluate_constraint`.
pub fn constraint_evaluate(
    env: &ConstraintEnv,
    con: &mut BConstraint,
    cob: &mut ConstraintOb,
    targets: &[ConstraintTarget],
) {
    use ConstraintType as T;
    match con.con_type {
        T::ChildOf => childof_evaluate(env, con, cob, targets),
        T::TrackTo => trackto_evaluate(con, cob, targets),
        T::FollowPath => followpath_evaluate(con, cob, targets),
        T::RotLimit => rotlimit_evaluate(con, cob),
        T::LocLimit => loclimit_evaluate(con, cob),
        T::SizeLimit => sizelimit_evaluate(con, cob),
        T::RotLike => rotlike_evaluate(con, cob, targets),
        T::LocLike => loclike_evaluate(con, cob, targets),
        T::SizeLike => sizelike_evaluate(con, cob, targets),
        T::Action => action_evaluate(con, cob, targets),
        T::LockTrack => locktrack_evaluate(con, cob, targets),
        T::DistLimit => distlimit_evaluate(con, cob, targets),
        T::StretchTo => stretchto_evaluate(con, cob, targets),
        T::MinMax => minmax_evaluate(con, cob, targets),
        T::ClampTo => clampto_evaluate(env, con, cob, targets),
        T::Transform => transform_evaluate(con, cob, targets),
        T::Shrinkwrap => shrinkwrap_evaluate(cob, targets),
        T::DampTrack => damptrack_evaluate(con, cob, targets),
        T::TransLike => translike_evaluate(con, cob, targets),
        T::SameVolume => samevolume_evaluate(con, cob),
        T::Pivot => pivot_evaluate(con, cob, targets),
        T::Armature => armature_evaluate(con, cob, targets),
        T::GeometryAttribute => geometry_attribute_evaluate(env, con, cob, targets),
        T::FollowTrack | T::CameraSolver | T::ObjectSolver | T::TransformCache => {
            external_matrix_evaluate(env, con, cob, targets)
        }
        T::Null | T::Kinematic | T::SplineIk => {}
    }
}

/* ================= target matrix dispatch + solve ================= */

/// `get_target_matrix` dispatch.
pub fn constraint_get_target_matrix(
    env: &ConstraintEnv,
    con: &BConstraint,
    cob: Option<&ConstraintOb>,
    ct: &mut ConstraintTarget,
) -> bool {
    use ConstraintType as T;
    match con.con_type {
        T::FollowPath => followpath_get_tarmat(env, con, ct),
        T::ClampTo => {
            // clampto_get_tarmat: identity; evaluate does the work.
            if !ct.is_valid() {
                ct.matrix = MAT4_IDENTITY;
                return false;
            }
            ct.matrix = MAT4_IDENTITY;
            true
        }
        T::Action => {
            ct.matrix = env.action_matrix.unwrap_or(MAT4_IDENTITY);
            env.action_matrix.is_some()
                || matches!(&con.data, ConstraintData::Action(d) if d.flag & ACTCON_USE_EVAL_TIME != 0)
        }
        T::Shrinkwrap | T::GeometryAttribute | T::FollowTrack => {
            if !ct.is_valid() && env.external_matrix.is_none() {
                ct.matrix = MAT4_IDENTITY;
                return false;
            }
            ct.matrix = env.external_matrix.unwrap_or(MAT4_IDENTITY);
            true
        }
        T::Armature => {
            // armdef_get_tarmat: bone matrix; evaluate blends with weights.
            default_get_tarmat(env, con, cob, ct, false)
        }
        T::TransLike | T::ChildOf => default_get_tarmat(env, con, cob, ct, true),
        _ => default_get_tarmat(env, con, cob, ct, false),
    }
}

/// `BKE_constraint_targets_for_solving_get`.
pub fn constraint_targets_for_solving_get(
    env: &ConstraintEnv,
    con: &BConstraint,
    cob: &ConstraintOb,
) -> Vec<ConstraintTarget> {
    let mut targets = constraint_get_targets(env, con);
    for ct in targets.iter_mut() {
        constraint_get_target_matrix(env, con, Some(cob), ct);
    }
    targets
}

/// `BKE_constraint_target_matrix_get` (single target by index).
pub fn constraint_target_matrix_get(
    env: &ConstraintEnv,
    con: &BConstraint,
    index: usize,
    owner: Option<u64>,
) -> Mat4 {
    let Some(info) = constraint_typeinfo_get(con) else {
        return MAT4_IDENTITY;
    };
    if !info.has_targets {
        return MAT4_IDENTITY;
    }
    let mut cob = ConstraintOb::default();
    cob.ob = owner;
    if let Some(info_ob) = owner.and_then(|id| env.objects.get(&id)) {
        cob.matrix = info_ob.object_to_world;
        cob.startmat = cob.matrix;
    }
    constraint_custom_object_space_init(env, &mut cob, con);
    let mut targets = constraint_get_targets(env, con);
    if let Some(ct) = targets.get_mut(index) {
        constraint_get_target_matrix(env, con, Some(&cob), ct);
        return ct.matrix;
    }
    MAT4_IDENTITY
}

/// `BKE_constraints_solve`.
pub fn constraints_solve(
    env: &ConstraintEnv,
    conlist: &mut [BConstraint],
    cob: &mut ConstraintOb,
    _ctime: f32,
) {
    for con in conlist.iter_mut() {
        let Some(info) = constraint_typeinfo_get(con) else { continue };
        if !constraint_has_influence(con) {
            continue;
        }
        if !info.has_evaluate {
            continue;
        }
        let enf = con.enforce;
        constraint_custom_object_space_init(env, cob, con);
        let oldmat = cob.matrix;
        let ownspace = con.ownspace;
        let cob_snapshot = cob.clone();
        constraint_mat_convertspace(
            env,
            cob.ob,
            cob.pchan.as_deref(),
            Some(&cob_snapshot),
            &mut cob.matrix,
            ConstraintSpace::World,
            ownspace,
            false,
        );
        let targets = constraint_targets_for_solving_get(env, con, cob);
        constraint_evaluate(env, con, cob, &targets);
        // flush with no_copy=true: nothing to write back.
        if con.flag & con_flag::SPACEONCE == 0 {
            let cob_snapshot = cob.clone();
            constraint_mat_convertspace(
                env,
                cob.ob,
                cob.pchan.as_deref(),
                Some(&cob_snapshot),
                &mut cob.matrix,
                ownspace,
                ConstraintSpace::World,
                false,
            );
        }
        if enf < 1.0 {
            let solution = cob.matrix;
            cob.matrix = mat4_interp(&oldmat, &solution, enf);
        }
    }
}

/* ================= list operations ================= */

pub fn constraints_free(list: &mut Vec<BConstraint>) { list.clear(); }
pub fn constraint_remove(list: &mut Vec<BConstraint>, index: usize) -> bool {
    if index < list.len() {
        list.remove(index);
        true
    } else {
        false
    }
}
/// `BKE_constraint_add_for_object` / `_for_pose` (list append + unique name).
pub fn constraint_add(
    list: &mut Vec<BConstraint>, name: Option<&str>, con_type: ConstraintType,
) -> usize {
    let mut con = BConstraint::new(name, con_type);
    constraint_unique_name(&mut con, list);
    list.push(con);
    list.len() - 1
}
pub fn constraints_find_name<'a>(
    list: &'a [BConstraint], name: &str,
) -> Option<&'a BConstraint> {
    list.iter().find(|c| c.name == name)
}
pub fn constraints_active_get(list: &[BConstraint]) -> Option<usize> {
    list.iter().position(|c| c.flag & con_flag::ACTIVE != 0)
}
pub fn constraints_active_set(list: &mut [BConstraint], index: Option<usize>) {
    for (i, con) in list.iter_mut().enumerate() {
        if Some(i) == index {
            con.flag |= con_flag::ACTIVE;
        } else {
            con.flag &= !con_flag::ACTIVE;
        }
    }
}
/// `BKE_constraint_panel_expand`.
pub fn constraint_panel_expand(con: &mut BConstraint) {
    con.ui_expand_flag |= 1;
}
/// `BKE_constraint_duplicate_ex` / copy for object/pose.
pub fn constraint_duplicate(src: &BConstraint) -> BConstraint { src.clone() }
pub fn constraints_copy(dst: &mut Vec<BConstraint>, src: &[BConstraint]) {
    dst.clear();
    dst.extend(src.iter().cloned());
}
/// `BKE_constraint_target_uses_bbone`.
pub fn constraint_target_uses_bbone(con: &BConstraint, ct: &ConstraintTarget) -> bool {
    con.flag & con_flag::BBONE_SHAPE != 0 && ct.target_type == ConstraintObType::Bone
}
/// `BKE_constraint_find_from_target`: first constraint targeting `tar`
/// (optionally matching subtarget).
pub fn constraint_find_from_target<'a>(
    list: &'a [BConstraint], tar: u64, subtarget: Option<&str>,
) -> Option<&'a BConstraint> {
    list.iter().find(|con| {
        constraint_id_refs(con).contains(&Some(tar))
            && subtarget
                .map(|s| {
                    constraint_get_targets(&ConstraintEnv::default(), con)
                        .iter()
                        .any(|ct| ct.tar == Some(tar) && ct.subtarget == s)
                })
                .unwrap_or(true)
    })
}
/// `BKE_constraint_is_nonlocal_in_liboverride` reduced: nonlocal when not
/// flagged override-local.
pub fn constraint_is_nonlocal_in_liboverride(con: &BConstraint) -> bool {
    con.flag & con_flag::OVERRIDE_LIBRARY_LOCAL == 0
}

/// `BKE_constraint_apply_for_object`: bake constraint result into the
/// object matrix (solve with only that constraint, enforce=1 result).
pub fn constraint_apply_for_object(
    env: &ConstraintEnv,
    conlist: &mut [BConstraint],
    index: usize,
    ob: u64,
) -> Option<Mat4> {
    let mut cob = constraints_make_evalob(env, Some(ob), None, ConstraintObType::Object);
    let mut single = vec![conlist.get(index)?.clone()];
    single[0].enforce = 1.0;
    constraints_solve(env, &mut single, &mut cob, env.ctime);
    Some(cob.matrix)
}
pub fn constraint_apply_and_remove_for_object(
    env: &ConstraintEnv,
    conlist: &mut Vec<BConstraint>,
    index: usize,
    ob: u64,
) -> Option<Mat4> {
    let result = constraint_apply_for_object(env, conlist, index, ob)?;
    constraint_remove(conlist, index);
    Some(result)
}
pub fn constraint_apply_for_pose(
    env: &ConstraintEnv,
    conlist: &mut [BConstraint],
    index: usize,
    ob: u64,
    pchan: &str,
) -> Option<Mat4> {
    let mut cob =
        constraints_make_evalob(env, Some(ob), Some(pchan), ConstraintObType::Bone);
    let mut single = vec![conlist.get(index)?.clone()];
    single[0].enforce = 1.0;
    constraints_solve(env, &mut single, &mut cob, env.ctime);
    constraints_clear_evalob(env, &cob).map(|(pose_mat, _)| pose_mat)
}
pub fn constraint_apply_and_remove_for_pose(
    env: &ConstraintEnv,
    conlist: &mut Vec<BConstraint>,
    index: usize,
    ob: u64,
    pchan: &str,
) -> Option<Mat4> {
    let result = constraint_apply_for_pose(env, conlist, index, ob, pchan)?;
    constraint_remove(conlist, index);
    Some(result)
}

/* Blend-file persistence reduced to (de)serialization of the fields
 * BKE_constraint_blend_write/read_data walk: name/type/flags/spaces/
 * enforce/headtail plus per-type target references. */
#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintBlendRecord {
    pub name: String,
    pub con_type: i16,
    pub flag: i32,
    pub ownspace: i8,
    pub tarspace: i8,
    pub enforce: f32,
    pub headtail: f32,
    pub space_object: Option<u64>,
    pub space_subtarget: String,
    pub id_refs: Vec<Option<u64>>,
}
pub fn constraint_blend_write(list: &[BConstraint]) -> Vec<ConstraintBlendRecord> {
    list.iter()
        .map(|con| ConstraintBlendRecord {
            name: con.name.clone(),
            con_type: con.con_type as i16,
            flag: con.flag,
            ownspace: con.ownspace as i8,
            tarspace: con.tarspace as i8,
            enforce: con.enforce,
            headtail: con.headtail,
            space_object: con.space_object,
            space_subtarget: con.space_subtarget.clone(),
            id_refs: constraint_id_refs(con),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn env_with_target(loc: Vec3) -> (ConstraintEnv, u64) {
        let mut env = ConstraintEnv::default();
        let mut info = ObjectInfo::default();
        info.object_to_world[3] = [loc[0], loc[1], loc[2], 1.0];
        env.objects.insert(2, info);
        env.objects.insert(1, ObjectInfo::default());
        (env, 2)
    }
    fn approx(a: Vec3, b: Vec3) -> bool { (0..3).all(|i| (a[i] - b[i]).abs() < 1e-5) }
    #[test]
    fn copy_location_and_influence_blend() {
        let (env, tar) = env_with_target([3.0, 4.0, 5.0]);
        let mut con = BConstraint::new(None, ConstraintType::LocLike);
        if let ConstraintData::LocLike(d) = &mut con.data {
            d.tar = Some(tar);
        }
        con.enforce = 0.5;
        let mut cob = constraints_make_evalob(&env, Some(1), None, ConstraintObType::Object);
        constraints_solve(&env, &mut [con], &mut cob, 0.0);
        assert!(approx(col3(&cob.matrix, 3), [1.5, 2.0, 2.5]));
    }
    #[test]
    fn limit_location_and_rotation_clamp_angle() {
        let (env, _) = env_with_target([0.0; 3]);
        let mut con = BConstraint::new(None, ConstraintType::LocLimit);
        if let ConstraintData::LocLimit(d) = &mut con.data {
            d.flag = LIMIT_XMIN | LIMIT_XMAX;
            d.xmin = -1.0;
            d.xmax = 1.0;
        }
        let mut cob = ConstraintOb::default();
        cob.ob = Some(1);
        cob.matrix[3] = [5.0, 0.0, 0.0, 1.0];
        constraints_solve(&env, &mut [con], &mut cob, 0.0);
        assert_eq!(cob.matrix[3][0], 1.0);
        // Cyclic clamp: 170deg into [-10, 10] goes to 10, not -10.
        let a = clamp_angle(170f32.to_radians(), (-10f32).to_radians(), 10f32.to_radians());
        assert!((a.to_degrees() - 10.0).abs() < 1e-4);
        let b = clamp_angle(190f32.to_radians(), (-10f32).to_radians(), 10f32.to_radians());
        assert!((b.to_degrees() + 10.0).abs() < 1e-4 || (b.to_degrees() - 350.0).abs() < 1e-4);
    }
    #[test]
    fn damped_track_points_y_at_target() {
        let (env, tar) = env_with_target([0.0, 0.0, 5.0]);
        let mut con = BConstraint::new(None, ConstraintType::DampTrack);
        if let ConstraintData::DampTrack(d) = &mut con.data {
            d.tar = Some(tar);
            d.trackflag = TRACK_Y;
        }
        let mut cob = ConstraintOb::default();
        cob.ob = Some(1);
        constraints_solve(&env, &mut [con], &mut cob, 0.0);
        assert!(approx(col3(&cob.matrix, 1), [0.0, 0.0, 1.0]));
    }
    #[test]
    fn child_of_parents_owner() {
        let (env, tar) = env_with_target([10.0, 0.0, 0.0]);
        let mut con = BConstraint::new(None, ConstraintType::ChildOf);
        if let ConstraintData::ChildOf(d) = &mut con.data {
            d.tar = Some(tar);
            d.flag = 511; // all channels, no set-inverse
            d.invmat = MAT4_IDENTITY;
        }
        let mut cob = ConstraintOb::default();
        cob.ob = Some(1);
        cob.matrix[3] = [1.0, 2.0, 3.0, 1.0];
        constraints_solve(&env, &mut [con], &mut cob, 0.0);
        assert!(approx(col3(&cob.matrix, 3), [11.0, 2.0, 3.0]));
    }
    #[test]
    fn stretch_to_scales_y() {
        let (env, tar) = env_with_target([0.0, 4.0, 0.0]);
        let mut con = BConstraint::new(None, ConstraintType::StretchTo);
        if let ConstraintData::StretchTo(d) = &mut con.data {
            d.tar = Some(tar);
            d.orglength = 2.0;
            d.bulge = 1.0;
            d.volmode = NO_VOLUME;
        }
        let mut cob = ConstraintOb::default();
        cob.ob = Some(1);
        constraints_solve(&env, &mut [con], &mut cob, 0.0);
        assert!((v3_len(col3(&cob.matrix, 1)) - 2.0).abs() < 1e-5);
    }
    #[test]
    fn euler_roundtrip_all_orders() {
        for order in 1..=6 {
            let eul = [0.3, -0.5, 1.1];
            let m = eul_to_mat3_order(eul, order);
            let back = mat3_to_eul_order(&m, order);
            let m2 = eul_to_mat3_order(back, order);
            for c in 0..3 {
                assert!(approx(m[c], m2[c]), "order {order}");
            }
        }
    }
    #[test]
    fn unique_name_and_active() {
        let mut list = Vec::new();
        constraint_add(&mut list, None, ConstraintType::LocLike);
        constraint_add(&mut list, None, ConstraintType::LocLike);
        assert_eq!(list[0].name, "Copy Location");
        assert_eq!(list[1].name, "Copy Location.001");
        constraints_active_set(&mut list, Some(1));
        assert_eq!(constraints_active_get(&list), Some(1));
    }
    #[test]
    fn floor_minmax() {
        let (env, tar) = env_with_target([0.0, 0.0, 1.0]);
        let mut con = BConstraint::new(None, ConstraintType::MinMax);
        if let ConstraintData::MinMax(d) = &mut con.data {
            d.tar = Some(tar);
            d.minmaxflag = TRACK_Z;
            d.offset = 0.5;
        }
        let mut cob = ConstraintOb::default();
        cob.ob = Some(1);
        cob.matrix[3] = [0.0, 0.0, 0.0, 1.0];
        constraints_solve(&env, &mut [con], &mut cob, 0.0);
        assert_eq!(cob.matrix[3][2], 1.5);
    }
}

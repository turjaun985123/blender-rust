//! Rust port of `blender/com/gltf2_blender_math.py`: Z-up (Blender) <->
//! Y-up (glTF) swizzles and matrix transforms of animated TRS values,
//! plus signed-permutation snapping used for scale/rotation swaps.
//!
//! Vectors are `[f64; 3]`, quaternions Blender-order `(w, x, y, z)`,
//! matrices row-major `[[f64; 4]; 4]`.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/gltf2_blender_math.py";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written";

pub type Vec3 = [f64; 3];
pub type Quat = [f64; 4]; // w, x, y, z
pub type Mat4 = [[f64; 4]; 4];
pub type Mat3 = [[f64; 3]; 3];

pub const IDENTITY4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[derive(Clone, Debug, PartialEq)]
pub enum AnimValue {
    Vector(Vec<f64>),
    Quaternion(Quat),
}

fn target_property(data_path: &str) -> Option<&str> {
    if data_path.ends_with(']') {
        None
    } else {
        Some(data_path.rsplit('.').next().unwrap_or(data_path))
    }
}

pub fn euler_xyz_to_quat(e: Vec3) -> Quat {
    let (sx, cx) = (e[0] / 2.0).sin_cos();
    let (sy, cy) = (e[1] / 2.0).sin_cos();
    let (sz, cz) = (e[2] / 2.0).sin_cos();
    // XYZ intrinsic order, as mathutils Euler default.
    [
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ]
}

pub fn quat_to_euler_xyz(q: Quat) -> Vec3 {
    let [w, x, y, z] = q;
    let m = quat_to_mat3(q);
    let _ = (w, x, y, z);
    // XYZ: R = Rz? mathutils uses intrinsic XYZ; extract accordingly.
    let sy = m[0][2].clamp(-1.0, 1.0);
    let y_ang = sy.asin();
    if sy.abs() < 0.9999999 {
        [(-m[1][2]).atan2(m[2][2]), y_ang, (-m[0][1]).atan2(m[0][0])]
    } else {
        [(m[2][1]).atan2(m[1][1]), y_ang, 0.0]
    }
}

pub fn quat_axis_angle(axis: Vec3, angle_rad: f64) -> Quat {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let s = (angle_rad / 2.0).sin() / len;
    [(angle_rad / 2.0).cos(), axis[0] * s, axis[1] * s, axis[2] * s]
}

pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { [q[0] / len, q[1] / len, q[2] / len, q[3] / len] }
}

pub fn quat_to_mat3(q: Quat) -> Mat3 {
    let [w, x, y, z] = quat_normalize(q);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

pub fn mat3_to_quat(m: Mat3) -> Quat {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, s / 4.0, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[0][2] - m[2][0]) / s, (m[0][1] + m[1][0]) / s, s / 4.0, (m[1][2] + m[2][1]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[1][0] - m[0][1]) / s, (m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4.0]
    };
    quat_normalize(q)
}

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn mat4_from_mat3(m: Mat3) -> Mat4 {
    [
        [m[0][0], m[0][1], m[0][2], 0.0],
        [m[1][0], m[1][1], m[1][2], 0.0],
        [m[2][0], m[2][1], m[2][2], 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn mat4_translation(v: Vec3) -> Mat4 {
    let mut m = IDENTITY4;
    m[0][3] = v[0];
    m[1][3] = v[1];
    m[2][3] = v[2];
    m
}

/// `list_to_mathutils`: interpret a flat value list by data path.
pub fn list_to_mathutils(values: &[f64], data_path: &str) -> AnimValue {
    match target_property(data_path) {
        Some("delta_rotation_euler") | Some("rotation_euler") => {
            let e = [values[0], values[1], values[2]];
            AnimValue::Quaternion(euler_xyz_to_quat(e))
        }
        Some("rotation_axis_angle") => {
            // Original quirk: angle is passed through math.radians.
            AnimValue::Quaternion(quat_axis_angle(
                [values[1], values[2], values[3]],
                values[0].to_radians(),
            ))
        }
        Some("rotation_quaternion") => {
            AnimValue::Quaternion([values[0], values[1], values[2], values[3]])
        }
        _ => AnimValue::Vector(values.to_vec()),
    }
}

/// `mathutils_to_gltf`: quaternion w-first -> x,y,z,w list.
pub fn mathutils_to_gltf(v: &AnimValue) -> Vec<f64> {
    match v {
        AnimValue::Vector(values) => values.clone(),
        AnimValue::Quaternion(q) => vec![q[1], q[2], q[3], q[0]],
    }
}

/// Z-up -> Y-up matrix. The original aliases `to_zup = to_yup` (the
/// matrix is its own inverse up to the rotation direction used there).
pub fn to_yup() -> Mat4 {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
pub fn to_zup() -> Mat4 { to_yup() }

pub fn swizzle_yup_location(loc: Vec3) -> Vec3 { [loc[0], loc[2], -loc[1]] }
pub fn swizzle_yup_rotation(rot: Quat) -> Quat { [rot[0], rot[1], rot[3], -rot[2]] }
pub fn swizzle_yup_scale(scale: Vec3) -> Vec3 { [scale[0], scale[2], scale[1]] }
pub fn swizzle_yup_value<T>(value: T) -> T { value }

pub fn swizzle_yup(v: &AnimValue, data_path: &str) -> Result<AnimValue, String> {
    let target = target_property(data_path).unwrap_or("");
    let as_vec3 = |v: &AnimValue| -> Vec3 {
        match v {
            AnimValue::Vector(values) => [values[0], values[1], values[2]],
            AnimValue::Quaternion(q) => [q[1], q[2], q[3]],
        }
    };
    Ok(match target {
        "delta_location" | "location" => {
            AnimValue::Vector(swizzle_yup_location(as_vec3(v)).to_vec())
        }
        "delta_rotation_euler" | "rotation_axis_angle" | "rotation_euler"
        | "rotation_quaternion" => match v {
            AnimValue::Quaternion(q) => AnimValue::Quaternion(swizzle_yup_rotation(*q)),
            other => other.clone(),
        },
        "scale" => AnimValue::Vector(swizzle_yup_scale(as_vec3(v)).to_vec()),
        "value" => v.clone(),
        _ => return Err(format!("Cannot transform values at {data_path}")),
    })
}

fn correction_quat() -> Quat {
    let s = 2.0f64.sqrt() / 2.0;
    [s, -s, 0.0, 0.0]
}

pub fn transform_location(location: Vec3, transform: &Mat4, need_rotation_correction: bool) -> Vec3 {
    let mut m = mat4_translation(location);
    if need_rotation_correction {
        m = mat4_mul(&m, &mat4_from_mat3(quat_to_mat3(correction_quat())));
    }
    let m = mat4_mul(transform, &m);
    [m[0][3], m[1][3], m[2][3]]
}

pub fn transform_rotation(rotation: Quat, transform: &Mat4, need_rotation_correction: bool) -> Quat {
    let mut m = mat4_from_mat3(quat_to_mat3(quat_normalize(rotation)));
    if need_rotation_correction {
        m = mat4_mul(&m, &mat4_from_mat3(quat_to_mat3(correction_quat())));
    }
    let m = mat4_mul(transform, &m);
    // Strip scale (column lengths) before converting back, like
    // mathutils Matrix.to_quaternion.
    let mut m3 = [[0.0; 3]; 3];
    for j in 0..3 {
        let len = (m[0][j] * m[0][j] + m[1][j] * m[1][j] + m[2][j] * m[2][j]).sqrt();
        let inv = if len == 0.0 { 0.0 } else { 1.0 / len };
        for i in 0..3 {
            m3[i][j] = m[i][j] * inv;
        }
    }
    mat3_to_quat(m3)
}

pub fn transform_scale(scale: Vec3, transform: &Mat4) -> Vec3 {
    let mut m = IDENTITY4;
    m[0][0] = scale[0];
    m[1][1] = scale[1];
    m[2][2] = scale[2];
    let m = mat4_mul(transform, &m);
    // mathutils to_scale: column lengths, sign from determinant parity.
    let mut out = [0.0; 3];
    for j in 0..3 {
        out[j] = (m[0][j] * m[0][j] + m[1][j] * m[1][j] + m[2][j] * m[2][j]).sqrt();
    }
    out
}

pub fn transform_value<T>(value: T) -> T { value }

pub fn transform(
    v: &AnimValue,
    data_path: &str,
    matrix: &Mat4,
    need_rotation_correction: bool,
) -> Result<AnimValue, String> {
    let target = target_property(data_path).unwrap_or("");
    let as_vec3 = |v: &AnimValue| -> Vec3 {
        match v {
            AnimValue::Vector(values) => [values[0], values[1], values[2]],
            AnimValue::Quaternion(q) => [q[1], q[2], q[3]],
        }
    };
    Ok(match target {
        "delta_location" | "location" => AnimValue::Vector(
            transform_location(as_vec3(v), matrix, need_rotation_correction).to_vec(),
        ),
        "delta_rotation_euler" | "rotation_axis_angle" | "rotation_euler"
        | "rotation_quaternion" => match v {
            AnimValue::Quaternion(q) => {
                AnimValue::Quaternion(transform_rotation(*q, matrix, need_rotation_correction))
            }
            other => other.clone(),
        },
        "scale" => AnimValue::Vector(transform_scale(as_vec3(v), matrix).to_vec()),
        "value" => v.clone(),
        _ => return Err(format!("Cannot transform values at {data_path}")),
    })
}

pub fn round_if_near(value: f64, target: f64) -> f64 {
    if (value - target).abs() > 2.0e-6 { value } else { target }
}

/// Signed permutation matrix near a rotation matrix: snap the largest
/// entry of each row to +-1, greedily avoiding reused columns.
pub fn nearby_signed_perm_matrix(rot: Quat) -> Mat3 {
    let m = quat_to_mat3(rot);
    let mut out = [[0.0; 3]; 3];
    let row0 = m[0];
    let (a, b, c) = (row0[0].abs(), row0[1].abs(), row0[2].abs());
    let i = if a >= b && a >= c { 0 } else if b >= c { 1 } else { 2 };
    out[0][i] = if row0[i] > 0.0 { 1.0 } else { -1.0 };
    let (p, q) = ((i + 1) % 3, (i + 2) % 3);
    let j = if m[1][p].abs() >= m[1][q].abs() { p } else { q };
    out[1][j] = if m[1][j] > 0.0 { 1.0 } else { -1.0 };
    let k = 3 - i - j;
    out[2][k] = if m[2][k] > 0.0 { 1.0 } else { -1.0 };
    out
}

/// Matrix `m` with Scale[s] Rot = Rot Scale[m s] for signed-permutation
/// rotations (transpose = inverse permutation, signs discarded).
pub fn scale_rot_swap_matrix(rot: Quat) -> Mat3 {
    let snapped = nearby_signed_perm_matrix(rot);
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = snapped[j][i].abs();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swizzles() {
        assert_eq!(swizzle_yup_location([1.0, 2.0, 3.0]), [1.0, 3.0, -2.0]);
        assert_eq!(swizzle_yup_scale([1.0, 2.0, 3.0]), [1.0, 3.0, 2.0]);
        assert_eq!(swizzle_yup_rotation([1.0, 2.0, 3.0, 4.0]), [1.0, 2.0, 4.0, -3.0]);
        assert!(swizzle_yup(&AnimValue::Vector(vec![0.0]), "bogus").is_err());
    }
    #[test]
    fn euler_quat_round_trip() {
        let e = [0.3, -0.2, 0.5];
        let back = quat_to_euler_xyz(euler_xyz_to_quat(e));
        for i in 0..3 {
            assert!((back[i] - e[i]).abs() < 1e-9, "{back:?} vs {e:?}");
        }
    }
    #[test]
    fn perm_snap_identity() {
        assert_eq!(
            nearby_signed_perm_matrix([1.0, 0.0, 0.0, 0.0]),
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        );
        assert_eq!(round_if_near(1.0000001, 1.0), 1.0);
    }
}

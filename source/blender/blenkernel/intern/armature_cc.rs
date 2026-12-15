//! Rust port of upstream Blender `source/blender/blenkernel/intern/armature.cc`.
//!
//! Upstream commit: 7d892b4e. The armature/bone/pose core: bone tree with
//! rest matrices (`arm_mat = parent * y-offset * root * bone_mat`), pose
//! channels, vec/roll conversion (including the near -Y singularity
//! handling), bone parent transforms with hinge / inherit-scale modes,
//! rotation-mode conversions, protected channel setters, B-Bone spline
//! parameters/handles/segment matrices and segment-index mapping (straight
//! and curved/BSP), armature transform by matrix, bone collections with
//! hierarchy validation, empty-name repair, pose rebuild and bone indices,
//! pose evaluation without constraints, bounds, and IK root finders.
//! Matrices are column-major `[[f32; 4]; 4]` indexed `[col][row]`, as in
//! Blender; bones/channels/collections are index-linked instead of
//! pointer-linked.
//!
//! Omissions (written-partial): .blend read/write and ID/Main registration
//! (represented by copy/free/foreach-id over link names), constraint and
//! IK-tree execution inside pose evaluation (a caller hook instead),
//! custom-shape object bounds (head/tail bounds only), depsgraph tagging,
//! and exact `orthogonalize_m4_stable` / circle-tangent-factor internals
//! (documented approximations with the same contracts).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/armature.cc";
pub const ORIGINAL_LINES: u32 = 3670;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub type Quat = [f32; 4]; // w, x, y, z

pub const MAX_BBONE_SUBDIV: i32 = 32;
pub const BONE_CONNECTED: i32 = 1 << 4;
pub const BONE_HINGE: i32 = 1 << 9;
pub const BONE_MULT_VG_ENV: i32 = 1 << 11;
pub const BONE_NO_DEFORM: i32 = 1 << 12;
pub const BONE_NO_LOCAL_LOCATION: i32 = 1 << 22;
pub const BONE_NO_CYCLICOFFSET: i32 = 1 << 21;
pub const BONE_DRAW_ACTIVE: i32 = 1 << 27;
pub const BONE_DRAW_LOCKED_WEIGHT: i32 = 1 << 28;

pub const BONE_INHERIT_SCALE_FULL: i32 = 0;
pub const BONE_INHERIT_SCALE_FIX_SHEAR: i32 = 1;
pub const BONE_INHERIT_SCALE_AVERAGE: i32 = 2;
pub const BONE_INHERIT_SCALE_NONE: i32 = 3;
pub const BONE_INHERIT_SCALE_NONE_LEGACY: i32 = 4;
pub const BONE_INHERIT_SCALE_ALIGNED: i32 = 5;

pub const BBONE_HANDLE_AUTO: i32 = 0;
pub const BBONE_HANDLE_ABSOLUTE: i32 = 1;
pub const BBONE_HANDLE_RELATIVE: i32 = 2;
pub const BBONE_HANDLE_TANGENT: i32 = 3;
pub const BBONE_MAPPING_STRAIGHT: i32 = 0;
pub const BBONE_MAPPING_CURVED: i32 = 1;
pub const BBONE_ADD_PARENT_END_ROLL: i32 = 1 << 0;
pub const BBONE_SCALE_EASING: i32 = 1 << 1;
pub const BBONE_HANDLE_SCALE_X: i32 = 1 << 0;
pub const BBONE_HANDLE_SCALE_Y: i32 = 1 << 1;
pub const BBONE_HANDLE_SCALE_Z: i32 = 1 << 2;
pub const BBONE_HANDLE_SCALE_EASE: i32 = 1 << 3;
pub const BBONE_HANDLE_SCALE_ANY: i32 =
    BBONE_HANDLE_SCALE_X | BBONE_HANDLE_SCALE_Y | BBONE_HANDLE_SCALE_Z | BBONE_HANDLE_SCALE_EASE;

pub const ROT_MODE_AXISANGLE: i32 = -1;
pub const ROT_MODE_QUAT: i32 = 0;
pub const ROT_MODE_XYZ: i32 = 1;

pub const POSE_RECALC: i32 = 1 << 0;
pub const POSE_DONE: i32 = 1 << 2;
pub const POSE_CHAIN: i32 = 1 << 3;
pub const POSE_IKTREE: i32 = 1 << 4;
pub const POSE_IKSPLINE: i32 = 1 << 5;
pub const POSE_WAS_REBUILT: i32 = 1 << 6;
pub const ARM_RESTPOS: i32 = 1 << 9;
pub const BONE_INDEX_UNKNOWN: i32 = -1;

pub const BONE_COLLECTION_VISIBLE: i32 = 1 << 0;
pub const BONE_COLLECTION_SOLO: i32 = 1 << 1;
pub const BONE_COLLECTION_EXPANDED: i32 = 1 << 2;
pub const BONE_COLLECTION_ANCESTORS_VISIBLE: i32 = 1 << 3;

// ---- small vector/matrix algebra (column-major) ----------------------------

pub fn v3_add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn v3_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn v3_scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn v3_dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn v3_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn v3_len(a: Vec3) -> f32 { v3_dot(a, a).sqrt() }
pub fn v3_normalize(a: Vec3) -> Vec3 {
    let len = v3_len(a);
    if len == 0.0 { a } else { v3_scale(a, 1.0 / len) }
}
pub fn v3_lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

pub fn mat3_identity() -> Mat3 { [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }
pub fn mat4_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat3_mul(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for c in 0..3 {
        for r in 0..3 {
            out[c][r] = a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2];
        }
    }
    out
}
pub fn mat4_mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for c in 0..4 {
        for r in 0..4 {
            out[c][r] = a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2] + a[3][r] * b[c][3];
        }
    }
    out
}
pub fn mat4_from_mat3(m: Mat3) -> Mat4 {
    let mut out = mat4_identity();
    for c in 0..3 {
        for r in 0..3 {
            out[c][r] = m[c][r];
        }
    }
    out
}
pub fn mat3_from_mat4(m: Mat4) -> Mat3 {
    [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]]
}
pub fn mat4_transform_point(m: Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}
pub fn mat4_transform_direction(m: Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2],
    ]
}
pub fn mat3_transform(m: Mat3, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2],
    ]
}
pub fn mat3_det(m: Mat3) -> f32 {
    v3_dot(m[0], v3_cross(m[1], m[2]))
}
pub fn mat3_inverse(m: Mat3) -> Mat3 {
    let det = mat3_det(m);
    if det == 0.0 {
        return mat3_identity();
    }
    // Rows of the inverse are cross products of column pairs.
    let r0 = v3_cross(m[1], m[2]);
    let r1 = v3_cross(m[2], m[0]);
    let r2 = v3_cross(m[0], m[1]);
    let inv = 1.0 / det;
    [
        [r0[0] * inv, r1[0] * inv, r2[0] * inv],
        [r0[1] * inv, r1[1] * inv, r2[1] * inv],
        [r0[2] * inv, r1[2] * inv, r2[2] * inv],
    ]
}
pub fn mat4_inverse(m: Mat4) -> Mat4 {
    let inv3 = mat3_inverse(mat3_from_mat4(m));
    let mut out = mat4_from_mat3(inv3);
    let t = [m[3][0], m[3][1], m[3][2]];
    let neg = mat3_transform(inv3, t);
    out[3] = [-neg[0], -neg[1], -neg[2], 1.0];
    out
}
pub fn mat4_to_size(m: Mat4) -> Vec3 {
    [
        v3_len([m[0][0], m[0][1], m[0][2]]),
        v3_len([m[1][0], m[1][1], m[1][2]]),
        v3_len([m[2][0], m[2][1], m[2][2]]),
    ]
}
pub fn mat4_to_scale(m: Mat4) -> f32 {
    // Upstream mat4_to_scale: cube root of |det| of the 3x3 part.
    mat3_det(mat3_from_mat4(m)).abs().cbrt()
}
pub fn mat4_normalize(m: Mat4) -> (Mat4, Vec3) {
    let size = mat4_to_size(m);
    let mut out = m;
    for c in 0..3 {
        if size[c] != 0.0 {
            for r in 0..3 {
                out[c][r] /= size[c];
            }
        }
    }
    (out, size)
}
pub fn mat4_rescale(mut m: Mat4, scale: Vec3) -> Mat4 {
    for c in 0..3 {
        for r in 0..3 {
            m[c][r] *= scale[c];
        }
    }
    m
}
/// Approximation of `orthogonalize_m4_stable(m, axis=1, ...)`: keep the Y
/// column direction, rebuild an orthonormal frame around it. When
/// `preserve_scale` the original column lengths are restored.
pub fn mat4_orthogonalize_y(m: Mat4, preserve_scale: bool) -> Mat4 {
    let size = mat4_to_size(m);
    let y = v3_normalize([m[1][0], m[1][1], m[1][2]]);
    let x_raw = [m[0][0], m[0][1], m[0][2]];
    let x = v3_normalize(v3_sub(x_raw, v3_scale(y, v3_dot(x_raw, y))));
    let z = v3_cross(x, y);
    let mut out = mat4_identity();
    out[0] = [x[0], x[1], x[2], 0.0];
    out[1] = [y[0], y[1], y[2], 0.0];
    out[2] = [z[0], z[1], z[2], 0.0];
    out[3] = m[3];
    if preserve_scale {
        out = mat4_rescale(out, size);
    }
    out
}

// ---- quaternions / euler / axis-angle ---------------------------------------

pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { [q[0] / len, q[1] / len, q[2] / len, q[3] / len] }
}
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
pub fn axis_angle_to_quat(axis: Vec3, angle: f32) -> Quat {
    let axis = v3_normalize(axis);
    let (s, c) = (angle * 0.5).sin_cos();
    [c, axis[0] * s, axis[1] * s, axis[2] * s]
}
pub fn quat_to_axis_angle(q: Quat) -> (Vec3, f32) {
    let q = quat_normalize(q);
    let angle = 2.0 * q[0].clamp(-1.0, 1.0).acos();
    let s = (1.0 - q[0] * q[0]).max(0.0).sqrt();
    if s < 1e-6 {
        ([0.0, 1.0, 0.0], angle)
    } else {
        ([q[1] / s, q[2] / s, q[3] / s], angle)
    }
}
pub fn quat_to_mat3(q: Quat) -> Mat3 {
    let [w, x, y, z] = quat_normalize(q);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
pub fn mat3_to_quat(m: Mat3) -> Quat {
    // m[col][row]; trace uses diagonal m[i][i].
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [0.25 * s, (m[1][2] - m[2][1]) / s, (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).max(0.0).sqrt() * 2.0;
        [(m[1][2] - m[2][1]) / s, 0.25 * s, (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).max(0.0).sqrt() * 2.0;
        [(m[2][0] - m[0][2]) / s, (m[1][0] + m[0][1]) / s, 0.25 * s, (m[2][1] + m[1][2]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).max(0.0).sqrt() * 2.0;
        [(m[0][1] - m[1][0]) / s, (m[2][0] + m[0][2]) / s, (m[2][1] + m[1][2]) / s, 0.25 * s]
    };
    quat_normalize(q)
}
pub fn axis_angle_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    quat_to_mat3(axis_angle_to_quat(axis, angle))
}

fn euler_order_axes(rotmode: i32) -> [usize; 3] {
    match rotmode {
        1 => [0, 1, 2], // XYZ
        2 => [0, 2, 1], // XZY
        3 => [1, 0, 2], // YXZ
        4 => [1, 2, 0], // YZX
        5 => [2, 0, 1], // ZXY
        _ => [2, 1, 0], // ZYX
    }
}
fn axis_quat(axis: usize, angle: f32) -> Quat {
    let mut a = [0.0; 3];
    a[axis] = 1.0;
    axis_angle_to_quat(a, angle)
}
/// Euler (intrinsic, order named by rotmode) to quaternion.
pub fn eul_to_quat(eul: Vec3, rotmode: i32) -> Quat {
    let [i, j, k] = euler_order_axes(rotmode);
    quat_mul(
        axis_quat(i, eul[i]),
        quat_mul(axis_quat(j, eul[j]), axis_quat(k, eul[k])),
    )
}
pub fn eul_to_mat3(eul: Vec3, rotmode: i32) -> Mat3 {
    quat_to_mat3(eul_to_quat(eul, rotmode))
}
pub fn mat3_to_eul(m: Mat3, rotmode: i32) -> Vec3 {
    // R = R_i * R_j * R_k (intrinsic i,j,k). Extract via the standard
    // Tait-Bryan relations in column-major indexing.
    let [i, j, k] = euler_order_axes(rotmode);
    // Permutation parity of (i,j,k) relative to (0,1,2).
    let parity = if (j == (i + 1) % 3) && (k == (j + 1) % 3) { 1.0f32 } else { -1.0 };
    // Element coupling i/k: sin(e_j) = parity * R[k][i] (row k, col i).
    let sin_j = (parity * m[k][i]).clamp(-1.0, 1.0);
    let e_j = sin_j.asin();
    let mut eul = [0.0; 3];
    if e_j.cos().abs() > 1e-6 {
        eul[i] = (-parity * m[k][j]).atan2(m[k][k]);
        eul[k] = (-parity * m[j][i]).atan2(m[i][i]);
    } else {
        eul[i] = 0.0;
        eul[k] = (-parity * m[j][i]).atan2(m[j][j]);
    }
    eul[j] = e_j;
    eul
}
pub fn quat_to_eul(q: Quat, rotmode: i32) -> Vec3 {
    mat3_to_eul(quat_to_mat3(q), rotmode)
}

// ---- data model --------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub flag: i32,
    pub inherit_scale_mode: i32,
    /// Head/tail in parent-bone space (roots: armature space).
    pub head: Vec3,
    pub tail: Vec3,
    pub roll: f32,
    pub bone_mat: Mat3,
    pub arm_head: Vec3,
    pub arm_tail: Vec3,
    pub arm_mat: Mat4,
    pub arm_roll: f32,
    pub length: f32,
    pub rad_head: f32,
    pub rad_tail: f32,
    pub dist: f32,
    pub weight: f32,
    pub xwidth: f32,
    pub zwidth: f32,
    pub segments: i32,
    pub ease1: f32,
    pub ease2: f32,
    pub roll1: f32,
    pub roll2: f32,
    pub curve_in_x: f32,
    pub curve_in_z: f32,
    pub curve_out_x: f32,
    pub curve_out_z: f32,
    pub scale_in: Vec3,
    pub scale_out: Vec3,
    pub bbone_flag: i32,
    pub bbone_mapping_mode: i32,
    pub bbone_prev_type: i32,
    pub bbone_next_type: i32,
    pub bbone_prev_flag: i32,
    pub bbone_next_flag: i32,
    pub bbone_prev: Option<usize>,
    pub bbone_next: Option<usize>,
    /// ID links held in custom properties (foreach-id surface).
    pub id_links: Vec<String>,
    pub collections: Vec<usize>,
}

impl Default for Bone {
    fn default() -> Self {
        Self {
            name: String::new(),
            parent: None,
            children: Vec::new(),
            flag: 0,
            inherit_scale_mode: BONE_INHERIT_SCALE_FULL,
            head: [0.0; 3],
            tail: [0.0, 1.0, 0.0],
            roll: 0.0,
            bone_mat: mat3_identity(),
            arm_head: [0.0; 3],
            arm_tail: [0.0, 1.0, 0.0],
            arm_mat: mat4_identity(),
            arm_roll: 0.0,
            length: 1.0,
            rad_head: 0.1,
            rad_tail: 0.1,
            dist: 1.0,
            weight: 1.0,
            xwidth: 0.1,
            zwidth: 0.1,
            segments: 1,
            ease1: 1.0,
            ease2: 1.0,
            roll1: 0.0,
            roll2: 0.0,
            curve_in_x: 0.0,
            curve_in_z: 0.0,
            curve_out_x: 0.0,
            curve_out_z: 0.0,
            scale_in: [1.0; 3],
            scale_out: [1.0; 3],
            bbone_flag: 0,
            bbone_mapping_mode: BBONE_MAPPING_STRAIGHT,
            bbone_prev_type: BBONE_HANDLE_AUTO,
            bbone_next_type: BBONE_HANDLE_AUTO,
            bbone_prev_flag: 0,
            bbone_next_flag: 0,
            bbone_prev: None,
            bbone_next: None,
            id_links: Vec::new(),
            collections: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EditBone {
    pub name: String,
    pub head: Vec3,
    pub tail: Vec3,
    pub roll: f32,
    pub flag: i32,
    pub parent: Option<usize>,
    pub id_links: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct BoneCollection {
    pub name: String,
    pub flags: i32,
    pub child_index: i32,
    pub child_count: i32,
    pub bones: Vec<usize>,
    pub id_links: Vec<String>,
}

impl BoneCollection {
    pub fn is_visible(&self) -> bool { self.flags & BONE_COLLECTION_VISIBLE != 0 }
    pub fn is_visible_ancestors(&self) -> bool {
        self.flags & BONE_COLLECTION_ANCESTORS_VISIBLE != 0
    }
    pub fn is_visible_with_ancestors(&self) -> bool {
        self.is_visible() && self.is_visible_ancestors()
    }
    pub fn is_solo(&self) -> bool { self.flags & BONE_COLLECTION_SOLO != 0 }
    pub fn is_expanded(&self) -> bool { self.flags & BONE_COLLECTION_EXPANDED != 0 }
}

#[derive(Clone, Debug)]
pub struct Armature {
    pub name: String,
    pub flag: i32,
    pub session_uid: u32,
    pub bones: Vec<Bone>,
    pub collections: Vec<BoneCollection>,
    pub collection_root_count: i32,
    pub active_bone: Option<usize>,
    pub active_collection_index: i32,
    pub edit_bones: Vec<EditBone>,
    pub active_edit_bone: Option<usize>,
    /// Flat depth-first bone order; empty means "needs rebuild" upstream.
    pub bone_array: Vec<usize>,
    pub bones_generation_count: u64,
    pub bone_hash: Option<HashMap<String, usize>>,
}

impl Armature {
    /// Upstream `armature_init_data`: generation counter seeded from the
    /// session uid so swapping armatures forces pose index rebuilds.
    pub fn init_data(name: &str, session_uid: u32) -> Self {
        Self {
            name: name.to_string(),
            flag: 0,
            session_uid,
            bones: Vec::new(),
            collections: Vec::new(),
            collection_root_count: 0,
            active_bone: None,
            active_collection_index: 0,
            edit_bones: Vec::new(),
            active_edit_bone: None,
            bone_array: Vec::new(),
            bones_generation_count: (session_uid as u64) << 32,
            bone_hash: None,
        }
    }

    pub fn roots(&self) -> Vec<usize> {
        self.bones.iter().enumerate().filter(|(_, b)| b.parent.is_none()).map(|(i, _)| i).collect()
    }

    /// Depth-first (bone_index, bone) traversal, upstream
    /// `BKE_armature_foreach_bone`.
    pub fn foreach_bone(&self) -> Vec<usize> {
        let mut out = Vec::with_capacity(self.bones.len());
        for root in self.roots() {
            self.visit_bone(root, &mut out);
        }
        out
    }
    fn visit_bone(&self, index: usize, out: &mut Vec<usize>) {
        out.push(index);
        for &child in &self.bones[index].children {
            self.visit_bone(child, out);
        }
    }

    pub fn bonelist_count(&self) -> usize {
        self.bones.len()
    }

    pub fn rebuild_bone_array(&mut self) {
        if !self.bone_array.is_empty() {
            return;
        }
        self.bone_array = self.foreach_bone();
        self.bones_generation_count += 1;
    }
    pub fn bones_tag_rebuild(&mut self) {
        self.bone_array.clear();
    }
    pub fn is_bones_array_valid(&self) -> bool {
        !self.bone_array.is_empty()
    }
    pub fn bone_get_indexed(&mut self, bone_index: usize) -> Option<usize> {
        if self.bones.is_empty() {
            return None;
        }
        if !self.is_bones_array_valid() {
            self.rebuild_bone_array();
        }
        self.bone_array.get(bone_index).copied()
    }

    pub fn bone_hash_make(&mut self) {
        if self.bone_hash.is_none() {
            self.bone_hash = Some(
                self.foreach_bone().into_iter().map(|i| (self.bones[i].name.clone(), i)).collect(),
            );
        }
    }
    pub fn bone_hash_free(&mut self) {
        self.bone_hash = None;
    }
    pub fn find_bone_name(&self, name: &str) -> Option<usize> {
        if let Some(hash) = &self.bone_hash {
            return hash.get(name).copied();
        }
        self.foreach_bone().into_iter().find(|&i| self.bones[i].name == name)
    }

    /// Upstream `armature_copy_data`. `copy_on_write` keeps the generation
    /// counter; other copies reseed it from the new session uid.
    pub fn copy_data(&self, new_session_uid: u32, copy_on_write: bool) -> Armature {
        let mut dst = self.clone();
        dst.session_uid = new_session_uid;
        dst.bone_hash = None;
        dst.edit_bones.clear();
        dst.active_edit_bone = None;
        // Custom B-Bone handles are re-resolved by name in the copy.
        let handle_names: Vec<(Option<String>, Option<String>)> = self
            .bones
            .iter()
            .map(|b| {
                (
                    b.bbone_prev.map(|i| self.bones[i].name.clone()),
                    b.bbone_next.map(|i| self.bones[i].name.clone()),
                )
            })
            .collect();
        dst.bone_array.clear();
        dst.rebuild_bone_array();
        if copy_on_write {
            dst.bones_generation_count = self.bones_generation_count;
        } else {
            dst.bones_generation_count = (new_session_uid as u64) << 32;
        }
        dst.bone_hash_make();
        for (i, (prev, next)) in handle_names.into_iter().enumerate() {
            dst.bones[i].bbone_prev = prev.as_deref().and_then(|n| dst.find_bone_name(n));
            dst.bones[i].bbone_next = next.as_deref().and_then(|n| dst.find_bone_name(n));
        }
        // Collection memberships re-resolved by bone name.
        let member_names: Vec<Vec<String>> = self
            .collections
            .iter()
            .map(|c| c.bones.iter().map(|&bi| self.bones[bi].name.clone()).collect())
            .collect();
        let resolved: Vec<Vec<usize>> = member_names
            .iter()
            .map(|names| names.iter().filter_map(|name| dst.find_bone_name(name)).collect())
            .collect();
        for (collection, bones) in dst.collections.iter_mut().zip(resolved) {
            collection.bones = bones;
        }
        dst
    }

    pub fn free_data(&mut self) {
        self.collections.clear();
        self.collection_root_count = 0;
        self.bone_hash_free();
        self.bones.clear();
        self.bone_array.clear();
        self.edit_bones.clear();
        self.active_bone = None;
        self.active_edit_bone = None;
    }

    /// All ID links reachable through bone/edit-bone/collection properties.
    pub fn foreach_id(&self) -> Vec<String> {
        let mut out = Vec::new();
        for &i in &self.foreach_bone() {
            out.extend(self.bones[i].id_links.iter().cloned());
        }
        for edit_bone in &self.edit_bones {
            out.extend(edit_bone.id_links.iter().cloned());
        }
        for collection in &self.collections {
            out.extend(collection.id_links.iter().cloned());
        }
        out
    }

    pub fn collections_span(&self) -> &[BoneCollection] {
        &self.collections
    }
    pub fn collections_roots(&self) -> &[BoneCollection] {
        let n = (self.collection_root_count.max(0) as usize).min(self.collections.len());
        &self.collections[..n]
    }
    pub fn collection_children(&self, parent: usize) -> &[BoneCollection] {
        let collection = &self.collections[parent];
        let start = collection.child_index.max(0) as usize;
        let end = (start + collection.child_count.max(0) as usize).min(self.collections.len());
        if start >= end { &[] } else { &self.collections[start..end] }
    }

    /// Upstream `bone_collections_hierarchy_is_valid`.
    pub fn bone_collections_hierarchy_is_valid(&self) -> bool {
        let num = self.collections.len() as i32;
        let roots = self.collection_root_count;
        if roots < 0 || roots > num {
            return false;
        }
        let mut has_parent = vec![false; self.collections.len()];
        for collection in &self.collections {
            if collection.child_count < 0 {
                return false;
            }
            if collection.child_count == 0 {
                if collection.child_index != 0 {
                    return false;
                }
                continue;
            }
            if collection.child_index < roots
                || collection.child_index > num - collection.child_count
            {
                return false;
            }
            for child in collection.child_index..collection.child_index + collection.child_count {
                if has_parent[child as usize] {
                    return false;
                }
                has_parent[child as usize] = true;
            }
        }
        let mut stack: Vec<i32> = (0..roots).collect();
        let mut visited = 0;
        while let Some(index) = stack.pop() {
            visited += 1;
            let collection = &self.collections[index as usize];
            for child in collection.child_index..collection.child_index + collection.child_count {
                stack.push(child);
            }
        }
        visited == num
    }

    /// Sanitize an invalid collection hierarchy to flat, as on file read.
    pub fn sanitize_collection_hierarchy(&mut self) -> bool {
        if self.bone_collections_hierarchy_is_valid() {
            return true;
        }
        self.collection_root_count = self.collections.len() as i32;
        for collection in &mut self.collections {
            collection.child_index = 0;
            collection.child_count = 0;
        }
        false
    }

    /// Upstream `fix_empty_bone_names`: `unnamed.NNN`, avoiding collisions
    /// with existing `unnamed.*` names.
    pub fn fix_empty_bone_names(&mut self) {
        let mut taken: std::collections::HashSet<String> = self
            .bones
            .iter()
            .map(|b| b.name.clone())
            .filter(|n| n.starts_with("unnamed."))
            .collect();
        let mut unique_index = 0usize;
        for bone in &mut self.bones {
            if bone.name.is_empty() {
                loop {
                    let candidate = format!("unnamed.{unique_index:03}");
                    unique_index += 1;
                    if taken.insert(candidate.clone()) {
                        bone.name = candidate;
                        break;
                    }
                }
            }
        }
    }

    pub fn copy_bone_transforms_from(&mut self, src: &Armature) {
        // Upstream walks both root lists in parallel; index order here is
        // the same depth-first order for structurally identical armatures.
        for (dst, src_bone) in self.bones.iter_mut().zip(src.bones.iter()) {
            dst.roll = src_bone.roll;
            dst.head = src_bone.head;
            dst.tail = src_bone.tail;
            dst.bone_mat = src_bone.bone_mat;
            dst.arm_head = src_bone.arm_head;
            dst.arm_tail = src_bone.arm_tail;
            dst.arm_mat = src_bone.arm_mat;
            dst.arm_roll = src_bone.arm_roll;
        }
    }

    pub fn bone_flag_test_recursive(&self, mut bone: usize, flag: i32) -> bool {
        loop {
            if self.bones[bone].flag & flag != 0 {
                return true;
            }
            match self.bones[bone].parent {
                Some(parent) => bone = parent,
                None => return false,
            }
        }
    }
}

pub fn bke_armature_add(name: &str, session_uid: u32) -> Armature {
    Armature::init_data(name, session_uid)
}

/// Object reduced to type tag + optional armature (upstream
/// `BKE_armature_from_object` returns null for non-armature objects).
pub const OB_ARMATURE: i32 = 25;
pub fn bke_armature_from_object(object_type: i32, armature: Option<&Armature>) -> Option<&Armature> {
    if object_type == OB_ARMATURE { armature } else { None }
}

/// Upstream `bone_autoside_name`: append/strip `.L/.R`, `.Fr/.Bk`,
/// `.Top/.Bot` by axis (0=x, 1=y, 2=z) and head/tail side. Returns the new
/// name, or `None` when the bone sits on the axis.
pub fn bone_autoside_name(name: &str, axis: i16, head: f32, tail: f32) -> Option<String> {
    if name.is_empty() {
        return None;
    }
    let extension = match axis {
        2 => {
            if head == 0.0 {
                if tail < 0.0 { Some("Bot") } else if tail > 0.0 { Some("Top") } else { None }
            } else if head < 0.0 {
                Some("Bot")
            } else {
                Some("Top")
            }
        }
        1 => {
            if head == 0.0 {
                if tail < 0.0 { Some("Fr") } else if tail > 0.0 { Some("Bk") } else { None }
            } else if head < 0.0 {
                Some("Fr")
            } else {
                Some("Bk")
            }
        }
        _ => {
            if head == 0.0 {
                if tail < 0.0 { Some("R") } else if tail > 0.0 { Some("L") } else { None }
            } else if head < 0.0 {
                Some("R")
            } else if head > 0.0 {
                Some("L")
            } else {
                None
            }
        }
    }?;
    let mut base = name.to_string();
    loop {
        let stripped = [".L", ".R", ".Fr", ".Bk", ".Top", ".Bot"]
            .iter()
            .find(|suffix| base.len() > suffix.len() && base.ends_with(**suffix))
            .map(|suffix| base[..base.len() - suffix.len()].to_string());
        match stripped {
            Some(shorter) => base = shorter,
            None => break,
        }
    }
    // MAXBONENAME truncation, keeping room for ".ext".
    let max_base = 63usize.saturating_sub(1 + extension.len());
    if base.len() > max_base {
        let mut end = max_base;
        while end > 0 && !base.is_char_boundary(end) {
            end -= 1;
        }
        base.truncate(end);
    }
    Some(format!("{base}.{extension}"))
}

// ---- vec / roll conversion ---------------------------------------------------

/// Upstream `vec_roll_to_mat3_normalized`: rotation taking +Y to `nor`,
/// then rolled about `nor`. Stable near -Y via the series-expansion form.
pub fn vec_roll_to_mat3_normalized(nor: Vec3, roll: f32) -> Mat3 {
    const SAFE_THRESHOLD: f32 = 6.1e-3;
    const CRITICAL_THRESHOLD: f32 = 2.5e-4;
    let [x, y, z] = nor;
    let mut theta = 1.0 + y;
    let theta_alt = x * x + z * z;
    let mut b = mat3_identity();
    if theta > SAFE_THRESHOLD || theta_alt > CRITICAL_THRESHOLD * CRITICAL_THRESHOLD {
        b[0][1] = -x;
        b[1][0] = x;
        b[1][1] = y;
        b[1][2] = z;
        b[2][1] = -z;
        if theta <= SAFE_THRESHOLD {
            theta = theta_alt * 0.5 + theta_alt * theta_alt * 0.125;
        }
        b[0][0] = 1.0 - x * x / theta;
        b[2][2] = 1.0 - z * z / theta;
        b[2][0] = -x * z / theta;
        b[0][2] = b[2][0];
    } else {
        b = mat3_identity();
        b[0][0] = -1.0;
        b[1][1] = -1.0;
    }
    let r = axis_angle_to_mat3(nor, roll);
    mat3_mul(r, b)
}

pub fn vec_roll_to_mat3(vec: Vec3, roll: f32) -> Mat3 {
    vec_roll_to_mat3_normalized(v3_normalize(vec), roll)
}

/// Twist angle of `q` about axis `axis` (0=x,1=y,2=z), upstream
/// `quat_split_swing_and_twist` angle part.
pub fn quat_twist_angle(q: Quat, axis: usize) -> f32 {
    let q = quat_normalize(q);
    let component = q[axis + 1];
    let mut angle = 2.0 * component.atan2(q[0]);
    // Normalize to [-pi, pi].
    while angle > std::f32::consts::PI {
        angle -= 2.0 * std::f32::consts::PI;
    }
    while angle < -std::f32::consts::PI {
        angle += 2.0 * std::f32::consts::PI;
    }
    angle
}

pub fn mat3_vec_to_roll(mat: Mat3, vec: Vec3) -> f32 {
    let vecmat = vec_roll_to_mat3(vec, 0.0);
    let rollmat = mat3_mul(mat3_inverse(vecmat), mat);
    quat_twist_angle(mat3_to_quat(rollmat), 1)
}

pub fn mat3_to_vec_roll(mat: Mat3) -> (Vec3, f32) {
    (mat[1], mat3_vec_to_roll(mat, mat[1]))
}

// ---- rest-pose matrices --------------------------------------------------------

impl Armature {
    /// Upstream `BKE_armature_where_is_bone` (recursive form).
    pub fn where_is_bone(&mut self, bone_index: usize) {
        let (head, tail, roll, parent) = {
            let bone = &self.bones[bone_index];
            (bone.head, bone.tail, bone.roll, bone.parent)
        };
        let vec = v3_sub(tail, head);
        let length = v3_len(vec);
        let bone_mat = vec_roll_to_mat3(vec, roll);
        {
            let bone = &mut self.bones[bone_index];
            bone.length = length;
            bone.bone_mat = bone_mat;
            if bone.xwidth == 0.0 {
                bone.xwidth = 0.1;
                bone.zwidth = 0.1;
                bone.segments = 1;
            }
        }
        let arm_mat = match parent {
            Some(parent_index) => {
                let offs = self.bone_offset_matrix(bone_index);
                mat4_mul(self.bones[parent_index].arm_mat, offs)
            }
            None => {
                let mut m = mat4_from_mat3(bone_mat);
                m[3] = [head[0], head[1], head[2], 1.0];
                m
            }
        };
        self.bones[bone_index].arm_mat = arm_mat;
        self.bones[bone_index].arm_head = [arm_mat[3][0], arm_mat[3][1], arm_mat[3][2]];
        // arm_tail = arm_head + arm_mat Y column * length. For roots and
        // connected children this matches head/tail; upstream maintains
        // arm_head/arm_tail during edit flush, recomputed here.
        let y_axis = [arm_mat[1][0], arm_mat[1][1], arm_mat[1][2]];
        let arm_head = self.bones[bone_index].arm_head;
        self.bones[bone_index].arm_tail = v3_add(arm_head, v3_scale(y_axis, length));
        let children = self.bones[bone_index].children.clone();
        for child in children {
            self.where_is_bone(child);
        }
    }

    pub fn where_is(&mut self) {
        for root in self.roots() {
            self.where_is_bone(root);
        }
    }

    /// Upstream `BKE_bone_offset_matrix_get`.
    pub fn bone_offset_matrix(&self, bone_index: usize) -> Mat4 {
        let bone = &self.bones[bone_index];
        let mut offs = mat4_from_mat3(bone.bone_mat);
        offs[3] = [bone.head[0], bone.head[1], bone.head[2], 1.0];
        if let Some(parent) = bone.parent {
            offs[3][1] += self.bones[parent].length;
        }
        offs
    }

    /// Upstream `BKE_armature_transform`.
    pub fn transform(&mut self, mat: Mat4, do_props: bool) {
        let scale = mat4_to_scale(mat);
        let (mat3_normalized, _) = mat4_normalize(mat);
        let mat3 = mat3_from_mat4(mat3_normalized);
        for root in self.roots() {
            self.transform_recurse(root, mat, do_props, mat3, scale, None);
        }
    }

    fn transform_recurse(
        &mut self,
        bone_index: usize,
        mat: Mat4,
        do_props: bool,
        mat3: Mat3,
        scale: f32,
        parent: Option<usize>,
    ) {
        let (head, tail, roll, arm_head, arm_tail) = {
            let b = &self.bones[bone_index];
            (b.head, b.tail, b.roll, b.arm_head, b.arm_tail)
        };
        let delta = v3_sub(tail, head);
        let mut roll_mat_pre = vec_roll_to_mat3(delta, roll);
        if parent.is_none() {
            roll_mat_pre = mat3_mul(mat3, roll_mat_pre);
        }
        let new_arm_head = mat4_transform_point(mat, arm_head);
        let new_arm_tail = mat4_transform_point(mat, arm_tail);
        let (new_head, new_tail) = match parent {
            Some(parent_index) => {
                let parent_arm_tail = self.bones[parent_index].arm_tail;
                let parent_inv = mat4_inverse(self.bones[parent_index].arm_mat);
                (
                    mat4_transform_direction(parent_inv, v3_sub(new_arm_head, parent_arm_tail)),
                    mat4_transform_direction(parent_inv, v3_sub(new_arm_tail, parent_arm_tail)),
                )
            }
            None => (new_arm_head, new_arm_tail),
        };
        let new_delta = v3_sub(new_tail, new_head);
        let roll_mat_post_inv = mat3_inverse(vec_roll_to_mat3(new_delta, 0.0));
        let delta_mat = mat3_mul(roll_mat_post_inv, roll_mat_pre);
        let new_roll = delta_mat[2][0].atan2(delta_mat[2][2]);
        {
            let bone = &mut self.bones[bone_index];
            bone.roll = new_roll;
            bone.arm_head = new_arm_head;
            bone.arm_tail = new_arm_tail;
            bone.head = new_head;
            bone.tail = new_tail;
            if do_props {
                bone.rad_head *= scale;
                bone.rad_tail *= scale;
                bone.dist *= scale;
                bone.xwidth *= scale;
                bone.zwidth *= scale;
            }
        }
        // Recompute arm_mat/bone_mat for this bone only (children recurse).
        let saved_children = std::mem::take(&mut self.bones[bone_index].children);
        self.where_is_bone(bone_index);
        self.bones[bone_index].children = saved_children;
        // where_is_bone recomputed arm_head/arm_tail from head/tail; restore
        // the directly transformed values to avoid drift.
        self.bones[bone_index].arm_head = new_arm_head;
        self.bones[bone_index].arm_tail = new_arm_tail;
        let arm_mat3 = mat3_from_mat4(self.bones[bone_index].arm_mat);
        self.bones[bone_index].arm_roll = mat3_to_vec_roll(arm_mat3).1;
        let children = self.bones[bone_index].children.clone();
        for child in children {
            self.transform_recurse(child, mat, do_props, mat3, scale, Some(bone_index));
        }
    }
}

// ---- bone parent transform ------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct BoneParentTransform {
    pub rotscale_mat: Mat4,
    pub loc_mat: Mat4,
    pub post_scale: Vec3,
}

impl BoneParentTransform {
    pub fn clear() -> Self {
        Self { rotscale_mat: mat4_identity(), loc_mat: mat4_identity(), post_scale: [1.0; 3] }
    }
    pub fn invert(&mut self) {
        self.rotscale_mat = mat4_inverse(self.rotscale_mat);
        self.loc_mat = mat4_inverse(self.loc_mat);
        for s in &mut self.post_scale {
            *s = if *s != 0.0 { 1.0 / *s } else { 0.0 };
        }
    }
    pub fn combine(in1: &Self, in2: &Self) -> Self {
        Self {
            rotscale_mat: mat4_mul(in1.rotscale_mat, in2.rotscale_mat),
            loc_mat: mat4_mul(in1.loc_mat, in2.loc_mat),
            post_scale: [
                in1.post_scale[0] * in2.post_scale[0],
                in1.post_scale[1] * in2.post_scale[1],
                in1.post_scale[2] * in2.post_scale[2],
            ],
        }
    }
    pub fn apply(&self, inmat: Mat4) -> Mat4 {
        let tmploc = [inmat[3][0], inmat[3][1], inmat[3][2]];
        let mut out = mat4_mul(self.rotscale_mat, inmat);
        let loc = mat4_transform_point(self.loc_mat, tmploc);
        out[3] = [loc[0], loc[1], loc[2], 1.0];
        mat4_rescale(out, self.post_scale)
    }
}

/// Upstream `BKE_bone_parent_transform_calc_from_matrices`.
pub fn bone_parent_transform_calc_from_matrices(
    bone_flag: i32,
    inherit_scale_mode: i32,
    offs_bone: Mat4,
    parent_arm_mat: Option<Mat4>,
    parent_pose_mat: Option<Mat4>,
) -> BoneParentTransform {
    let mut bpt = BoneParentTransform::clear();
    if let Some(parent_pose_mat) = parent_pose_mat {
        let parent_arm_mat = parent_arm_mat.unwrap_or_else(mat4_identity);
        let use_rotation = bone_flag & BONE_HINGE == 0;
        let full_transform = use_rotation && inherit_scale_mode == BONE_INHERIT_SCALE_FULL;
        if full_transform {
            bpt.rotscale_mat = mat4_mul(parent_pose_mat, offs_bone);
        } else {
            let mut tmat;
            if use_rotation {
                tmat = parent_pose_mat;
                match inherit_scale_mode {
                    BONE_INHERIT_SCALE_FULL | BONE_INHERIT_SCALE_FIX_SHEAR => {}
                    BONE_INHERIT_SCALE_NONE | BONE_INHERIT_SCALE_AVERAGE => {
                        tmat = mat4_orthogonalize_y(tmat, false);
                    }
                    BONE_INHERIT_SCALE_ALIGNED => {
                        tmat = mat4_orthogonalize_y(tmat, false);
                        let (normalized, size) = mat4_normalize(tmat);
                        tmat = normalized;
                        bpt.post_scale = size;
                    }
                    _ => {
                        // NONE_LEGACY: remove only scale.
                        tmat = mat4_normalize(tmat).0;
                    }
                }
            } else {
                tmat = parent_arm_mat;
                match inherit_scale_mode {
                    BONE_INHERIT_SCALE_FULL | BONE_INHERIT_SCALE_FIX_SHEAR => {
                        let size = mat4_to_size(parent_pose_mat);
                        tmat = mat4_rescale(tmat, size);
                    }
                    BONE_INHERIT_SCALE_ALIGNED => {
                        bpt.post_scale = mat4_to_size(parent_pose_mat);
                    }
                    _ => {}
                }
            }
            if inherit_scale_mode == BONE_INHERIT_SCALE_AVERAGE {
                let avg = mat3_det(mat3_from_mat4(parent_pose_mat)).abs().cbrt();
                for c in 0..3 {
                    for r in 0..3 {
                        tmat[c][r] *= avg;
                    }
                }
            }
            bpt.rotscale_mat = mat4_mul(tmat, offs_bone);
            if inherit_scale_mode == BONE_INHERIT_SCALE_FIX_SHEAR {
                bpt.rotscale_mat = mat4_orthogonalize_y(bpt.rotscale_mat, true);
            }
        }
        if bone_flag & BONE_NO_LOCAL_LOCATION != 0 {
            let mut bone_loc = mat4_identity();
            let loc = mat4_transform_point(
                parent_pose_mat,
                [offs_bone[3][0], offs_bone[3][1], offs_bone[3][2]],
            );
            bone_loc[3] = [loc[0], loc[1], loc[2], 1.0];
            let bone_rotscale = mat4_from_mat3(mat3_from_mat4(parent_pose_mat));
            bpt.loc_mat = mat4_mul(bone_loc, bone_rotscale);
        } else if !full_transform {
            bpt.loc_mat = mat4_mul(parent_pose_mat, offs_bone);
        } else {
            bpt.loc_mat = bpt.rotscale_mat;
        }
    } else {
        bpt.rotscale_mat = offs_bone;
        if bone_flag & BONE_NO_LOCAL_LOCATION != 0 {
            bpt.loc_mat = mat4_identity();
            bpt.loc_mat[3] = offs_bone[3];
        } else {
            bpt.loc_mat = bpt.rotscale_mat;
        }
    }
    bpt
}

pub fn armature_mat_world_to_pose(object_to_world: Mat4, inmat: Mat4) -> Mat4 {
    mat4_mul(inmat, mat4_inverse(object_to_world))
}
pub fn armature_loc_world_to_pose(object_to_world: Mat4, inloc: Vec3) -> Vec3 {
    let mut m = mat4_identity();
    m[3] = [inloc[0], inloc[1], inloc[2], 1.0];
    let out = armature_mat_world_to_pose(object_to_world, m);
    [out[3][0], out[3][1], out[3][2]]
}
pub fn armature_mat_pose_to_delta(pose_mat: Mat4, arm_mat: Mat4) -> Mat4 {
    mat4_mul(mat4_inverse(arm_mat), pose_mat)
}

// ---- pose channels ---------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct BBoneSegmentBoundary {
    pub point: Vec3,
    pub plane_normal: Vec3,
    pub plane_offset: f32,
    pub depth_scale: f32,
}

#[derive(Clone, Debug, Default)]
pub struct BBoneCache {
    pub segments: i32,
    pub rest_mats: Vec<Mat4>,
    pub pose_mats: Vec<Mat4>,
    pub deform_mats: Vec<Mat4>,
    pub dual_quats: Vec<[f32; 8]>,
    pub boundaries: Option<Vec<BBoneSegmentBoundary>>,
    pub arc_length_reciprocal: f32,
}

#[derive(Clone, Debug)]
pub struct PoseChannel {
    pub name: String,
    pub bone_index: i32,
    pub parent: Option<usize>,
    pub child: Option<usize>,
    pub flag: i32,
    pub constflag: i32,
    pub protectflag: i32,
    pub rotmode: i32,
    pub loc: Vec3,
    pub scale: Vec3,
    pub quat: Quat,
    pub eul: Vec3,
    pub rot_axis: Vec3,
    pub rot_angle: f32,
    pub pose_mat: Mat4,
    pub chan_mat: Mat4,
    pub constinv: Mat4,
    pub pose_head: Vec3,
    pub pose_tail: Vec3,
    pub ease1: f32,
    pub ease2: f32,
    pub roll1: f32,
    pub roll2: f32,
    pub curve_in_x: f32,
    pub curve_in_z: f32,
    pub curve_out_x: f32,
    pub curve_out_z: f32,
    pub scale_in: Vec3,
    pub scale_out: Vec3,
    pub bbone_prev: Option<usize>,
    pub bbone_next: Option<usize>,
    pub custom_tx: Option<usize>,
    pub has_constraints: bool,
    pub bbone_cache: BBoneCache,
    pub deform_dual_quat: [f32; 8],
}

impl Default for PoseChannel {
    fn default() -> Self {
        Self {
            name: String::new(),
            bone_index: BONE_INDEX_UNKNOWN,
            parent: None,
            child: None,
            flag: 0,
            constflag: 0,
            protectflag: 0,
            rotmode: ROT_MODE_QUAT,
            loc: [0.0; 3],
            scale: [1.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            eul: [0.0; 3],
            rot_axis: [0.0, 1.0, 0.0],
            rot_angle: 0.0,
            pose_mat: mat4_identity(),
            chan_mat: mat4_identity(),
            constinv: mat4_identity(),
            pose_head: [0.0; 3],
            pose_tail: [0.0; 3],
            ease1: 1.0,
            ease2: 1.0,
            roll1: 0.0,
            roll2: 0.0,
            curve_in_x: 0.0,
            curve_in_z: 0.0,
            curve_out_x: 0.0,
            curve_out_z: 0.0,
            scale_in: [1.0; 3],
            scale_out: [1.0; 3],
            bbone_prev: None,
            bbone_next: None,
            custom_tx: None,
            has_constraints: false,
            bbone_cache: BBoneCache::default(),
            deform_dual_quat: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        }
    }
}

impl PoseChannel {
    pub fn rot_to_mat3(&self) -> Mat3 {
        if self.rotmode > 0 {
            eul_to_mat3(self.eul, self.rotmode)
        } else if self.rotmode == ROT_MODE_AXISANGLE {
            axis_angle_to_mat3(self.rot_axis, self.rot_angle)
        } else {
            quat_to_mat3(quat_normalize(self.quat))
        }
    }
    pub fn rot_to_quat(&self) -> Quat {
        if self.rotmode > 0 {
            eul_to_quat(self.eul, self.rotmode)
        } else if self.rotmode == ROT_MODE_AXISANGLE {
            axis_angle_to_quat(self.rot_axis, self.rot_angle)
        } else {
            quat_normalize(self.quat)
        }
    }
    pub fn mat3_to_rot(&mut self, mat: Mat3) {
        match self.rotmode {
            ROT_MODE_QUAT => self.quat = mat3_to_quat(mat),
            ROT_MODE_AXISANGLE => {
                let (axis, angle) = quat_to_axis_angle(mat3_to_quat(mat));
                self.rot_axis = axis;
                self.rot_angle = angle;
            }
            mode => self.eul = mat3_to_eul(mat, mode),
        }
    }
    pub fn quat_to_rot(&mut self, quat: Quat) {
        match self.rotmode {
            ROT_MODE_QUAT => self.quat = quat_normalize(quat),
            ROT_MODE_AXISANGLE => {
                let (axis, angle) = quat_to_axis_angle(quat);
                self.rot_axis = axis;
                self.rot_angle = angle;
            }
            mode => self.eul = quat_to_eul(quat, mode),
        }
    }
    /// Upstream `BKE_pchan_apply_mat4`.
    pub fn apply_mat4(&mut self, mat: Mat4) {
        self.loc = [mat[3][0], mat[3][1], mat[3][2]];
        self.scale = mat4_to_size(mat);
        let (normalized, _) = mat4_normalize(mat);
        self.mat3_to_rot(mat3_from_mat4(normalized));
    }
    /// Upstream `BKE_pchan_to_mat4`.
    pub fn to_mat4(&self, bone_connected: bool) -> Mat4 {
        let mut smat = mat3_identity();
        smat[0][0] = self.scale[0];
        smat[1][1] = self.scale[1];
        smat[2][2] = self.scale[2];
        let tmat = mat3_mul(self.rot_to_mat3(), smat);
        let mut out = mat4_from_mat3(tmat);
        if !bone_connected {
            out[3] = [self.loc[0], self.loc[1], self.loc[2], 1.0];
        }
        out
    }

    // Protected setters: lock bits OB_LOCK_* (loc 1,2,4; rot 8,16,32,64 for
    // w,x,y,z in quat form; scale 128,256,512 in upstream object flags).
    pub fn protected_location_set(&mut self, location: Vec3) {
        for i in 0..3 {
            if self.protectflag & (1 << i) == 0 {
                self.loc[i] = location[i];
            }
        }
    }
    pub fn protected_scale_set(&mut self, scale: Vec3) {
        for i in 0..3 {
            if self.protectflag & (1 << (7 + i)) == 0 {
                self.scale[i] = scale[i];
            }
        }
    }
    pub fn protected_rotation_quaternion_set(&mut self, quat: Quat) {
        // OB_LOCK_ROTW/X/Y/Z are bits 3,4,5,6.
        for i in 0..4 {
            if self.protectflag & (1 << (3 + i)) == 0 {
                self.quat[i] = quat[i];
            }
        }
    }
    pub fn protected_rotation_euler_set(&mut self, euler: Vec3) {
        for i in 0..3 {
            if self.protectflag & (1 << (4 + i)) == 0 {
                self.eul[i] = euler[i];
            }
        }
    }
    pub fn protected_rotation_axisangle_set(&mut self, axis: Vec3, angle: f32) {
        for i in 0..3 {
            if self.protectflag & (1 << (4 + i)) == 0 {
                self.rot_axis[i] = axis[i];
            }
        }
        if self.protectflag & (1 << 3) == 0 {
            self.rot_angle = angle;
        }
    }
    pub fn protected_rotation_set(&mut self, mat: Mat3) {
        match self.rotmode {
            ROT_MODE_QUAT => {
                let quat = mat3_to_quat(mat);
                self.protected_rotation_quaternion_set(quat);
            }
            ROT_MODE_AXISANGLE => {
                let (axis, angle) = quat_to_axis_angle(mat3_to_quat(mat));
                self.protected_rotation_axisangle_set(axis, angle);
            }
            mode => {
                let euler = mat3_to_eul(mat, mode);
                self.protected_rotation_euler_set(euler);
            }
        }
    }
}

/// Upstream `BKE_rotMode_change_values`.
pub fn rotmode_change_values(
    quat: &mut Quat,
    eul: &mut Vec3,
    axis: &mut Vec3,
    angle: &mut f32,
    old_mode: i32,
    new_mode: i32,
) {
    if new_mode > 0 {
        if old_mode == ROT_MODE_AXISANGLE {
            *eul = quat_to_eul(axis_angle_to_quat(*axis, *angle), new_mode);
        } else if old_mode == ROT_MODE_QUAT {
            *quat = quat_normalize(*quat);
            *eul = quat_to_eul(*quat, new_mode);
        }
    } else if new_mode == ROT_MODE_QUAT {
        if old_mode == ROT_MODE_AXISANGLE {
            *quat = axis_angle_to_quat(*axis, *angle);
        } else if old_mode > 0 {
            *quat = eul_to_quat(*eul, old_mode);
        }
    } else if new_mode == ROT_MODE_AXISANGLE {
        if old_mode > 0 {
            let (a, ang) = quat_to_axis_angle(eul_to_quat(*eul, old_mode));
            *axis = a;
            *angle = ang;
        } else if old_mode == ROT_MODE_QUAT {
            *quat = quat_normalize(*quat);
            let (a, ang) = quat_to_axis_angle(*quat);
            *axis = a;
            *angle = ang;
        }
        if axis[0] == axis[1] && axis[1] == axis[2] {
            axis[1] = 1.0;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Pose {
    pub channels: Vec<PoseChannel>,
    pub flag: i32,
    pub cyclic_offset: Vec3,
    pub bones_generation_count: u64,
}

impl Pose {
    pub fn channel_find_name(&self, name: &str) -> Option<usize> {
        self.channels.iter().position(|c| c.name == name)
    }
    pub fn clear_pointers(&mut self) {
        for channel in &mut self.channels {
            channel.bone_index = BONE_INDEX_UNKNOWN;
            channel.child = None;
        }
    }
    /// Upstream `BKE_pose_channels_clear_with_null_bone` (driver removal
    /// omitted). Returns how many channels were removed.
    pub fn channels_clear_with_null_bone(&mut self, armature: &Armature) -> usize {
        let before = self.channels.len();
        self.channels.retain(|c| armature.find_bone_name(&c.name).is_some());
        before - self.channels.len()
    }
}

/// Upstream `BKE_pose_rebuild` / `rebuild_pose_from_armature`: ensure a
/// channel per bone in depth-first order, wire parents and connected-child
/// links, drop orphan channels, re-resolve B-Bone handles and custom_tx.
pub fn pose_rebuild(pose: &mut Pose, armature: &mut Armature) {
    pose.clear_pointers();
    let order = armature.foreach_bone();
    // Reorder/create channels to match bone order, preserving existing data.
    let mut old: Vec<PoseChannel> = std::mem::take(&mut pose.channels);
    let mut channels: Vec<PoseChannel> = Vec::with_capacity(order.len());
    for (bone_index, &bone_idx) in order.iter().enumerate() {
        let bone = &armature.bones[bone_idx];
        let mut channel = match old.iter().position(|c| c.name == bone.name) {
            Some(pos) => old.remove(pos),
            None => PoseChannel { name: bone.name.clone(), ..Default::default() },
        };
        channel.bone_index = bone_index as i32;
        channel.parent = bone
            .parent
            .and_then(|p| order.iter().position(|&i| i == p));
        channels.push(channel);
    }
    pose.channels = channels;
    // Connected-child tracking for B-Bones.
    for (i, &bone_idx) in order.iter().enumerate() {
        if armature.bones[bone_idx].flag & BONE_CONNECTED != 0 {
            if let Some(parent) = pose.channels[i].parent {
                pose.channels[parent].child = Some(i);
            }
        }
    }
    // B-Bone custom handles by bone name -> channel index.
    for (i, &bone_idx) in order.iter().enumerate() {
        let prev_name = armature.bones[bone_idx]
            .bbone_prev
            .map(|b| armature.bones[b].name.clone());
        let next_name = armature.bones[bone_idx]
            .bbone_next
            .map(|b| armature.bones[b].name.clone());
        let prev_channel = prev_name.as_deref().and_then(|n| pose.channel_find_name(n));
        let next_channel = next_name.as_deref().and_then(|n| pose.channel_find_name(n));
        pose.channels[i].bbone_prev = prev_channel;
        pose.channels[i].bbone_next = next_channel;
        if let Some(custom) = pose.channels[i].custom_tx {
            if custom >= pose.channels.len() {
                pose.channels[i].custom_tx = None;
            }
        }
    }
    pose.flag &= !POSE_RECALC;
    pose.flag |= POSE_WAS_REBUILT;
    if !armature.is_bones_array_valid() {
        armature.rebuild_bone_array();
    }
    pose.bones_generation_count = armature.bones_generation_count;
}

pub fn pose_ensure(pose: &mut Option<Pose>, armature: &mut Armature) {
    let needs = match pose {
        None => true,
        Some(p) => p.flag & POSE_RECALC != 0,
    };
    if needs {
        let mut p = pose.take().unwrap_or_default();
        pose_rebuild(&mut p, armature);
        *pose = Some(p);
    }
}

/// Upstream `BKE_pose_ensure_bone_indices`.
pub fn pose_ensure_bone_indices(pose: &mut Pose, armature: &mut Armature) {
    if pose.bones_generation_count != armature.bones_generation_count
        || !armature.is_bones_array_valid()
    {
        for channel in &mut pose.channels {
            channel.bone_index = BONE_INDEX_UNKNOWN;
        }
        for (index, &bone_idx) in armature.foreach_bone().iter().enumerate() {
            if let Some(ci) = pose.channel_find_name(&armature.bones[bone_idx].name) {
                pose.channels[ci].bone_index = index as i32;
            }
        }
        if !armature.is_bones_array_valid() {
            armature.rebuild_bone_array();
        }
        pose.bones_generation_count = armature.bones_generation_count;
    }
}

/// Bone parent transform for a channel (upstream
/// `BKE_bone_parent_transform_calc_from_pchan`).
pub fn bone_parent_transform_calc_from_pchan(
    pose: &Pose,
    armature: &Armature,
    channel_index: usize,
) -> BoneParentTransform {
    let channel = &pose.channels[channel_index];
    let bone_idx = armature
        .find_bone_name(&channel.name)
        .unwrap_or(channel_index.min(armature.bones.len().saturating_sub(1)));
    let bone = &armature.bones[bone_idx];
    match channel.parent {
        Some(parent_channel) => {
            let offs = armature.bone_offset_matrix(bone_idx);
            let parent_bone = bone.parent.map(|p| armature.bones[p].arm_mat);
            bone_parent_transform_calc_from_matrices(
                bone.flag,
                bone.inherit_scale_mode,
                offs,
                parent_bone,
                Some(pose.channels[parent_channel].pose_mat),
            )
        }
        None => bone_parent_transform_calc_from_matrices(
            bone.flag,
            bone.inherit_scale_mode,
            bone.arm_mat,
            None,
            None,
        ),
    }
}

pub fn armature_mat_bone_to_pose(pose: &Pose, armature: &Armature, channel: usize, inmat: Mat4) -> Mat4 {
    bone_parent_transform_calc_from_pchan(pose, armature, channel).apply(inmat)
}
pub fn armature_mat_pose_to_bone(pose: &Pose, armature: &Armature, channel: usize, inmat: Mat4) -> Mat4 {
    let mut bpt = bone_parent_transform_calc_from_pchan(pose, armature, channel);
    bpt.invert();
    bpt.apply(inmat)
}
pub fn armature_loc_pose_to_bone(pose: &Pose, armature: &Armature, channel: usize, inloc: Vec3) -> Vec3 {
    let mut m = mat4_identity();
    m[3] = [inloc[0], inloc[1], inloc[2], 1.0];
    let out = armature_mat_pose_to_bone(pose, armature, channel, m);
    [out[3][0], out[3][1], out[3][2]]
}

/// Upstream `BKE_pose_where_is_bone_tail`.
pub fn pose_where_is_bone_tail(channel: &mut PoseChannel, bone_length: f32) {
    let y_axis = [channel.pose_mat[1][0], channel.pose_mat[1][1], channel.pose_mat[1][2]];
    channel.pose_tail = v3_add(channel.pose_head, v3_scale(y_axis, bone_length));
}

/// Upstream `BKE_pose_where_is_bone` without constraint solving; the hook
/// stands in for `BKE_constraints_solve` and runs before head/tail update,
/// with connected-bone head restoration afterwards.
pub fn pose_where_is_bone(
    pose: &mut Pose,
    armature: &Armature,
    channel_index: usize,
    do_extra: bool,
    constraint_hook: &mut dyn FnMut(&mut PoseChannel),
) {
    let bone_idx = armature.find_bone_name(&pose.channels[channel_index].name);
    let (connected, bone_length) = match bone_idx {
        Some(bi) => (
            armature.bones[bi].flag & BONE_CONNECTED != 0,
            armature.bones[bi].length,
        ),
        None => (false, 0.0),
    };
    pose.channels[channel_index].chan_mat = if do_extra {
        pose.channels[channel_index].to_mat4(connected)
    } else {
        mat4_identity()
    };
    let chan_mat = pose.channels[channel_index].chan_mat;
    let mut pose_mat = armature_mat_bone_to_pose(pose, armature, channel_index, chan_mat);
    if pose.channels[channel_index].parent.is_none() {
        if let Some(bi) = bone_idx {
            if armature.bones[bi].flag & BONE_NO_CYCLICOFFSET == 0 {
                for i in 0..3 {
                    pose_mat[3][i] += pose.cyclic_offset[i];
                }
            }
        }
    }
    pose.channels[channel_index].pose_mat = pose_mat;
    if do_extra && pose.channels[channel_index].has_constraints {
        let saved_loc = [
            pose_mat[3][0],
            pose_mat[3][1],
            pose_mat[3][2],
        ];
        constraint_hook(&mut pose.channels[channel_index]);
        if connected {
            pose.channels[channel_index].pose_mat[3] =
                [saved_loc[0], saved_loc[1], saved_loc[2], 1.0];
        }
    }
    let head = {
        let m = pose.channels[channel_index].pose_mat;
        [m[3][0], m[3][1], m[3][2]]
    };
    pose.channels[channel_index].pose_head = head;
    pose_where_is_bone_tail(&mut pose.channels[channel_index], bone_length);
}

/// Upstream `BKE_pose_where_is` (IK trees omitted; channels are already in
/// hierarchical order). Rest/edit pose copies rest matrices.
pub fn pose_where_is(pose: &mut Pose, armature: &Armature, rest_position: bool) {
    if rest_position || !armature.edit_bones.is_empty() {
        for channel in &mut pose.channels {
            if let Some(bi) = armature.find_bone_name(&channel.name) {
                channel.pose_mat = armature.bones[bi].arm_mat;
                channel.pose_head = armature.bones[bi].arm_head;
                channel.pose_tail = armature.bones[bi].arm_tail;
            }
        }
    } else {
        for channel in &mut pose.channels {
            channel.flag &= !(POSE_DONE | POSE_CHAIN | POSE_IKTREE | POSE_IKSPLINE);
        }
        for i in 0..pose.channels.len() {
            if pose.channels[i].flag & POSE_DONE == 0 {
                pose_where_is_bone(pose, armature, i, true, &mut |_| {});
            }
        }
    }
    // Deform matrices: chan_mat = pose_mat * inverse(arm_mat).
    for channel in &mut pose.channels {
        if let Some(bi) = armature.find_bone_name(&channel.name) {
            channel.chan_mat =
                mat4_mul(channel.pose_mat, mat4_inverse(armature.bones[bi].arm_mat));
        }
    }
}

/// Head/tail bounds over visible (and optionally selected) channels.
/// Upstream `BKE_pose_minmax` / `BKE_armature_min_max`.
pub fn pose_minmax(
    pose: &Pose,
    armature: &Armature,
    use_select: bool,
    is_visible: &dyn Fn(&str) -> bool,
    is_selected: &dyn Fn(&str) -> bool,
) -> Option<(Vec3, Vec3)> {
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    let mut found = false;
    for channel in &pose.channels {
        if armature.find_bone_name(&channel.name).is_none() {
            continue;
        }
        if !is_visible(&channel.name) {
            continue;
        }
        if use_select && !is_selected(&channel.name) {
            continue;
        }
        for point in [channel.pose_head, channel.pose_tail] {
            for i in 0..3 {
                min[i] = min[i].min(point[i]);
                max[i] = max[i].max(point[i]);
            }
        }
        found = true;
    }
    found.then_some((min, max))
}

/// Upstream `BKE_armature_ik_solver_find_root`.
pub fn ik_solver_find_root(pose: &Pose, mut channel: usize, rootbone: i32, include_tip: bool) -> Option<usize> {
    if !include_tip {
        channel = pose.channels[channel].parent?;
    }
    let mut segcount = 0;
    while let Some(parent) = pose.channels[channel].parent {
        segcount += 1;
        if segcount == rootbone {
            break;
        }
        channel = parent;
    }
    Some(channel)
}

/// Upstream `BKE_armature_splineik_solver_find_root`.
pub fn splineik_solver_find_root(pose: &Pose, mut channel: usize, chainlen: i32) -> usize {
    let mut segcount = 0;
    while let Some(parent) = pose.channels[channel].parent {
        segcount += 1;
        if segcount == chainlen {
            break;
        }
        channel = parent;
    }
    channel
}

// ---- B-Bone spline ---------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct BBoneSplineParameters {
    pub segments: i32,
    pub length: f32,
    pub do_scale: bool,
    pub scale: Vec3,
    pub use_prev: bool,
    pub use_next: bool,
    pub prev_bbone: bool,
    pub next_bbone: bool,
    pub prev_h: Vec3,
    pub next_h: Vec3,
    pub prev_mat: Mat4,
    pub next_mat: Mat4,
    pub ease1: f32,
    pub ease2: f32,
    pub roll1: f32,
    pub roll2: f32,
    pub scale_in: Vec3,
    pub scale_out: Vec3,
    pub curve_in_x: f32,
    pub curve_in_z: f32,
    pub curve_out_x: f32,
    pub curve_out_z: f32,
}

/// Upstream `BKE_pchan_bbone_handles_get`: returns (prev, next) channel
/// indices. AUTO prev = connected parent, AUTO next = connected child.
pub fn pchan_bbone_handles_get(
    pose: &Pose,
    armature: &Armature,
    channel_index: usize,
) -> (Option<usize>, Option<usize>) {
    let channel = &pose.channels[channel_index];
    let bone = armature.find_bone_name(&channel.name).map(|i| &armature.bones[i]);
    let prev = match bone {
        Some(b) if b.bbone_prev_type == BBONE_HANDLE_AUTO => {
            if b.flag & BONE_CONNECTED != 0 { channel.parent } else { None }
        }
        _ => channel.bbone_prev,
    };
    let next = match bone {
        Some(b) if b.bbone_next_type == BBONE_HANDLE_AUTO => channel.child,
        _ => channel.bbone_next,
    };
    (prev, next)
}

/// Upstream `BKE_pchan_bbone_spline_params_get`.
pub fn pchan_bbone_spline_params_get(
    pose: &Pose,
    armature: &Armature,
    channel_index: usize,
    rest: bool,
) -> BBoneSplineParameters {
    let channel = &pose.channels[channel_index];
    let bone_idx = armature.find_bone_name(&channel.name).unwrap_or(0);
    let bone = &armature.bones[bone_idx];
    let mut param = BBoneSplineParameters {
        segments: bone.segments,
        length: bone.length,
        scale: [1.0; 3],
        scale_in: [1.0; 3],
        scale_out: [1.0; 3],
        prev_mat: mat4_identity(),
        next_mat: mat4_identity(),
        ..Default::default()
    };
    if !rest {
        let scale = mat4_to_size(channel.pose_mat);
        if (scale[0] - scale[1]).abs() > 1e-6 || (scale[1] - scale[2]).abs() > 1e-6 {
            param.do_scale = true;
            param.scale = scale;
        }
    }
    let (prev, next) = pchan_bbone_handles_get(pose, armature, channel_index);
    let imat = if rest {
        mat4_inverse(bone.arm_mat)
    } else if param.do_scale {
        mat4_inverse(mat4_normalize(channel.pose_mat).0)
    } else {
        mat4_inverse(channel.pose_mat)
    };
    let mut prev_scale = [1.0f32; 3];
    let mut next_scale = [1.0f32; 3];

    if let Some(prev_idx) = prev {
        let prev_channel = &pose.channels[prev_idx];
        let prev_bone = armature
            .find_bone_name(&prev_channel.name)
            .map(|i| &armature.bones[i]);
        param.use_prev = true;
        let mut done = false;
        let h1 = match bone.bbone_prev_type {
            BBONE_HANDLE_RELATIVE => {
                if rest {
                    param.prev_h = [0.0; 3];
                    done = true;
                    [0.0; 3]
                } else {
                    let delta = v3_sub(
                        prev_channel.pose_head,
                        prev_bone.map(|b| b.arm_head).unwrap_or([0.0; 3]),
                    );
                    v3_sub(channel.pose_head, delta)
                }
            }
            BBONE_HANDLE_TANGENT => {
                if rest {
                    let delta = prev_bone
                        .map(|b| v3_sub(b.arm_tail, b.arm_head))
                        .unwrap_or([0.0; 3]);
                    v3_sub(bone.arm_head, delta)
                } else {
                    let delta = v3_sub(prev_channel.pose_tail, prev_channel.pose_head);
                    v3_sub(channel.pose_head, delta)
                }
            }
            _ => {
                param.prev_bbone = prev_bone.map(|b| b.segments > 1).unwrap_or(false);
                if rest {
                    prev_bone.map(|b| b.arm_head).unwrap_or([0.0; 3])
                } else {
                    prev_channel.pose_head
                }
            }
        };
        if !done {
            param.prev_h = mat4_transform_point(imat, h1);
        }
        if !param.prev_bbone {
            let prev_mat = if rest {
                prev_bone.map(|b| b.arm_mat).unwrap_or_else(mat4_identity)
            } else {
                prev_channel.pose_mat
            };
            param.prev_mat = mat4_mul(imat, prev_mat);
            if bone.bbone_prev_flag & BBONE_HANDLE_SCALE_ANY != 0 && !rest {
                let local = armature_mat_pose_to_bone(pose, armature, prev_idx, prev_channel.pose_mat);
                prev_scale = mat4_to_size(local);
            }
        }
    }

    if let Some(next_idx) = next {
        let next_channel = &pose.channels[next_idx];
        let next_bone = armature
            .find_bone_name(&next_channel.name)
            .map(|i| &armature.bones[i]);
        param.use_next = true;
        let mut done = false;
        let h2 = match bone.bbone_next_type {
            BBONE_HANDLE_RELATIVE => {
                if rest {
                    param.next_h = [0.0, param.length, 0.0];
                    done = true;
                    [0.0; 3]
                } else {
                    let delta = v3_sub(
                        next_channel.pose_head,
                        next_bone.map(|b| b.arm_head).unwrap_or([0.0; 3]),
                    );
                    v3_add(channel.pose_tail, delta)
                }
            }
            BBONE_HANDLE_TANGENT => {
                if rest {
                    let delta = next_bone
                        .map(|b| v3_sub(b.arm_tail, b.arm_head))
                        .unwrap_or([0.0; 3]);
                    v3_add(bone.arm_tail, delta)
                } else {
                    let delta = v3_sub(next_channel.pose_tail, next_channel.pose_head);
                    v3_add(channel.pose_tail, delta)
                }
            }
            _ => {
                param.next_bbone = next_bone.map(|b| b.segments > 1).unwrap_or(false);
                if rest {
                    next_bone.map(|b| b.arm_tail).unwrap_or([0.0; 3])
                } else {
                    next_channel.pose_tail
                }
            }
        };
        if !done {
            param.next_h = mat4_transform_point(imat, h2);
        }
        let next_mat = if rest {
            next_bone.map(|b| b.arm_mat).unwrap_or_else(mat4_identity)
        } else {
            next_channel.pose_mat
        };
        param.next_mat = mat4_mul(imat, next_mat);
        if bone.bbone_next_flag & BBONE_HANDLE_SCALE_ANY != 0 && !rest {
            let local = armature_mat_pose_to_bone(pose, armature, next_idx, next_channel.pose_mat);
            next_scale = mat4_to_size(local);
        }
    }

    param.ease1 = bone.ease1 + if rest { 0.0 } else { channel.ease1 };
    param.ease2 = bone.ease2 + if rest { 0.0 } else { channel.ease2 };
    param.roll1 = bone.roll1 + if rest { 0.0 } else { channel.roll1 };
    param.roll2 = bone.roll2 + if rest { 0.0 } else { channel.roll2 };
    if bone.bbone_flag & BBONE_ADD_PARENT_END_ROLL != 0 {
        if let Some(prev_idx) = prev {
            if let Some(prev_bone) =
                armature.find_bone_name(&pose.channels[prev_idx].name).map(|i| &armature.bones[i])
            {
                param.roll1 += prev_bone.roll2;
            }
            if !rest {
                param.roll1 += pose.channels[prev_idx].roll2;
            }
        }
    }
    param.scale_in = bone.scale_in;
    param.scale_out = bone.scale_out;
    if !rest {
        for i in 0..3 {
            param.scale_in[i] *= channel.scale_in[i];
            param.scale_out[i] *= channel.scale_out[i];
        }
    }
    param.curve_in_x = bone.curve_in_x + if rest { 0.0 } else { channel.curve_in_x };
    param.curve_in_z = bone.curve_in_z + if rest { 0.0 } else { channel.curve_in_z };
    param.curve_out_x = bone.curve_out_x + if rest { 0.0 } else { channel.curve_out_x };
    param.curve_out_z = bone.curve_out_z + if rest { 0.0 } else { channel.curve_out_z };
    if bone.bbone_flag & BBONE_SCALE_EASING != 0 {
        param.ease1 *= param.scale_in[1];
        param.curve_in_x *= param.scale_in[1];
        param.curve_in_z *= param.scale_in[1];
        param.ease2 *= param.scale_out[1];
        param.curve_out_x *= param.scale_out[1];
        param.curve_out_z *= param.scale_out[1];
    }
    if bone.bbone_prev_flag & BBONE_HANDLE_SCALE_X != 0 {
        param.scale_in[0] *= prev_scale[0];
    }
    if bone.bbone_prev_flag & BBONE_HANDLE_SCALE_Y != 0 {
        param.scale_in[1] *= prev_scale[1];
    }
    if bone.bbone_prev_flag & BBONE_HANDLE_SCALE_Z != 0 {
        param.scale_in[2] *= prev_scale[2];
    }
    if bone.bbone_prev_flag & BBONE_HANDLE_SCALE_EASE != 0 {
        param.ease1 *= prev_scale[1];
        param.curve_in_x *= prev_scale[1];
        param.curve_in_z *= prev_scale[1];
    }
    if bone.bbone_next_flag & BBONE_HANDLE_SCALE_X != 0 {
        param.scale_out[0] *= next_scale[0];
    }
    if bone.bbone_next_flag & BBONE_HANDLE_SCALE_Y != 0 {
        param.scale_out[1] *= next_scale[1];
    }
    if bone.bbone_next_flag & BBONE_HANDLE_SCALE_Z != 0 {
        param.scale_out[2] *= next_scale[2];
    }
    if bone.bbone_next_flag & BBONE_HANDLE_SCALE_EASE != 0 {
        param.ease2 *= next_scale[1];
        param.curve_out_x *= next_scale[1];
        param.curve_out_z *= next_scale[1];
    }
    param
}

/// Approximation of `cubic_tangent_factor_circle_v3`: grows with the bend
/// between handle directions, zero when straight.
fn cubic_tangent_factor_circle(h1: Vec3, h2: Vec3) -> f32 {
    let dot = v3_dot(v3_normalize(h1), v3_normalize(h2)).clamp(-1.0, 1.0);
    0.25 * (2.0 * (1.0 - dot)).sqrt()
}

/// Upstream `BKE_pchan_bbone_handles_compute`: returns (h1, roll1, h2, roll2).
pub fn pchan_bbone_handles_compute(
    param: &BBoneSplineParameters,
    ease: bool,
    offsets: bool,
) -> (Vec3, f32, Vec3, f32) {
    let mut length = param.length;
    if param.do_scale {
        length *= param.scale[1];
    }
    let epsilon = 1e-5 * length;
    let (mut h1, mut roll1, mut h2, mut roll2);
    if param.use_prev {
        h1 = param.prev_h;
        if param.prev_bbone {
            h1[1] -= length;
        }
        if v3_len(h1) < epsilon {
            h1 = [0.0, -1.0, 0.0];
        }
        h1 = v3_normalize(h1);
        h1 = v3_scale(h1, -1.0);
        roll1 = if param.prev_bbone {
            0.0
        } else {
            mat3_vec_to_roll(mat3_from_mat4(param.prev_mat), h1)
        };
    } else {
        h1 = [0.0, 1.0, 0.0];
        roll1 = 0.0;
    }
    if param.use_next {
        h2 = param.next_h;
        if !param.next_bbone {
            h2[1] -= length;
        }
        if v3_len(h2) < epsilon {
            h2 = [0.0, 1.0, 0.0];
        }
        h2 = v3_normalize(h2);
        roll2 = mat3_vec_to_roll(mat3_from_mat4(param.next_mat), h2);
    } else {
        h2 = [0.0, 1.0, 0.0];
        roll2 = 0.0;
    }
    if ease {
        let circle_factor = length * (cubic_tangent_factor_circle(h1, h2) / 0.75);
        h1 = v3_scale(h1, param.ease1 * circle_factor);
        h2 = v3_scale(h2, -param.ease2 * circle_factor);
    }
    if offsets {
        roll1 += param.roll1;
        roll2 += param.roll2;
        let xscale = if param.do_scale { param.scale[0] } else { 1.0 };
        let zscale = if param.do_scale { param.scale[2] } else { 1.0 };
        h1[0] += param.curve_in_x * xscale;
        h1[2] += param.curve_in_z * zscale;
        h2[0] += param.curve_out_x * xscale;
        h2[2] += param.curve_out_z * zscale;
    }
    (h1, roll1, h2, roll2)
}

fn evaluate_cubic_bezier(control: &[Vec3; 4], t: f32) -> (Vec3, Vec3) {
    let l1 = [
        v3_lerp(control[0], control[1], t),
        v3_lerp(control[1], control[2], t),
        v3_lerp(control[2], control[3], t),
    ];
    let l2 = [v3_lerp(l1[0], l1[1], t), v3_lerp(l1[1], l1[2], t)];
    let tangent = v3_sub(l2[1], l2[0]);
    (v3_add(l2[0], v3_scale(tangent, t)), tangent)
}

/// Upstream `equalize_cubic_bezier`: parameter values giving approximately
/// equally spaced points, weighted by per-segment scales.
fn equalize_cubic_bezier(
    control: &[Vec3; 4],
    temp_segments: usize,
    final_segments: usize,
    segment_scales: &[f32],
) -> Vec<f32> {
    let coords: Vec<Vec3> = (0..=temp_segments)
        .map(|i| evaluate_cubic_bezier(control, i as f32 / temp_segments as f32).0)
        .collect();
    let mut pdist = vec![0.0f32; temp_segments + 1];
    for i in 0..temp_segments {
        pdist[i + 1] = pdist[i] + v3_len(v3_sub(coords[i + 1], coords[i]));
    }
    let sum: f32 = segment_scales.iter().take(final_segments).sum();
    let dist_step = if sum != 0.0 { pdist[temp_segments] / sum } else { 0.0 };
    let mut points = vec![0.0f32; final_segments + 1];
    let (mut dist, mut nr) = (0.0f32, 1usize);
    for i in 1..=final_segments {
        dist += segment_scales[i - 1] * dist_step;
        while nr < temp_segments && dist >= pdist[nr] {
            nr += 1;
        }
        let denom = pdist[nr] - pdist[nr - 1];
        let fac = if denom != 0.0 { (pdist[nr] - dist) / denom } else { 0.0 };
        points[i] = (nr as f32 - fac) / temp_segments as f32;
    }
    points[final_segments] = 1.0;
    points
}

fn make_bbone_spline_matrix(
    param: &BBoneSplineParameters,
    scalemats: Option<(Mat4, Mat4)>,
    pos: Vec3,
    axis: Vec3,
    roll: f32,
    scalex: f32,
    scalez: f32,
) -> Mat4 {
    let mut result = mat4_from_mat3(vec_roll_to_mat3(axis, roll));
    result[3] = [pos[0], pos[1], pos[2], 1.0];
    if param.do_scale {
        if let Some((inv, fwd)) = scalemats {
            result = mat4_mul(inv, mat4_mul(result, fwd));
        }
    }
    for r in 0..3 {
        result[0][r] *= scalex;
        result[2][r] *= scalez;
    }
    result
}

fn ease_handle_axis(deriv1: Vec3, deriv2: Vec3) -> Vec3 {
    const GAP: f32 = 0.1;
    let len2 = v3_dot(deriv2, deriv2);
    if len2 == 0.0 {
        return deriv1;
    }
    let ratio = v3_dot(deriv1, deriv1) / len2;
    if ratio < GAP * GAP {
        v3_add(deriv1, v3_scale(deriv2, GAP - ratio.sqrt()))
    } else {
        deriv1
    }
}

/// Upstream `BKE_pchan_bbone_spline_compute`. For deform, returns
/// segments+1 joint matrices; otherwise `segments` segment matrices.
pub fn pchan_bbone_spline_compute(param: &mut BBoneSplineParameters, for_deform: bool) -> Vec<Mat4> {
    let mut length = param.length;
    let scalemats = if param.do_scale {
        let mut fwd = mat4_identity();
        fwd[0][0] = param.scale[0];
        fwd[1][1] = param.scale[1];
        fwd[2][2] = param.scale[2];
        length *= param.scale[1];
        Some((mat4_inverse(fwd), fwd))
    } else {
        None
    };
    let (h1, roll1, h2, roll2) = pchan_bbone_handles_compute(param, true, true);
    param.segments = param.segments.min(MAX_BBONE_SUBDIV).max(1);
    let segments = param.segments as usize;
    let control = [
        [0.0, 0.0, 0.0],
        h1,
        v3_add([0.0, length, 0.0], h2),
        [0.0, length, 0.0],
    ];
    param.scale_in[1] = param.scale_in[1].max(0.0001);
    param.scale_out[1] = param.scale_out[1].max(0.0001);
    let log_in = param.scale_in[1].ln();
    let log_out = param.scale_out[1].ln();
    let segment_scales: Vec<f32> = (0..segments)
        .map(|i| {
            let fac = if segments > 1 { i as f32 / (segments - 1) as f32 } else { 0.0 };
            (log_in + (log_out - log_in) * fac).exp()
        })
        .collect();
    let bezt_points =
        equalize_cubic_bezier(&control, MAX_BBONE_SUBDIV as usize, segments, &segment_scales);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    if for_deform {
        let deriv1 = [
            v3_sub(control[1], control[0]),
            v3_sub(control[2], control[1]),
            v3_sub(control[3], control[2]),
        ];
        let deriv2 = [v3_sub(deriv1[1], deriv1[0]), v3_sub(deriv1[2], deriv1[1])];
        let mut result = Vec::with_capacity(segments + 1);
        let axis = ease_handle_axis(deriv1[0], deriv2[0]);
        result.push(make_bbone_spline_matrix(
            param, scalemats, control[0], axis, roll1, param.scale_in[0], param.scale_in[2],
        ));
        for a in 1..segments {
            let (cur, axis) = evaluate_cubic_bezier(&control, bezt_points[a]);
            let fac = a as f32 / segments as f32;
            result.push(make_bbone_spline_matrix(
                param,
                scalemats,
                cur,
                axis,
                lerp(roll1, roll2, fac),
                lerp(param.scale_in[0], param.scale_out[0], fac),
                lerp(param.scale_in[2], param.scale_out[2], fac),
            ));
        }
        let axis = ease_handle_axis(deriv1[2], v3_scale(deriv2[1], -1.0));
        result.push(make_bbone_spline_matrix(
            param, scalemats, control[3], axis, roll2, param.scale_out[0], param.scale_out[2],
        ));
        result
    } else {
        let mut result = Vec::with_capacity(segments);
        let mut prev = [0.0; 3];
        for a in 0..segments {
            let (cur, _) = evaluate_cubic_bezier(&control, bezt_points[a + 1]);
            let axis = v3_sub(cur, prev);
            let fac = (a as f32 + 0.5) / segments as f32;
            result.push(make_bbone_spline_matrix(
                param,
                scalemats,
                prev,
                axis,
                lerp(roll1, roll2, fac),
                lerp(param.scale_in[0], param.scale_out[0], fac),
                lerp(param.scale_in[2], param.scale_out[2], fac),
            ));
            prev = cur;
        }
        result
    }
}

/// Dual quaternion from rest matrix + deform matrix (upstream
/// `mat4_to_dquat`): [qr(wxyz), qd(wxyz)].
pub fn mat4_to_dquat(rest_mat: Mat4, deform_mat: Mat4) -> [f32; 8] {
    let full = mat4_mul(deform_mat, rest_mat);
    let (normalized, _) = mat4_normalize(full);
    let qr = mat3_to_quat(mat3_from_mat4(normalized));
    let t = [full[3][0], full[3][1], full[3][2]];
    // qd = 0.5 * t_quat * qr, t_quat = (0, t).
    let tq: Quat = [0.0, t[0], t[1], t[2]];
    let qd = quat_mul(tq, qr);
    [
        qr[0], qr[1], qr[2], qr[3],
        0.5 * qd[0], 0.5 * qd[1], 0.5 * qd[2], 0.5 * qd[3],
    ]
}

/// Upstream `BKE_pchan_bbone_segments_cache_compute`.
pub fn pchan_bbone_segments_cache_compute(
    pose: &mut Pose,
    armature: &Armature,
    channel_index: usize,
) {
    let bone_idx = match armature.find_bone_name(&pose.channels[channel_index].name) {
        Some(i) => i,
        None => return,
    };
    let bone = &armature.bones[bone_idx];
    let segments = bone.segments;
    debug_assert!(segments > 1);
    let use_curved = bone.bbone_mapping_mode == BBONE_MAPPING_CURVED;
    let mut pose_param = pchan_bbone_spline_params_get(pose, armature, channel_index, false);
    let pose_mats = pchan_bbone_spline_compute(&mut pose_param, true);
    let mut rest_param = pchan_bbone_spline_params_get(pose, armature, channel_index, true);
    let rest_mats = pchan_bbone_spline_compute(&mut rest_param, true);

    let channel = &mut pose.channels[channel_index];
    let mut cache = BBoneCache {
        segments,
        rest_mats,
        pose_mats,
        deform_mats: Vec::with_capacity(segments as usize + 2),
        dual_quats: Vec::with_capacity(segments as usize + 1),
        boundaries: None,
        arc_length_reciprocal: 0.0,
    };
    cache.deform_mats.push(mat4_inverse(bone.arm_mat));
    for a in 0..=segments as usize {
        let tmat = mat4_inverse(cache.rest_mats[a]);
        let deform = mat4_mul(
            channel.chan_mat,
            mat4_mul(bone.arm_mat, mat4_mul(cache.pose_mats[a], mat4_mul(tmat, cache.deform_mats[0]))),
        );
        cache.deform_mats.push(deform);
        let rest_world = mat4_normalize(mat4_mul(bone.arm_mat, cache.rest_mats[a])).0;
        cache.dual_quats.push(mat4_to_dquat(rest_world, deform));
    }
    if use_curved {
        cache.boundaries = Some(compute_bbone_segment_boundaries(bone, &cache));
        let boundaries = cache.boundaries.as_ref().unwrap();
        let arc: f32 = boundaries
            .windows(2)
            .map(|w| v3_len(v3_sub(w[1].point, w[0].point)))
            .sum();
        cache.arc_length_reciprocal = if arc != 0.0 { 1.0 / arc } else { 0.0 };
    }
    channel.bbone_cache = cache;
}

fn compute_bbone_segment_boundaries(bone: &Bone, cache: &BBoneCache) -> Vec<BBoneSegmentBoundary> {
    let segments = bone.segments as usize;
    let mut boundaries: Vec<BBoneSegmentBoundary> = (0..=segments)
        .map(|i| {
            let rest = cache.rest_mats[i];
            let point = mat4_transform_point(
                bone.arm_mat,
                [rest[3][0], rest[3][1], rest[3][2]],
            );
            let normal = v3_normalize(mat4_transform_direction(
                bone.arm_mat,
                [rest[1][0], rest[1][1], rest[1][2]],
            ));
            BBoneSegmentBoundary {
                point,
                plane_normal: normal,
                plane_offset: v3_dot(point, normal),
                depth_scale: 0.0,
            }
        })
        .collect();
    let arc_length: f32 = boundaries
        .windows(2)
        .map(|w| v3_len(v3_sub(w[1].point, w[0].point)))
        .sum();
    let bsp_depth = ((segments + 2) as f32).log2().ceil() as usize;
    let straight = v3_len(v3_sub(boundaries[0].point, boundaries[segments].point));
    let max_depth_scale = if arc_length != 0.0 {
        segments as f32 * (straight / arc_length) * 0.222
    } else {
        1.0
    };
    if bsp_depth >= 2 && max_depth_scale != 0.0 {
        let scale_factor = max_depth_scale.max(1.0).powf(1.0 / (bsp_depth - 1) as f32);
        boundaries[0].depth_scale = segments as f32 / max_depth_scale;
        for i in 1..bsp_depth.min(boundaries.len()) {
            boundaries[i].depth_scale = boundaries[i - 1].depth_scale * scale_factor;
        }
    }
    boundaries
}

pub fn pchan_bbone_segments_cache_copy(dst: &mut PoseChannel, src: &PoseChannel) {
    if src.bbone_cache.segments <= 1 {
        dst.bbone_cache = BBoneCache::default();
    } else {
        dst.bbone_cache = src.bbone_cache.clone();
    }
}

/// Upstream `BKE_pchan_bbone_deform_clamp_segment_index`.
pub fn bbone_deform_clamp_segment_index(segments: i32, head_tail: f32) -> (i32, f32) {
    let head_tail = head_tail.clamp(0.0, 1.0);
    let pre_blend = head_tail * segments as f32;
    let index = (pre_blend.floor() as i32).clamp(0, (segments - 1).max(0));
    let blend = (pre_blend - index as f32).clamp(0.0, 1.0);
    (index, blend)
}

/// Upstream `BKE_pchan_bbone_deform_segment_index` (straight + curved BSP).
pub fn pchan_bbone_deform_segment_index(
    channel: &PoseChannel,
    bone: &Bone,
    co: Vec3,
) -> (i32, f32) {
    let cache = &channel.bbone_cache;
    if let Some(boundaries) = &cache.boundaries {
        let segments = cache.segments;
        let mut boundary_dist = vec![0.0f32; boundaries.len()];
        let mut stack: Vec<i32> = Vec::new();
        let (mut start, mut end, mut bias) = (-1i32, segments + 1, 0i32);
        while end - start > 1 {
            let mid = (start + end + bias) / 2;
            let boundary = &boundaries[mid as usize];
            let dist = v3_dot(co, boundary.plane_normal) - boundary.plane_offset;
            stack.push(mid);
            boundary_dist[mid as usize] = dist;
            if dist < 0.0 {
                end = mid;
                bias = 1;
            } else {
                start = mid;
                bias = 0;
            }
        }
        let segment_size = 1.0 / segments as f32;
        let mut head_tail = if end <= 0 {
            0.0
        } else if start >= segments {
            1.0
        } else {
            let d1 = boundary_dist[start as usize].abs();
            let d2 = boundary_dist[end as usize].abs();
            let t = if d1 + d2 != 0.0 { d1 / (d1 + d2) } else { 0.0 };
            segment_size * (start as f32 + t)
        };
        let segment_scale = cache.arc_length_reciprocal;
        for (depth, &boundary_idx) in stack.iter().enumerate().rev() {
            let boundary_pos = boundary_idx as f32 * segment_size;
            let point_dist = boundary_dist[boundary_idx as usize] * segment_scale;
            let point_dist_abs = point_dist.abs();
            let mapped_dist = (head_tail - boundary_pos).abs();
            let slope_gap = mapped_dist - point_dist_abs;
            if slope_gap <= 0.0 {
                continue;
            }
            let dist_coeff = 1.0 - point_dist_abs * boundaries[depth].depth_scale;
            if dist_coeff <= 0.0 {
                continue;
            }
            let scaled_gap = slope_gap * 3.0;
            let slope_coeff = scaled_gap / (scaled_gap + point_dist_abs);
            let dist_coeff_smooth =
                dist_coeff * dist_coeff * 8.0 / (7.0 * dist_coeff + 1.0);
            let target_pos = boundary_pos + point_dist;
            head_tail += (target_pos - head_tail) * slope_coeff * dist_coeff_smooth;
        }
        bbone_deform_clamp_segment_index(bone.segments, head_tail)
    } else {
        // Straight mapping via inverse arm_mat stored at deform_mats[0].
        let y = if cache.deform_mats.is_empty() {
            co[1]
        } else {
            let m = cache.deform_mats[0];
            m[0][1] * co[0] + m[1][1] * co[1] + m[2][1] * co[2] + m[3][1]
        };
        let head_tail = if bone.length != 0.0 { y / bone.length } else { 0.0 };
        bbone_deform_clamp_segment_index(bone.segments, head_tail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_bone_armature() -> Armature {
        let mut arm = Armature::init_data("Arm", 7);
        let mut root = Bone { name: "root".into(), head: [0.0, 0.0, 0.0], tail: [0.0, 0.0, 1.0], ..Default::default() };
        root.children = vec![1];
        let child = Bone {
            name: "child".into(),
            parent: Some(0),
            head: [0.0, 0.0, 0.0],
            tail: [0.0, 1.0, 0.0],
            flag: BONE_CONNECTED,
            ..Default::default()
        };
        arm.bones = vec![root, child];
        arm.where_is();
        arm
    }

    #[test]
    fn vec_roll_round_trip() {
        for vec in [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.3, -0.8, 0.52], [0.0, -1.0, 0.0]] {
            let nor = v3_normalize(vec);
            let mat = vec_roll_to_mat3_normalized(nor, 0.7);
            assert!(v3_len(v3_sub(mat[1], nor)) < 1e-5, "{vec:?}");
            // Orthonormal columns.
            for c in 0..3 {
                assert!((v3_len(mat[c]) - 1.0).abs() < 1e-5);
            }
            assert!((mat3_det(mat) - 1.0).abs() < 1e-5);
            let roll = mat3_vec_to_roll(mat, nor);
            assert!((roll - 0.7).abs() < 1e-4, "{vec:?} roll {roll}");
        }
    }

    #[test]
    fn rest_and_pose_identity() {
        let mut arm = two_bone_armature();
        assert!((arm.bones[0].length - 1.0).abs() < 1e-6);
        assert!(v3_len(v3_sub(arm.bones[1].arm_head, [0.0, 0.0, 1.0])) < 1e-6);
        let mut pose = Pose::default();
        pose_rebuild(&mut pose, &mut arm);
        assert_eq!(pose.channels.len(), 2);
        assert_eq!(pose.channels[1].parent, Some(0));
        assert_eq!(pose.channels[0].child, Some(1));
        pose_where_is(&mut pose, &arm, false);
        // Identity pose: pose_mat == arm_mat, chan_mat == identity.
        for (channel, bone) in pose.channels.iter().zip(arm.bones.iter()) {
            assert!(v3_len(v3_sub(channel.pose_head, bone.arm_head)) < 1e-5);
            assert!((channel.chan_mat[0][0] - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn euler_quat_round_trip() {
        for mode in 1..=6 {
            let eul = [0.3, -0.5, 0.9];
            let back = quat_to_eul(eul_to_quat(eul, mode), mode);
            for i in 0..3 {
                assert!((back[i] - eul[i]).abs() < 1e-5, "mode {mode} axis {i}: {back:?}");
            }
        }
    }

    #[test]
    fn autoside_and_empty_names() {
        assert_eq!(bone_autoside_name("arm", 0, 1.0, 2.0).as_deref(), Some("arm.L"));
        assert_eq!(bone_autoside_name("arm.L", 0, -1.0, 0.0).as_deref(), Some("arm.R"));
        assert_eq!(bone_autoside_name("arm", 0, 0.0, 0.0), None);
        assert_eq!(bone_autoside_name("spine.Top", 2, -1.0, 0.0).as_deref(), Some("spine.Bot"));
        let mut arm = Armature::init_data("A", 1);
        arm.bones = vec![
            Bone { name: "unnamed.000".into(), ..Default::default() },
            Bone::default(),
        ];
        arm.fix_empty_bone_names();
        assert_eq!(arm.bones[1].name, "unnamed.001");
    }

    #[test]
    fn bbone_straight_segments() {
        let mut param = BBoneSplineParameters {
            segments: 4,
            length: 2.0,
            scale_in: [1.0; 3],
            scale_out: [1.0; 3],
            ease1: 1.0,
            ease2: 1.0,
            ..Default::default()
        };
        let mats = pchan_bbone_spline_compute(&mut param, true);
        assert_eq!(mats.len(), 5);
        assert!((mats[4][3][1] - 2.0).abs() < 1e-5);
        assert_eq!(bbone_deform_clamp_segment_index(4, 0.5), (2, 0.0));
        assert_eq!(bbone_deform_clamp_segment_index(4, 1.0), (3, 1.0));
    }

    #[test]
    fn collection_hierarchy_validation() {
        let mut arm = Armature::init_data("A", 1);
        arm.collections = vec![
            BoneCollection { name: "root".into(), child_index: 1, child_count: 1, ..Default::default() },
            BoneCollection { name: "child".into(), ..Default::default() },
        ];
        arm.collection_root_count = 1;
        assert!(arm.bone_collections_hierarchy_is_valid());
        arm.collections[0].child_index = 5;
        assert!(!arm.bone_collections_hierarchy_is_valid());
        assert!(!arm.sanitize_collection_hierarchy());
        assert_eq!(arm.collection_root_count, 2);
    }
}

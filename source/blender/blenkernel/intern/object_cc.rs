//! Core object data-block behaviour.
//!
//! Lifecycle and copying of the local object model, modifier-stack
//! rules, mode/visibility queries, the full transform matrix API
//! (euler orders, quaternion, axis-angle, delta channels, protected
//! channels, parenting), bounds/dimensions, shape keys, point-cache
//! IDs, modification queries and relational collection. Neighbour
//! types (object data, modifiers, pose, keys) are duplicated locally
//! in index/flag form; subsystems that evaluate them are named in
//! the status line.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/object.cc";
pub const ORIGINAL_LINES: usize = 5740;
pub const STATUS: &str = "written-partial: blend-file IO and library linking/override internals, RNA/DNA runtime, depsgraph evaluation, modifier/particle/softbody/constraint/armature/curve evaluators, sculpt session, subdivision CCG, geometry-set conversion, and GPU batch caches omitted (object state, transform, parenting, bounds and dispatch logic implemented over supplied evaluated data)";

// Object types (DNA_object_types.h).
pub const OB_EMPTY: i16 = 0;
pub const OB_MESH: i16 = 1;
pub const OB_CURVES_LEGACY: i16 = 2;
pub const OB_SURF: i16 = 3;
pub const OB_FONT: i16 = 4;
pub const OB_MBALL: i16 = 5;
pub const OB_LAMP: i16 = 10;
pub const OB_CAMERA: i16 = 11;
pub const OB_SPEAKER: i16 = 12;
pub const OB_LIGHTPROBE: i16 = 13;
pub const OB_LATTICE: i16 = 22;
pub const OB_ARMATURE: i16 = 25;
pub const OB_CURVES: i16 = 27;
pub const OB_POINTCLOUD: i16 = 28;
pub const OB_VOLUME: i16 = 29;
pub const OB_GREASE_PENCIL: i16 = 30;

// Parent types (DNA_object_types.h).
pub const PAROBJECT: i32 = 0;
pub const PARSKEL: i32 = 4;
pub const PARVERT1: i32 = 5;
pub const PARVERT3: i32 = 6;
pub const PARBONE: i32 = 7;
pub const PARTYPE_MASK: i32 = (1 << 4) - 1;

// Transform flags.
pub const OB_NEG_SCALE: i32 = 1 << 2;
pub const OB_DUPLIVERTS: i32 = 1 << 4;
pub const OB_DUPLIROT: i32 = 1 << 5;
pub const OB_DUPLICOLLECTION: i32 = 1 << 8;
pub const OB_DUPLIFACES: i32 = 1 << 9;
pub const OB_DUPLIPARTS: i32 = 1 << 11;
pub const OB_DUPLI: i32 = OB_DUPLIVERTS | OB_DUPLICOLLECTION | OB_DUPLIFACES | OB_DUPLIPARTS;
pub const OB_NO_CONSTRAINTS: i32 = 1 << 13;
pub const OB_PARENT_USE_FINAL_INDICES: i32 = 1 << 14;

// Axis codes.
pub const OB_POSX: i16 = 0;
pub const OB_POSY: i16 = 1;
pub const OB_POSZ: i16 = 2;
pub const OB_NEGX: i16 = 3;
pub const OB_NEGY: i16 = 4;
pub const OB_NEGZ: i16 = 5;

// Draw-extra / visibility flags.
pub const OB_USE_GPENCIL_LIGHTS: i32 = 1 << 10;
pub const OB_HIDE_VIEWPORT: i32 = 1 << 0;
pub const OB_HIDE_CAMERA: i32 = 1 << 3;
pub const OB_HIDE_RENDER: i32 = 1 << 2;
pub const OB_SHADOW_CATCHER: i32 = 1 << 10;

// Empty draw types.
pub const OB_ARROWS: i8 = 1;
pub const OB_PLAINAXES: i8 = 2;
pub const OB_CIRCLE: i8 = 3;
pub const OB_SINGLE_ARROW: i8 = 4;
pub const OB_CUBE: i8 = 5;
pub const OB_EMPTY_SPHERE: i8 = 6;
pub const OB_EMPTY_CONE: i8 = 7;
pub const OB_EMPTY_IMAGE: i8 = 8;
pub const OB_EMPTY_IMAGE_HIDE_PERSPECTIVE: i8 = 1 << 0;
pub const OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC: i8 = 1 << 1;
pub const OB_EMPTY_IMAGE_HIDE_BACK: i8 = 1 << 2;
pub const OB_EMPTY_IMAGE_HIDE_FRONT: i8 = 1 << 3;
pub const OB_EMPTY_IMAGE_HIDE_NON_AXIS_ALIGNED: i8 = 1 << 4;

// Protected-channel locks.
pub const OB_LOCK_LOCX: i32 = 1 << 0;
pub const OB_LOCK_LOCY: i32 = 1 << 1;
pub const OB_LOCK_LOCZ: i32 = 1 << 2;
pub const OB_LOCK_ROTX: i32 = 1 << 3;
pub const OB_LOCK_ROTY: i32 = 1 << 4;
pub const OB_LOCK_ROTZ: i32 = 1 << 5;
pub const OB_LOCK_SCALEX: i32 = 1 << 6;
pub const OB_LOCK_SCALEY: i32 = 1 << 7;
pub const OB_LOCK_SCALEZ: i32 = 1 << 8;
pub const OB_LOCK_ROTW: i32 = 1 << 9;
pub const OB_LOCK_ROT4D: i32 = 1 << 10;

pub const OB_DUPLI_FLAG_VIEWPORT: i32 = 1 << 0;
pub const OB_DUPLI_FLAG_RENDER: i32 = 1 << 1;

// Modes (DNA_object_enums.h).
pub const OB_MODE_OBJECT: i32 = 0;
pub const OB_MODE_EDIT: i32 = 1 << 0;
pub const OB_MODE_SCULPT: i32 = 1 << 1;
pub const OB_MODE_VERTEX_PAINT: i32 = 1 << 2;
pub const OB_MODE_WEIGHT_PAINT: i32 = 1 << 3;
pub const OB_MODE_TEXTURE_PAINT: i32 = 1 << 4;
pub const OB_MODE_PARTICLE_EDIT: i32 = 1 << 5;
pub const OB_MODE_POSE: i32 = 1 << 6;
pub const OB_MODE_PAINT_GREASE_PENCIL: i32 = 1 << 8;
pub const OB_MODE_WEIGHT_GREASE_PENCIL: i32 = 1 << 10;
pub const OB_MODE_ALL_SCULPT: i32 = OB_MODE_SCULPT | OB_MODE_VERTEX_PAINT | OB_MODE_WEIGHT_PAINT;

// Rotation modes (DNA_action_types.h).
pub const ROT_MODE_QUAT: i16 = 0;
pub const ROT_MODE_XYZ: i16 = 1;
pub const ROT_MODE_XZY: i16 = 2;
pub const ROT_MODE_YXZ: i16 = 3;
pub const ROT_MODE_YZX: i16 = 4;
pub const ROT_MODE_ZXY: i16 = 5;
pub const ROT_MODE_ZYX: i16 = 6;
pub const ROT_MODE_AXISANGLE: i16 = -1;

// Base flags (DNA_layer_types.h).
pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: i32 = 1 << 1;
pub const BASE_SELECTED: i32 = 1 << 0;

// Visibility result bits (BKE_object.hh).
pub const OB_VISIBLE_SELF: i32 = 1;
pub const OB_VISIBLE_PARTICLES: i32 = 2;
pub const OB_VISIBLE_INSTANCES: i32 = 4;

pub const DAG_EVAL_VIEWPORT: i32 = 0;
pub const DAG_EVAL_RENDER: i32 = 1;

// Modifier types/flags (DNA_modifier_types.h, BKE_modifier.hh).
pub const MODIFIER_TYPE_SUBSURF: i32 = 1;
pub const MODIFIER_TYPE_MIRROR: i32 = 5;
pub const MODIFIER_TYPE_ARMATURE: i32 = 8;
pub const MODIFIER_TYPE_HOOK: i32 = 9;
pub const MODIFIER_TYPE_COLLISION: i32 = 23;
pub const MODIFIER_TYPE_MESH_SEQUENCE_CACHE: i32 = 52;
pub const MODIFIER_TYPE_NODES: i32 = 57;
pub const MODIFIER_MODE_REALTIME: i32 = 1 << 0;
pub const MODIFIER_MODE_RENDER: i32 = 1 << 1;
pub const MODIFIER_MODE_VIRTUAL: i32 = 1 << 5;
pub const MODIFIER_FLAG_ACTIVE: i32 = 1 << 2;
pub const MODIFIER_TYPE_FLAG_ACCEPTS_CVS: i32 = 1 << 1;
pub const MODIFIER_TYPE_FLAG_SINGLE: i32 = 1 << 7;
pub const MODIFIER_TYPE_FLAG_ACCEPTS_VERTEX_COS_ONLY: i32 = 1 << 10;
pub const MODIFIER_TYPE_FLAG_ACCEPTS_GREASE_PENCIL: i32 = 1 << 12;
pub const MODIFIER_TYPE_FLAG_ACCEPTS_MESH: i32 = 1 << 0;

// Duplicate flags (DNA_userdef_enums.h).
pub const USER_DUP_MESH: i32 = 1 << 0;
pub const USER_DUP_CURVE: i32 = 1 << 1;
pub const USER_DUP_SURF: i32 = 1 << 2;
pub const USER_DUP_FONT: i32 = 1 << 3;
pub const USER_DUP_MBALL: i32 = 1 << 4;
pub const USER_DUP_LAMP: i32 = 1 << 5;
pub const USER_DUP_MAT: i32 = 1 << 7;
pub const USER_DUP_ARM: i32 = 1 << 9;
pub const USER_DUP_ACT: i32 = 1 << 10;
pub const USER_DUP_PSYS: i32 = 1 << 11;
pub const USER_DUP_LIGHTPROBE: i32 = 1 << 12;
pub const USER_DUP_GPENCIL: i32 = 1 << 13;
pub const USER_DUP_CURVES: i32 = 1 << 14;
pub const USER_DUP_POINTCLOUD: i32 = 1 << 15;
pub const USER_DUP_VOLUME: i32 = 1 << 16;
pub const USER_DUP_LATTICE: i32 = 1 << 17;
pub const USER_DUP_CAMERA: i32 = 1 << 18;
pub const USER_DUP_SPEAKER: i32 = 1 << 19;

// Relational collection (BKE_object.hh).
pub const OB_REL_PARENT: i32 = 1 << 0;
pub const OB_REL_PARENT_RECURSIVE: i32 = 1 << 1;
pub const OB_REL_CHILDREN: i32 = 1 << 2;
pub const OB_REL_CHILDREN_RECURSIVE: i32 = 1 << 3;
pub const OB_REL_MOD_ARMATURE: i32 = 1 << 4;

// ---------------------------------------------------------------------
// Small math layer (column-major matrices, [w, x, y, z] quaternions).

pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const MAT3_IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0f32; 3]; 3];
    for col in 0..3 {
        for row in 0..3 {
            out[col][row] = (0..3).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_from_mat3(m: &Mat3, loc: [f32; 3]) -> Mat4 {
    [
        [m[0][0], m[0][1], m[0][2], 0.0],
        [m[1][0], m[1][1], m[1][2], 0.0],
        [m[2][0], m[2][1], m[2][2], 0.0],
        [loc[0], loc[1], loc[2], 1.0],
    ]
}
pub fn mat3_from_mat4(m: &Mat4) -> Mat3 {
    [
        [m[0][0], m[0][1], m[0][2]],
        [m[1][0], m[1][1], m[1][2]],
        [m[2][0], m[2][1], m[2][2]],
    ]
}
pub fn mat4_invert(m: &Mat4) -> Mat4 {
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 {
            a[row][col] = m[col][row];
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap_or(std::cmp::Ordering::Equal)
        });
        let Some(pivot) = pivot.filter(|&p| a[p][col].abs() > 1e-12) else {
            return MAT4_IDENTITY;
        };
        a.swap(col, pivot);
        let inv = 1.0 / a[col][col];
        for v in &mut a[col] {
            *v *= inv;
        }
        for row in 0..4 {
            if row != col && a[row][col] != 0.0 {
                let factor = a[row][col];
                for k in 0..8 {
                    let pv = a[col][k];
                    a[row][k] -= factor * pv;
                }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for row in 0..4 {
        for col in 0..4 {
            out[col][row] = a[row][4 + col];
        }
    }
    out
}
pub fn mat4_transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}
pub fn mat4_is_negative(m: &Mat4) -> bool {
    let (a, b, c) = (m[0], m[1], m[2]);
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
        < 0.0
}
fn vec_len(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
fn vec_normalize(v: [f32; 3]) -> [f32; 3] {
    let len = vec_len(v);
    if len == 0.0 {
        [0.0, 0.0, 1.0]
    } else {
        v.map(|x| x / len)
    }
}
fn vec_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let len = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len == 0.0 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        q.map(|v| v / len)
    }
}
pub fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [aw, ax, ay, az] = a;
    let [bw, bx, by, bz] = b;
    [
        aw * bw - ax * bx - ay * by - az * bz,
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
    ]
}
pub fn quat_invert_normalized(q: [f32; 4]) -> [f32; 4] {
    let q = quat_normalize(q);
    [q[0], -q[1], -q[2], -q[3]]
}
pub fn quat_to_mat3(q: [f32; 4]) -> Mat3 {
    let [w, x, y, z] = quat_normalize(q);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
pub fn mat3_normalized_to_quat(m: &Mat3) -> [f32; 4] {
    // Normalize columns first so scaled input still yields a rotation.
    let cols: Mat3 = [
        vec_normalize(m[0]),
        vec_normalize(m[1]),
        vec_normalize(m[2]),
    ];
    let trace = cols[0][0] + cols[1][1] + cols[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [
            0.25 * s,
            (cols[1][2] - cols[2][1]) / s,
            (cols[2][0] - cols[0][2]) / s,
            (cols[0][1] - cols[1][0]) / s,
        ]
    } else if cols[0][0] > cols[1][1] && cols[0][0] > cols[2][2] {
        let s = (1.0 + cols[0][0] - cols[1][1] - cols[2][2]).sqrt() * 2.0;
        [
            (cols[1][2] - cols[2][1]) / s,
            0.25 * s,
            (cols[1][0] + cols[0][1]) / s,
            (cols[2][0] + cols[0][2]) / s,
        ]
    } else if cols[1][1] > cols[2][2] {
        let s = (1.0 + cols[1][1] - cols[0][0] - cols[2][2]).sqrt() * 2.0;
        [
            (cols[2][0] - cols[0][2]) / s,
            (cols[1][0] + cols[0][1]) / s,
            0.25 * s,
            (cols[2][1] + cols[1][2]) / s,
        ]
    } else {
        let s = (1.0 + cols[2][2] - cols[0][0] - cols[1][1]).sqrt() * 2.0;
        [
            (cols[0][1] - cols[1][0]) / s,
            (cols[2][0] + cols[0][2]) / s,
            (cols[2][1] + cols[1][2]) / s,
            0.25 * s,
        ]
    };
    quat_normalize(q)
}

fn euler_order_axes(rotmode: i16) -> [usize; 3] {
    match rotmode {
        ROT_MODE_XZY => [0, 2, 1],
        ROT_MODE_YXZ => [1, 0, 2],
        ROT_MODE_YZX => [1, 2, 0],
        ROT_MODE_ZXY => [2, 0, 1],
        ROT_MODE_ZYX => [2, 1, 0],
        _ => [0, 1, 2],
    }
}

fn axis_quat(axis: usize, angle: f32) -> [f32; 4] {
    let (sin, cos) = (angle * 0.5).sin_cos();
    let mut q = [cos, 0.0, 0.0, 0.0];
    q[1 + axis] = sin;
    q
}

/// Euler angles in the given order; the first axis is applied first.
pub fn euler_to_quat(euler: [f32; 3], rotmode: i16) -> [f32; 4] {
    let axes = euler_order_axes(rotmode);
    let mut q = [1.0, 0.0, 0.0, 0.0];
    for &axis in &axes {
        q = quat_mul(axis_quat(axis, euler[axis]), q);
    }
    quat_normalize(q)
}
pub fn euler_to_mat3(euler: [f32; 3], rotmode: i16) -> Mat3 {
    quat_to_mat3(euler_to_quat(euler, rotmode))
}

pub fn quat_to_euler(q: [f32; 4], rotmode: i16) -> [f32; 3] {
    let m = quat_to_mat3(q);
    let [a, b, c] = euler_order_axes(rotmode);
    // Parity of the axis permutation.
    let epsilon = if (a + 1) % 3 == b { 1.0f32 } else { -1.0 };
    let sin_b = (-epsilon * m[a][c]).clamp(-1.0, 1.0);
    let angle_b = sin_b.asin();
    let mut euler = [0.0f32; 3];
    euler[b] = angle_b;
    if angle_b.cos().abs() > 1e-6 {
        euler[c] = (epsilon * m[a][b]).atan2(m[a][a]);
        euler[a] = (epsilon * m[b][c]).atan2(m[c][c]);
    } else {
        // Gimbal lock: fold everything into the last rotation.
        euler[a] = 0.0;
        let rb = quat_to_mat3(axis_quat(b, angle_b));
        let rc = mat3_mul(&m, &transpose3(&rb));
        euler[c] = (epsilon * rc[a][b]).atan2(rc[a][a]);
    }
    euler
}
fn transpose3(m: &Mat3) -> Mat3 {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

/// Euler extraction choosing the representation closest to `previous`.
pub fn quat_to_compatible_euler(previous: [f32; 3], rotmode: i16, q: [f32; 4]) -> [f32; 3] {
    let base = quat_to_euler(q, rotmode);
    let [a, b, c] = euler_order_axes(rotmode);
    let mut alternative = base;
    alternative[a] += std::f32::consts::PI;
    alternative[b] = std::f32::consts::PI - alternative[b];
    alternative[c] += std::f32::consts::PI;
    let wrap_near = |candidate: [f32; 3]| {
        let mut out = candidate;
        for i in 0..3 {
            while out[i] - previous[i] > std::f32::consts::PI {
                out[i] -= 2.0 * std::f32::consts::PI;
            }
            while out[i] - previous[i] < -std::f32::consts::PI {
                out[i] += 2.0 * std::f32::consts::PI;
            }
        }
        out
    };
    let first = wrap_near(base);
    let second = wrap_near(alternative);
    let distance = |candidate: [f32; 3]| {
        (0..3).map(|i| (candidate[i] - previous[i]).powi(2)).sum::<f32>()
    };
    if distance(second) < distance(first) {
        second
    } else {
        first
    }
}

pub fn axis_angle_to_quat(axis: [f32; 3], angle: f32) -> [f32; 4] {
    let axis = vec_normalize(axis);
    let (sin, cos) = (angle * 0.5).sin_cos();
    [cos, axis[0] * sin, axis[1] * sin, axis[2] * sin]
}
pub fn axis_angle_to_mat3(axis: [f32; 3], angle: f32) -> Mat3 {
    quat_to_mat3(axis_angle_to_quat(axis, angle))
}
pub fn quat_to_axis_angle(q: [f32; 4]) -> ([f32; 3], f32) {
    let mut q = quat_normalize(q);
    if q[0] < 0.0 {
        q = q.map(|v| -v);
    }
    let angle = 2.0 * q[0].clamp(-1.0, 1.0).acos();
    let sin_half = (1.0 - q[0] * q[0]).max(0.0).sqrt();
    if sin_half < 1e-8 {
        ([0.0, 1.0, 0.0], 0.0)
    } else {
        ([q[1] / sin_half, q[2] / sin_half, q[3] / sin_half], angle)
    }
}

/// Rotation aligning the triangle normal to +Z with the first edge as
/// tangent; used for vertex parenting.
pub fn tri_to_quat(v1: [f32; 3], v2: [f32; 3], v3: [f32; 3]) -> [f32; 4] {
    let edge1 = [v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]];
    let edge2 = [v3[0] - v1[0], v3[1] - v1[1], v3[2] - v1[2]];
    let z_axis = vec_normalize(vec_cross(edge1, edge2));
    let dot = edge1[0] * z_axis[0] + edge1[1] * z_axis[1] + edge1[2] * z_axis[2];
    let x_axis = vec_normalize([
        edge1[0] - z_axis[0] * dot,
        edge1[1] - z_axis[1] * dot,
        edge1[2] - z_axis[2] * dot,
    ]);
    let y_axis = vec_cross(z_axis, x_axis);
    mat3_normalized_to_quat(&[x_axis, y_axis, z_axis])
}

// ---------------------------------------------------------------------
// Local neighbour model.

#[derive(Clone, Debug, PartialEq)]
pub struct Modifier {
    pub modifier_type: i32,
    pub name: String,
    pub mode: i32,
    pub flag: i32,
    pub error: Option<String>,
    /// Referenced object index (armature/mirror/hook/...), when any.
    pub object_ref: Option<usize>,
    pub subtarget: String,
    pub mirror_axes: [bool; 3],
    pub mirror_no_merge: bool,
    pub hook_matrix: Mat4,
    pub particle_system_index: Option<usize>,
}
impl Modifier {
    pub fn new(modifier_type: i32, name: &str) -> Self {
        Self {
            modifier_type,
            name: name.to_owned(),
            mode: MODIFIER_MODE_REALTIME | MODIFIER_MODE_RENDER,
            flag: 0,
            error: None,
            object_ref: None,
            subtarget: String::new(),
            mirror_axes: [false; 3],
            mirror_no_merge: false,
            hook_matrix: MAT4_IDENTITY,
            particle_system_index: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierTypeInfo {
    pub flags: i32,
    pub has_geometry_set_callback: bool,
    pub has_mesh_callback: bool,
    pub is_deform_only: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Constraint {
    pub constraint_type: i32,
    pub targets: Vec<Option<usize>>,
    pub off: bool,
    pub clip: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleSystem {
    pub settings_name: String,
    pub has_cloth: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub relative: i32,
    pub data: Vec<f32>,
    pub value: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeKeys {
    pub blocks: Vec<KeyBlock>,
    pub reference_index: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ObjectData {
    pub name: String,
    /// Two-letter ID type code, e.g. `ME`, `CU`, `LT`.
    pub id_type: [u8; 2],
    pub curve_object_type: i16,
    pub is_linked: bool,
    pub user_count: i32,
    pub material_slots: Vec<Option<String>>,
    pub bounds: Option<([f32; 3], [f32; 3])>,
    pub positions: Vec<[f32; 3]>,
    pub original_indices: Option<Vec<i32>>,
    pub edit_data_present: bool,
    pub needs_flush_to_id: bool,
    pub font_size: f32,
    pub camera_drawsize: f32,
    pub light_radius: f32,
    pub light_area_size: [f32; 3],
    pub lattice_points: Vec<[f32; 3]>,
    pub texspace_flag: i8,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    pub shape_keys: Option<ShapeKeys>,
    pub select_mode_vertex: bool,
    pub paths: Vec<String>,
    pub colors: Vec<[f32; 4]>,
}
impl ObjectData {
    pub fn new(name: &str, id_type: [u8; 2]) -> Self {
        Self {
            name: name.to_owned(),
            id_type,
            curve_object_type: OB_CURVES_LEGACY,
            is_linked: false,
            user_count: 1,
            material_slots: Vec::new(),
            bounds: None,
            positions: Vec::new(),
            original_indices: None,
            edit_data_present: false,
            needs_flush_to_id: false,
            font_size: 1.0,
            camera_drawsize: 1.0,
            light_radius: 0.0,
            light_area_size: [0.0; 3],
            lattice_points: Vec::new(),
            texspace_flag: 0,
            texspace_location: [0.0; 3],
            texspace_size: [1.0; 3],
            shape_keys: None,
            select_mode_vertex: false,
            paths: Vec::new(),
            colors: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub object_type: i16,
    pub mode: i32,
    pub flag: i32,
    pub transflag: i32,
    pub protectflag: i32,
    pub base_flag: i32,
    pub is_linked: bool,
    pub user_count: i32,
    pub data: Option<ObjectData>,
    pub parent: Option<usize>,
    pub partype: i32,
    pub par1: i32,
    pub par2: i32,
    pub par3: i32,
    pub parsubstr: String,
    pub parent_bone_head_tail_factor: f32,
    pub parentinv: Mat4,
    pub constinv: Mat4,
    pub loc: [f32; 3],
    pub dloc: [f32; 3],
    pub scale: [f32; 3],
    pub dscale: [f32; 3],
    pub rot: [f32; 3],
    pub drot: [f32; 3],
    pub quat: [f32; 4],
    pub dquat: [f32; 4],
    pub rot_axis: [f32; 3],
    pub drot_axis: [f32; 3],
    pub rot_angle: f32,
    pub drot_angle: f32,
    pub rotmode: i16,
    pub track_axis: i16,
    pub up_axis: i16,
    pub object_to_world: Mat4,
    pub world_to_object: Mat4,
    pub parent_display_origin: [f32; 3],
    pub empty_drawsize: f32,
    pub empty_drawtype: i8,
    pub image_offset: [f32; 2],
    pub empty_image_visibility_flag: i8,
    pub has_image_user: bool,
    pub dtx: i32,
    pub visibility_flag: i32,
    pub duplicator_visibility_flag: i32,
    pub instance_collection: Option<usize>,
    pub modifiers: Vec<Modifier>,
    pub grease_pencil_modifiers: Vec<Modifier>,
    pub shader_fx: Vec<Modifier>,
    pub constraints: Vec<Constraint>,
    pub particle_systems: Vec<ParticleSystem>,
    pub has_softbody: bool,
    pub has_pose: bool,
    pub pose_recalc: bool,
    pub sculpt_session_mode: Option<i32>,
    pub has_curve_cache: bool,
    pub derived_caches_cleared: bool,
    pub evaluated_data_present: bool,
    pub evaluated_data_is_mesh: bool,
    pub evaluated_geometry_bounds: Option<([f32; 3], [f32; 3])>,
    pub bounds_eval: Option<([f32; 3], [f32; 3])>,
    pub has_geometry_set_instances: bool,
    pub temp_mesh_present: bool,
    pub temp_curve_present: bool,
    pub point_cache_ids: Vec<i32>,
    pub shape_number: i32,
    pub animated: bool,
    pub modifier_animation_paths: Vec<String>,
    pub legacy_geometry_nodes_properties: Option<HashMap<String, String>>,
    pub asset_metadata: Option<HashMap<String, String>>,
    pub select_id: i32,
    pub session_uid: u64,
    pub paths: Vec<String>,
    pub colors: Vec<[f32; 4]>,
}

impl Object {
    pub fn new(name: &str, object_type: i16) -> Self {
        let mut object = Self {
            name: name.to_owned(),
            object_type,
            mode: OB_MODE_OBJECT,
            flag: 0,
            transflag: 0,
            protectflag: OB_LOCK_ROT4D,
            base_flag: 0,
            is_linked: false,
            user_count: 0,
            data: None,
            parent: None,
            partype: PAROBJECT,
            par1: 0,
            par2: 0,
            par3: 0,
            parsubstr: String::new(),
            parent_bone_head_tail_factor: 0.0,
            parentinv: MAT4_IDENTITY,
            constinv: MAT4_IDENTITY,
            loc: [0.0; 3],
            dloc: [0.0; 3],
            scale: [1.0; 3],
            dscale: [1.0; 3],
            rot: [0.0; 3],
            drot: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            dquat: [1.0, 0.0, 0.0, 0.0],
            rot_axis: [0.0, 1.0, 0.0],
            drot_axis: [0.0, 1.0, 0.0],
            rot_angle: 0.0,
            drot_angle: 0.0,
            rotmode: ROT_MODE_XYZ,
            track_axis: OB_POSY,
            up_axis: OB_POSZ,
            object_to_world: MAT4_IDENTITY,
            world_to_object: MAT4_IDENTITY,
            parent_display_origin: [0.0; 3],
            empty_drawsize: 1.0,
            empty_drawtype: OB_PLAINAXES,
            image_offset: [0.0; 2],
            empty_image_visibility_flag: 0,
            has_image_user: false,
            dtx: 0,
            visibility_flag: 0,
            duplicator_visibility_flag: OB_DUPLI_FLAG_VIEWPORT | OB_DUPLI_FLAG_RENDER,
            instance_collection: None,
            modifiers: Vec::new(),
            grease_pencil_modifiers: Vec::new(),
            shader_fx: Vec::new(),
            constraints: Vec::new(),
            particle_systems: Vec::new(),
            has_softbody: false,
            has_pose: false,
            pose_recalc: false,
            sculpt_session_mode: None,
            has_curve_cache: false,
            derived_caches_cleared: false,
            evaluated_data_present: false,
            evaluated_data_is_mesh: false,
            evaluated_geometry_bounds: None,
            bounds_eval: None,
            has_geometry_set_instances: false,
            temp_mesh_present: false,
            temp_curve_present: false,
            point_cache_ids: Vec::new(),
            shape_number: 0,
            animated: false,
            modifier_animation_paths: Vec::new(),
            legacy_geometry_nodes_properties: None,
            asset_metadata: None,
            select_id: 0,
            session_uid: 0,
            paths: Vec::new(),
            colors: Vec::new(),
        };
        object_init(&mut object, object_type);
        object
    }

    pub fn object_to_world(&self) -> &Mat4 {
        &self.object_to_world
    }
    pub fn world_to_object(&self) -> &Mat4 {
        &self.world_to_object
    }
}

fn object_init_data(object: &mut Object) {
    object.object_to_world = MAT4_IDENTITY;
    object.world_to_object = MAT4_IDENTITY;
    object.parentinv = MAT4_IDENTITY;
    object.constinv = MAT4_IDENTITY;
}

pub fn object_init(object: &mut Object, object_type: i16) {
    object_init_data(object);
    object.object_type = object_type;
    if object_type != OB_EMPTY {
        object.image_offset = [0.0; 2];
    }
    if matches!(object_type, OB_LAMP | OB_CAMERA | OB_SPEAKER) {
        object.track_axis = OB_NEGZ;
        object.up_axis = OB_POSY;
    }
    if object_type == OB_GREASE_PENCIL {
        object.dtx |= OB_USE_GPENCIL_LIGHTS;
    }
    if object_type == OB_LAMP {
        object.visibility_flag |= OB_HIDE_CAMERA | OB_SHADOW_CATCHER;
    }
}

/// Deep copy of object state; evaluated/runtime data is reset.
pub fn object_copy_data(source: &Object) -> Object {
    let mut copy = source.clone();
    object_runtime_reset_on_copy(&mut copy);
    copy
}

pub fn object_free_data(object: &mut Object) {
    object_free_particlesystems(object);
    object_free_softbody(object);
    object_free_curve_cache(object);
    object.modifiers.clear();
    object.grease_pencil_modifiers.clear();
    object.shader_fx.clear();
    object.constraints.clear();
    object.has_pose = false;
    object.sculpt_session_mode = None;
    object.data = None;
    free_legacy_geometry_nodes_properties(object);
}

/// Referenced ID names in walk order (data, parent handled by caller
/// through indices, instance collection, modifier/constraint/particle
/// references, materials).
pub fn object_foreach_id(object: &Object, scene: &[Object]) -> Vec<String> {
    let mut ids = Vec::new();
    if let Some(data) = &object.data {
        ids.push(data.name.clone());
        for slot in data.material_slots.iter().flatten() {
            ids.push(slot.clone());
        }
    }
    if let Some(parent) = object.parent {
        if let Some(parent_object) = scene.get(parent) {
            ids.push(parent_object.name.clone());
        }
    }
    for modifier in object
        .modifiers
        .iter()
        .chain(&object.grease_pencil_modifiers)
        .chain(&object.shader_fx)
    {
        if let Some(reference) = modifier.object_ref {
            if let Some(referenced) = scene.get(reference) {
                ids.push(referenced.name.clone());
            }
        }
    }
    for constraint in &object.constraints {
        for target in constraint.targets.iter().flatten() {
            if let Some(referenced) = scene.get(*target) {
                ids.push(referenced.name.clone());
            }
        }
    }
    for psys in &object.particle_systems {
        ids.push(psys.settings_name.clone());
    }
    ids
}

pub fn object_foreach_path(object: &Object) -> Vec<String> {
    let mut paths = object.paths.clone();
    if let Some(data) = &object.data {
        paths.extend(data.paths.iter().cloned());
    }
    paths
}

pub fn object_foreach_cache(object: &Object) -> Vec<i32> {
    object.point_cache_ids.clone()
}

pub fn object_foreach_working_space_color(object: &Object) -> Vec<[f32; 4]> {
    let mut colors = object.colors.clone();
    if let Some(data) = &object.data {
        colors.extend(data.colors.iter().copied());
    }
    colors
}

pub fn create_legacy_geometry_nodes_properties(object: &mut Object) {
    if object.legacy_geometry_nodes_properties.is_none() {
        object.legacy_geometry_nodes_properties = Some(HashMap::new());
    }
}
pub fn free_legacy_geometry_nodes_properties(object: &mut Object) {
    object.legacy_geometry_nodes_properties = None;
}

/// Field snapshot used in place of blend-file writing: name, type and
/// transform channels round-trip through [`object_blend_read_data`].
pub fn object_blend_write(object: &Object) -> Vec<(String, String)> {
    vec![
        ("name".to_owned(), object.name.clone()),
        ("type".to_owned(), object.object_type.to_string()),
        ("loc".to_owned(), format!("{:?}", object.loc)),
        ("scale".to_owned(), format!("{:?}", object.scale)),
        ("rot".to_owned(), format!("{:?}", object.rot)),
        ("rotmode".to_owned(), object.rotmode.to_string()),
    ]
}

pub fn object_blend_read_data(fields: &[(String, String)]) -> Object {
    let get = |key: &str| fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    let object_type = get("type").and_then(|v| v.parse().ok()).unwrap_or(OB_EMPTY);
    let mut object = Object::new(get("name").unwrap_or("Object"), object_type);
    let parse3 = |value: Option<&str>| -> Option<[f32; 3]> {
        let text = value?.trim_matches(|c| c == '[' || c == ']');
        let parts: Vec<f32> = text.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        (parts.len() == 3).then(|| [parts[0], parts[1], parts[2]])
    };
    if let Some(loc) = parse3(get("loc")) {
        object.loc = loc;
    }
    if let Some(scale) = parse3(get("scale")) {
        object.scale = scale;
    }
    if let Some(rot) = parse3(get("rot")) {
        object.rot = rot;
    }
    if let Some(rotmode) = get("rotmode").and_then(|v| v.parse().ok()) {
        object.rotmode = rotmode;
    }
    object
}

/// After library linking, missing data becomes an empty object.
pub fn object_blend_read_after_liblink(object: &mut Object) {
    if object.object_type != OB_EMPTY && object.data.is_none() {
        object_missing_data_as_empty(object, false);
    }
}

pub fn object_lib_override_apply_post(destination: &mut Object, source: &Object) {
    destination.loc = source.loc;
    destination.scale = source.scale;
    destination.rot = source.rot;
    destination.quat = source.quat;
    destination.empty_drawsize = source.empty_drawsize;
}

pub fn object_asset_dimensions_property(object: &Object) -> [f32; 3] {
    object_dimensions_get(object)
}

pub fn object_asset_metadata_ensure(object: &mut Object) {
    if object.asset_metadata.is_none() {
        let dimensions = object_dimensions_get(object);
        let mut metadata = HashMap::new();
        metadata.insert(
            "dimensions".to_owned(),
            format!("{:.3},{:.3},{:.3}", dimensions[0], dimensions[1], dimensions[2]),
        );
        object.asset_metadata = Some(metadata);
    }
}

pub fn object_workob_clear(object: &mut Object) {
    *object = Object::new("", OB_EMPTY);
    object.scale = [1.0; 3];
    object.dscale = [1.0; 3];
}

pub fn object_free_particlesystems(object: &mut Object) {
    object.particle_systems.clear();
}
pub fn object_free_softbody(object: &mut Object) {
    object.has_softbody = false;
}
pub fn object_free_curve_cache(object: &mut Object) {
    object.has_curve_cache = false;
}
pub fn object_free_modifiers(object: &mut Object) {
    object.modifiers.clear();
    object.grease_pencil_modifiers.clear();
}
pub fn object_free_shaderfx(object: &mut Object) {
    object.shader_fx.clear();
}

/// Reset a hook modifier's matrix from its target object (or bone
/// matrix when a subtarget is supplied).
pub fn object_modifier_hook_reset(
    modifier: &mut Modifier,
    target: Option<&Object>,
    bone_matrix: Option<Mat4>,
) {
    if let Some(target) = target {
        modifier.hook_matrix = if !modifier.subtarget.is_empty() {
            bone_matrix.unwrap_or(target.object_to_world)
        } else {
            target.object_to_world
        };
    }
}

pub fn object_modifier_set_active(object: &mut Object, active_index: Option<usize>) {
    for (i, modifier) in object.modifiers.iter_mut().enumerate() {
        if Some(i) == active_index {
            modifier.flag |= MODIFIER_FLAG_ACTIVE;
        } else {
            modifier.flag &= !MODIFIER_FLAG_ACTIVE;
        }
    }
}

pub fn object_active_modifier(object: &Object) -> Option<usize> {
    object
        .modifiers
        .iter()
        .position(|m| m.flag & MODIFIER_FLAG_ACTIVE != 0)
}

pub fn object_supports_modifiers(object: &Object) -> bool {
    matches!(
        object.object_type,
        OB_MESH
            | OB_CURVES
            | OB_CURVES_LEGACY
            | OB_SURF
            | OB_FONT
            | OB_LATTICE
            | OB_POINTCLOUD
            | OB_VOLUME
            | OB_GREASE_PENCIL
            | OB_EMPTY
    )
}

pub fn object_support_modifier_type_check(
    object: &Object,
    modifier_type: i32,
    info: &ModifierTypeInfo,
) -> bool {
    if info.has_geometry_set_callback && matches!(object.object_type, OB_SURF | OB_LATTICE) {
        return false;
    }
    if object.object_type == OB_EMPTY {
        return modifier_type == MODIFIER_TYPE_NODES;
    }
    if matches!(object.object_type, OB_POINTCLOUD | OB_CURVES) {
        return matches!(modifier_type, MODIFIER_TYPE_NODES | MODIFIER_TYPE_MESH_SEQUENCE_CACHE);
    }
    if object.object_type == OB_VOLUME {
        return info.has_geometry_set_callback;
    }
    if matches!(
        object.object_type,
        OB_MESH | OB_CURVES_LEGACY | OB_SURF | OB_FONT | OB_LATTICE
    ) {
        if object.object_type == OB_LATTICE
            && info.flags & MODIFIER_TYPE_FLAG_ACCEPTS_VERTEX_COS_ONLY == 0
        {
            return false;
        }
        if info.flags & MODIFIER_TYPE_FLAG_ACCEPTS_CVS == 0
            && !(object.object_type == OB_MESH
                && info.flags & MODIFIER_TYPE_FLAG_ACCEPTS_MESH != 0)
        {
            return false;
        }
        return true;
    }
    if object.object_type == OB_GREASE_PENCIL
        && info.flags & MODIFIER_TYPE_FLAG_ACCEPTS_GREASE_PENCIL != 0
    {
        return true;
    }
    false
}

pub fn object_modifier_type_copy_check(modifier_type: i32) -> bool {
    !matches!(modifier_type, MODIFIER_TYPE_HOOK | MODIFIER_TYPE_COLLISION)
}

/// Copy one modifier if the type rules allow it.
pub fn object_copy_modifier(
    destination: &mut Object,
    source: &Modifier,
    info: &ModifierTypeInfo,
    do_copy_all: bool,
) -> bool {
    if !do_copy_all && !object_modifier_type_copy_check(source.modifier_type) {
        return false;
    }
    if !object_support_modifier_type_check(destination, source.modifier_type, info) {
        return false;
    }
    if info.flags & MODIFIER_TYPE_FLAG_SINGLE != 0
        && destination
            .modifiers
            .iter()
            .any(|m| m.modifier_type == source.modifier_type)
    {
        return false;
    }
    destination.modifiers.push(source.clone());
    true
}

pub fn object_modifier_stack_copy(
    destination: &mut Object,
    source: &Object,
    infos: &HashMap<i32, ModifierTypeInfo>,
    do_copy_all: bool,
) -> bool {
    if !destination.modifiers.is_empty() || !destination.grease_pencil_modifiers.is_empty() {
        return false;
    }
    for modifier in &source.modifiers {
        let info = infos.get(&modifier.modifier_type).copied().unwrap_or_default();
        object_copy_modifier(destination, modifier, &info, do_copy_all);
    }
    true
}

pub fn object_link_modifiers(destination: &mut Object, source: &Object) {
    destination.modifiers = source.modifiers.clone();
    destination.grease_pencil_modifiers = source.grease_pencil_modifiers.clone();
}

pub fn object_eval_assign_data(object: &mut Object, data_is_mesh: bool, is_owned: bool) {
    object.evaluated_data_present = true;
    object.evaluated_data_is_mesh = data_is_mesh;
    object.derived_caches_cleared = !is_owned && object.derived_caches_cleared;
}

pub fn object_free_derived_caches(object: &mut Object) {
    object.evaluated_data_present = false;
    object.evaluated_geometry_bounds = None;
    object.has_curve_cache = false;
    object.derived_caches_cleared = true;
}

pub fn object_free_caches(object: &mut Object) {
    object_free_derived_caches(object);
    object.temp_mesh_present = false;
    object.temp_curve_present = false;
}

pub fn object_is_in_editmode(object: &Object) -> bool {
    let Some(data) = &object.data else {
        return false;
    };
    match object.object_type {
        OB_MESH | OB_ARMATURE | OB_FONT | OB_MBALL | OB_LATTICE | OB_SURF | OB_CURVES_LEGACY => {
            data.edit_data_present
        }
        OB_CURVES | OB_POINTCLOUD | OB_GREASE_PENCIL => object.mode == OB_MODE_EDIT,
        _ => false,
    }
}

pub fn object_type_supports_vgroup(object_type: i16) -> bool {
    matches!(object_type, OB_MESH | OB_LATTICE | OB_GREASE_PENCIL)
}

pub fn object_is_in_editmode_vgroup(object: &Object) -> bool {
    object_type_supports_vgroup(object.object_type) && object_is_in_editmode(object)
}

pub fn object_data_is_in_editmode(object: Option<&Object>, data: &ObjectData) -> bool {
    match &data.id_type {
        b"ME" | b"CU" | b"MB" | b"LT" | b"AR" => data.edit_data_present,
        b"CV" | b"PT" | b"GP" => object.map_or(false, object_is_in_editmode),
        _ => false,
    }
}

pub fn object_missing_data_as_empty(object: &mut Object, _do_id_user: bool) {
    debug_assert!(object.object_type != OB_EMPTY && object.data.is_none());
    object.object_type = OB_EMPTY;
    object.mode = OB_MODE_OBJECT;
    object.has_pose = false;
}

/// Whether a flush-to-ID flag exists for this data type, and its value.
pub fn object_data_editmode_flush_flag(data: &ObjectData) -> Option<bool> {
    match &data.id_type {
        b"ME" | b"CU" | b"LT" => {
            if data.edit_data_present {
                Some(data.needs_flush_to_id)
            } else {
                None
            }
        }
        b"MB" | b"AR" => Some(data.needs_flush_to_id),
        b"GP" | b"PT" | b"CV" => None,
        _ => None,
    }
}

pub fn object_is_in_wpaint_select_vert(object: &Object) -> bool {
    if object.object_type != OB_MESH {
        return false;
    }
    match &object.data {
        Some(data) => {
            object.mode & OB_MODE_WEIGHT_PAINT != 0
                && !data.edit_data_present
                && data.select_mode_vertex
        }
        None => false,
    }
}

pub fn object_has_mode_data(object: &Object, object_mode: i32) -> bool {
    if object_mode & OB_MODE_EDIT != 0 {
        if object_is_in_editmode(object) {
            return true;
        }
    } else if object_mode & OB_MODE_VERTEX_PAINT != 0 {
        if object.sculpt_session_mode == Some(OB_MODE_VERTEX_PAINT) {
            return true;
        }
    } else if object_mode & OB_MODE_WEIGHT_PAINT != 0 {
        if object.sculpt_session_mode == Some(OB_MODE_WEIGHT_PAINT) {
            return true;
        }
    } else if object_mode & OB_MODE_SCULPT != 0 {
        if object.sculpt_session_mode == Some(OB_MODE_SCULPT) {
            return true;
        }
    } else if object_mode & OB_MODE_POSE != 0 && object.has_pose {
        return true;
    }
    false
}

pub fn object_is_mode_compat(object: &Object, object_mode: i32) -> bool {
    object.mode == object_mode || object.mode & object_mode != 0
}

pub fn object_visibility(object: &Object, eval_mode: i32) -> i32 {
    if object.base_flag & BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT == 0 {
        return 0;
    }
    let mut visibility = OB_VISIBLE_SELF;
    if !object.particle_systems.is_empty() {
        visibility |= OB_VISIBLE_INSTANCES | OB_VISIBLE_PARTICLES;
    } else if object.transflag & OB_DUPLI != 0 {
        visibility |= OB_VISIBLE_INSTANCES;
    }
    if object.has_geometry_set_instances {
        visibility |= OB_VISIBLE_INSTANCES;
    }
    if visibility & (OB_VISIBLE_PARTICLES | OB_VISIBLE_INSTANCES) != 0 {
        let show_self = match eval_mode {
            DAG_EVAL_RENDER => object.duplicator_visibility_flag & OB_DUPLI_FLAG_RENDER != 0,
            _ => object.duplicator_visibility_flag & OB_DUPLI_FLAG_VIEWPORT != 0,
        };
        if !show_self {
            visibility &= !OB_VISIBLE_SELF;
        }
    }
    visibility
}

pub fn object_exists_check(scene: &[Object], object_index: usize) -> bool {
    object_index < scene.len()
}

pub fn obdata_default_name(object_type: i16) -> &'static str {
    match object_type {
        OB_MESH => "Mesh",
        OB_CURVES_LEGACY => "Curve",
        OB_SURF => "Surf",
        OB_FONT => "Text",
        OB_MBALL => "Mball",
        OB_CAMERA => "Camera",
        OB_LAMP => "Light",
        OB_LATTICE => "Lattice",
        OB_ARMATURE => "Armature",
        OB_SPEAKER => "Speaker",
        OB_CURVES => "Curves",
        OB_POINTCLOUD => "PointCloud",
        OB_VOLUME => "Volume",
        OB_LIGHTPROBE => "LightProbe",
        OB_GREASE_PENCIL => "GreasePencil",
        _ => "Empty",
    }
}

fn obdata_id_type(object_type: i16) -> Option<[u8; 2]> {
    Some(match object_type {
        OB_MESH => *b"ME",
        OB_CURVES_LEGACY | OB_SURF | OB_FONT => *b"CU",
        OB_MBALL => *b"MB",
        OB_LAMP => *b"LA",
        OB_SPEAKER => *b"SP",
        OB_CAMERA => *b"CA",
        OB_LATTICE => *b"LT",
        OB_ARMATURE => *b"AR",
        OB_LIGHTPROBE => *b"LP",
        OB_CURVES => *b"CV",
        OB_POINTCLOUD => *b"PT",
        OB_VOLUME => *b"VO",
        OB_GREASE_PENCIL => *b"GP",
        _ => return None,
    })
}

pub fn object_obdata_add_from_type(object_type: i16, name: Option<&str>) -> Option<ObjectData> {
    let id_type = obdata_id_type(object_type)?;
    let mut data = ObjectData::new(name.unwrap_or_else(|| obdata_default_name(object_type)), id_type);
    if id_type == *b"CU" {
        data.curve_object_type = object_type;
    }
    Some(data)
}

pub fn object_obdata_to_type(data: &ObjectData) -> i32 {
    match &data.id_type {
        b"ME" => i32::from(OB_MESH),
        b"CU" => i32::from(data.curve_object_type),
        b"MB" => i32::from(OB_MBALL),
        b"LA" => i32::from(OB_LAMP),
        b"SP" => i32::from(OB_SPEAKER),
        b"CA" => i32::from(OB_CAMERA),
        b"LT" => i32::from(OB_LATTICE),
        b"AR" => i32::from(OB_ARMATURE),
        b"LP" => i32::from(OB_LIGHTPROBE),
        b"CV" => i32::from(OB_CURVES),
        b"PT" => i32::from(OB_POINTCLOUD),
        b"VO" => i32::from(OB_VOLUME),
        b"GP" => i32::from(OB_GREASE_PENCIL),
        _ => -1,
    }
}

pub fn object_add_only_object(object_type: i16, name: Option<&str>) -> Object {
    let mut object = Object::new(name.unwrap_or_else(|| obdata_default_name(object_type)), object_type);
    object.user_count -= 1;
    object
}

/// Add an object with fresh data to the scene; returns its index.
pub fn object_add(scene: &mut Vec<Object>, object_type: i16, name: Option<&str>) -> usize {
    let mut object = object_add_only_object(object_type, name);
    object.data = object_obdata_add_from_type(object_type, name);
    scene.push(object);
    scene.len() - 1
}

pub fn object_add_for_data(
    scene: &mut Vec<Object>,
    object_type: i16,
    name: Option<&str>,
    mut data: ObjectData,
    do_id_user: bool,
) -> usize {
    let mut object = object_add_only_object(object_type, name);
    if do_id_user {
        data.user_count += 1;
    }
    object.data = Some(data);
    scene.push(object);
    scene.len() - 1
}

pub fn object_copy_softbody(destination: &mut Object, source: &Object) {
    destination.has_softbody = source.has_softbody;
}

pub fn object_copy_particlesystem(source: &ParticleSystem) -> ParticleSystem {
    source.clone()
}

pub fn object_copy_particlesystems(destination: &mut Object, source: &Object) {
    if destination.object_type != OB_MESH {
        return;
    }
    destination.particle_systems = source
        .particle_systems
        .iter()
        .map(object_copy_particlesystem)
        .collect();
}

pub fn object_pose_context_check(object: &Object) -> bool {
    object.object_type == OB_ARMATURE && object.has_pose && object.mode & OB_MODE_POSE != 0
}

/// The posing armature for an object: itself in pose mode, else its
/// armature parent in pose mode.
pub fn object_pose_armature_get(scene: &[Object], object_index: usize) -> Option<usize> {
    let object = scene.get(object_index)?;
    if object_pose_context_check(object) {
        return Some(object_index);
    }
    let parent = object.parent?;
    if object_pose_context_check(scene.get(parent)?) {
        Some(parent)
    } else {
        None
    }
}

pub fn object_pose_armature_get_with_wpaint_check(
    scene: &[Object],
    object_index: usize,
) -> Option<usize> {
    let object = scene.get(object_index)?;
    match object.object_type {
        OB_MESH => {
            if object.mode & OB_MODE_WEIGHT_PAINT == 0 {
                return None;
            }
        }
        OB_GREASE_PENCIL => {
            if object.mode & OB_MODE_WEIGHT_GREASE_PENCIL == 0 {
                return None;
            }
        }
        _ => {}
    }
    object_pose_armature_get(scene, object_index)
}

pub fn object_transform_copy(destination: &mut Object, source: &Object) {
    object_tfm_copy(destination, source);
    destination.object_to_world = source.object_to_world;
    destination.world_to_object = source.world_to_object;
    destination.parentinv = source.parentinv;
    destination.constinv = source.constinv;
}

fn duplicate_flag_for_type(object_type: i16) -> i32 {
    match object_type {
        OB_MESH => USER_DUP_MESH,
        OB_CURVES_LEGACY => USER_DUP_CURVE,
        OB_SURF => USER_DUP_SURF,
        OB_FONT => USER_DUP_FONT,
        OB_MBALL => USER_DUP_MBALL,
        OB_LAMP => USER_DUP_LAMP,
        OB_ARMATURE => USER_DUP_ARM,
        OB_LATTICE => USER_DUP_LATTICE,
        OB_CAMERA => USER_DUP_CAMERA,
        OB_SPEAKER => USER_DUP_SPEAKER,
        OB_LIGHTPROBE => USER_DUP_LIGHTPROBE,
        OB_GREASE_PENCIL => USER_DUP_GPENCIL,
        OB_CURVES => USER_DUP_CURVES,
        OB_POINTCLOUD => USER_DUP_POINTCLOUD,
        OB_VOLUME => USER_DUP_VOLUME,
        _ => 0,
    }
}

/// Duplicate an object honouring the duplicate flags: data and
/// materials are only copied (rather than shared by name) when their
/// flag is set; particle systems likewise.
pub fn object_duplicate(source: &Object, dupflag: i32) -> Object {
    let mut copy = object_copy_data(source);
    if dupflag == 0 {
        return copy;
    }
    let duplicate_data = dupflag & duplicate_flag_for_type(source.object_type) != 0;
    if !duplicate_data {
        // Shared data: keep the reference but note the extra user.
        if let Some(data) = copy.data.as_mut() {
            data.user_count += 1;
        }
    }
    if dupflag & USER_DUP_MAT == 0 {
        // Materials stay shared; nothing to rename.
    } else if let Some(data) = copy.data.as_mut() {
        for slot in data.material_slots.iter_mut().flatten() {
            *slot = format!("{slot}.001");
        }
    }
    if dupflag & USER_DUP_PSYS == 0 {
        for psys in &mut copy.particle_systems {
            psys.settings_name = psys.settings_name.clone();
        }
    }
    if copy.object_type == OB_ARMATURE && copy.has_pose {
        copy.pose_recalc = true;
    }
    if let Some(data) = copy.data.as_mut() {
        data.edit_data_present = false;
    }
    copy
}

pub fn object_is_libdata(object: &Object) -> bool {
    object.is_linked
}
pub fn object_obdata_is_libdata(object: &Object) -> bool {
    object.data.as_ref().map_or(false, |d| d.is_linked)
}

/// Apply an initial size to the data types that carry one.
pub fn object_obdata_size_init(object: &mut Object, size: f32) {
    match object.object_type {
        OB_EMPTY => object.empty_drawsize *= size,
        OB_FONT => {
            if let Some(data) = &mut object.data {
                data.font_size *= size;
            }
        }
        OB_CAMERA => {
            if let Some(data) = &mut object.data {
                data.camera_drawsize *= size;
            }
        }
        OB_LAMP => {
            if let Some(data) = &mut object.data {
                data.light_radius *= size;
                data.light_area_size = data.light_area_size.map(|v| v * size);
            }
        }
        OB_LATTICE => {
            if let Some(data) = &mut object.data {
                for point in &mut data.lattice_points {
                    *point = point.map(|v| v * size);
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------
// Matrix API.

pub fn object_scale_to_mat3(object: &Object) -> Mat3 {
    let mut mat = MAT3_IDENTITY;
    for i in 0..3 {
        mat[i][i] = object.scale[i] * object.dscale[i];
    }
    mat
}

fn rotation_mat3(rotmode: i16, rot: [f32; 3], quat: [f32; 4], axis: [f32; 3], angle: f32) -> Mat3 {
    if rotmode > 0 {
        euler_to_mat3(rot, rotmode)
    } else if rotmode == ROT_MODE_AXISANGLE {
        axis_angle_to_mat3(axis, angle)
    } else {
        quat_to_mat3(quat)
    }
}

pub fn object_rot_to_mat3(object: &Object, use_drot: bool) -> Mat3 {
    let rotation = rotation_mat3(object.rotmode, object.rot, object.quat, object.rot_axis, object.rot_angle);
    if use_drot {
        let delta = rotation_mat3(
            object.rotmode,
            object.drot,
            object.dquat,
            object.drot_axis,
            object.drot_angle,
        );
        mat3_mul(&delta, &rotation)
    } else {
        rotation
    }
}

pub fn object_mat3_to_rot(object: &mut Object, mat: &Mat3, use_compat: bool) {
    let mut quat = mat3_normalized_to_quat(mat);
    // Remove the delta rotation so the stored channels reproduce `mat`
    // once the delta is re-applied.
    let delta_quat = match object.rotmode {
        ROT_MODE_QUAT => quat_normalize(object.dquat),
        ROT_MODE_AXISANGLE => axis_angle_to_quat(object.drot_axis, object.drot_angle),
        _ => euler_to_quat(object.drot, object.rotmode),
    };
    quat = quat_mul(quat_invert_normalized(delta_quat), quat);
    match object.rotmode {
        ROT_MODE_QUAT => object.quat = quat_normalize(quat),
        ROT_MODE_AXISANGLE => {
            let (axis, angle) = quat_to_axis_angle(quat);
            object.rot_axis = axis;
            object.rot_angle = angle;
        }
        _ => {
            object.rot = if use_compat {
                quat_to_compatible_euler(object.rot, object.rotmode, quat)
            } else {
                quat_to_euler(quat, object.rotmode)
            };
        }
    }
}

pub fn object_rot_to_quat(object: &Object) -> [f32; 4] {
    if object.rotmode > 0 {
        euler_to_quat(object.rot, object.rotmode)
    } else if object.rotmode == ROT_MODE_AXISANGLE {
        axis_angle_to_quat(object.rot_axis, object.rot_angle)
    } else {
        quat_normalize(object.quat)
    }
}

pub fn object_quat_to_rot(object: &mut Object, quat: [f32; 4]) {
    match object.rotmode {
        ROT_MODE_QUAT => object.quat = quat_normalize(quat),
        ROT_MODE_AXISANGLE => {
            let (axis, angle) = quat_to_axis_angle(quat);
            object.rot_axis = axis;
            object.rot_angle = angle;
        }
        _ => object.rot = quat_to_euler(quat, object.rotmode),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectTfmProtectedChannels {
    pub loc: [f32; 3],
    pub dloc: [f32; 3],
    pub scale: [f32; 3],
    pub dscale: [f32; 3],
    pub rot: [f32; 3],
    pub drot: [f32; 3],
    pub quat: [f32; 4],
    pub dquat: [f32; 4],
    pub rot_axis: [f32; 3],
    pub drot_axis: [f32; 3],
    pub rot_angle: f32,
    pub drot_angle: f32,
}

pub fn object_tfm_protected_backup(object: &Object) -> ObjectTfmProtectedChannels {
    ObjectTfmProtectedChannels {
        loc: object.loc,
        dloc: object.dloc,
        scale: object.scale,
        dscale: object.dscale,
        rot: object.rot,
        drot: object.drot,
        quat: object.quat,
        dquat: object.dquat,
        rot_axis: object.rot_axis,
        drot_axis: object.drot_axis,
        rot_angle: object.rot_angle,
        drot_angle: object.drot_angle,
    }
}

pub fn object_tfm_protected_restore(
    object: &mut Object,
    backup: &ObjectTfmProtectedChannels,
    protectflag: i32,
) {
    for i in 0..3 {
        if protectflag & (OB_LOCK_LOCX << i) != 0 {
            object.loc[i] = backup.loc[i];
            object.dloc[i] = backup.dloc[i];
        }
        if protectflag & (OB_LOCK_SCALEX << i) != 0 {
            object.scale[i] = backup.scale[i];
            object.dscale[i] = backup.dscale[i];
        }
        if protectflag & (OB_LOCK_ROTX << i) != 0 {
            object.rot[i] = backup.rot[i];
            object.drot[i] = backup.drot[i];
            object.quat[i + 1] = backup.quat[i + 1];
            object.dquat[i + 1] = backup.dquat[i + 1];
            object.rot_axis[i] = backup.rot_axis[i];
            object.drot_axis[i] = backup.drot_axis[i];
        }
    }
    if protectflag & OB_LOCK_ROT4D != 0 && protectflag & OB_LOCK_ROTW != 0 {
        object.quat[0] = backup.quat[0];
        object.dquat[0] = backup.dquat[0];
        object.rot_angle = backup.rot_angle;
        object.drot_angle = backup.drot_angle;
    }
}

pub fn object_tfm_copy(destination: &mut Object, source: &Object) {
    let backup = object_tfm_protected_backup(source);
    destination.loc = backup.loc;
    destination.dloc = backup.dloc;
    destination.scale = backup.scale;
    destination.dscale = backup.dscale;
    destination.rot = backup.rot;
    destination.drot = backup.drot;
    destination.quat = backup.quat;
    destination.dquat = backup.dquat;
    destination.rot_axis = backup.rot_axis;
    destination.drot_axis = backup.drot_axis;
    destination.rot_angle = backup.rot_angle;
    destination.drot_angle = backup.drot_angle;
}

pub fn object_to_mat3(object: &Object) -> Mat3 {
    mat3_mul(&object_rot_to_mat3(object, true), &object_scale_to_mat3(object))
}

pub fn object_to_mat4(object: &Object) -> Mat4 {
    let loc = [
        object.loc[0] + object.dloc[0],
        object.loc[1] + object.dloc[1],
        object.loc[2] + object.dloc[2],
    ];
    mat4_from_mat3(&object_to_mat3(object), loc)
}

pub fn object_delta_matrix_get(object: &Object) -> Mat4 {
    let mut scale_mat = MAT3_IDENTITY;
    for i in 0..3 {
        scale_mat[i][i] = object.dscale[i];
    }
    let rotation = rotation_mat3(
        object.rotmode,
        object.drot,
        object.dquat,
        object.drot_axis,
        object.drot_angle,
    );
    mat4_from_mat3(&mat3_mul(&rotation, &scale_mat), object.dloc)
}

/// Parent-effect inputs that live in other subsystems, supplied by the
/// caller: curve-path matrix, bone matrices, vertex positions.
#[derive(Clone, Debug, Default)]
pub struct ParentEffect {
    pub curve_path_matrix: Option<Mat4>,
    pub bone_chan_matrix: Option<Mat4>,
    pub bone_pose_matrix: Option<Mat4>,
    pub bone_length: f32,
    pub bone_relative_parenting: bool,
    pub parent_vertices: Vec<[f32; 3]>,
    pub parent_vertex_original_indices: Option<Vec<i32>>,
}

fn give_parvert(parent: &Object, effect: &ParentEffect, nr: i32, use_evaluated_indices: bool) -> [f32; 3] {
    let positions = if !effect.parent_vertices.is_empty() {
        &effect.parent_vertices
    } else if let Some(data) = &parent.data {
        if parent.object_type == OB_LATTICE {
            &data.lattice_points
        } else {
            &data.positions
        }
    } else {
        return [0.0; 3];
    };
    if use_evaluated_indices {
        if let Some(indices) = &effect.parent_vertex_original_indices {
            let mut sum = [0.0f32; 3];
            let mut count = 0usize;
            for (i, &original) in indices.iter().enumerate() {
                if original == nr {
                    if let Some(position) = positions.get(i) {
                        sum = [sum[0] + position[0], sum[1] + position[1], sum[2] + position[2]];
                        count += 1;
                    }
                }
            }
            if count > 0 {
                return sum.map(|v| v / count as f32);
            }
            return [0.0; 3];
        }
    }
    if nr >= 0 {
        positions.get(nr as usize).copied().unwrap_or([0.0; 3])
    } else {
        [0.0; 3]
    }
}

pub fn object_get_parent_matrix(
    object: &Object,
    parent: &Object,
    effect: &ParentEffect,
) -> Mat4 {
    let use_evaluated_indices = object.transflag & OB_PARENT_USE_FINAL_INDICES == 0;
    match object.partype & PARTYPE_MASK {
        PAROBJECT => {
            if parent.object_type == OB_CURVES_LEGACY {
                if let Some(path_matrix) = effect.curve_path_matrix {
                    return mat4_mul(&parent.object_to_world, &path_matrix);
                }
            }
            parent.object_to_world
        }
        PARBONE => {
            let local = if parent.object_type != OB_ARMATURE {
                MAT4_IDENTITY
            } else if effect.bone_relative_parenting {
                effect.bone_chan_matrix.unwrap_or(MAT4_IDENTITY)
            } else if let Some(mut pose_matrix) = effect.bone_pose_matrix {
                let offset = [
                    pose_matrix[1][0] * effect.bone_length * object.parent_bone_head_tail_factor,
                    pose_matrix[1][1] * effect.bone_length * object.parent_bone_head_tail_factor,
                    pose_matrix[1][2] * effect.bone_length * object.parent_bone_head_tail_factor,
                ];
                pose_matrix[3][0] += offset[0];
                pose_matrix[3][1] += offset[1];
                pose_matrix[3][2] += offset[2];
                pose_matrix
            } else {
                MAT4_IDENTITY
            };
            mat4_mul(&parent.object_to_world, &local)
        }
        PARVERT1 => {
            let vertex = give_parvert(parent, effect, object.par1, use_evaluated_indices);
            let world = mat4_transform_point(&parent.object_to_world, vertex);
            let mut mat = MAT4_IDENTITY;
            mat[3] = [world[0], world[1], world[2], 1.0];
            mat
        }
        PARVERT3 => {
            let local = if matches!(parent.object_type, OB_MESH | OB_CURVES_LEGACY | OB_SURF | OB_LATTICE) {
                let v1 = give_parvert(parent, effect, object.par1, use_evaluated_indices);
                let v2 = give_parvert(parent, effect, object.par2, use_evaluated_indices);
                let v3 = give_parvert(parent, effect, object.par3, use_evaluated_indices);
                let quat = tri_to_quat(v1, v2, v3);
                let mid = [
                    (v1[0] + v2[0] + v3[0]) / 3.0,
                    (v1[1] + v2[1] + v3[1]) / 3.0,
                    (v1[2] + v2[2] + v3[2]) / 3.0,
                ];
                mat4_from_mat3(&quat_to_mat3(quat), mid)
            } else {
                MAT4_IDENTITY
            };
            mat4_mul(&parent.object_to_world, &local)
        }
        PARSKEL => parent.object_to_world,
        _ => MAT4_IDENTITY,
    }
}

pub fn object_matrix_local_get(object: &Object, parent: Option<(&Object, &ParentEffect)>) -> Mat4 {
    match parent {
        Some((parent, effect)) => {
            let parent_matrix = object_get_parent_matrix(object, parent, effect);
            mat4_mul(&mat4_invert(&parent_matrix), &object.object_to_world)
        }
        None => object.object_to_world,
    }
}

/// Solve parenting into a world matrix; also returns the origin matrix
/// (parent effect including parent-inverse) when requested.
pub fn solve_parenting(
    object: &Object,
    parent: &Object,
    effect: &ParentEffect,
) -> (Mat4, Mat4, [f32; 3]) {
    let local = object_to_mat4(object);
    let parent_matrix = object_get_parent_matrix(object, parent, effect);
    let total = mat4_mul(&parent_matrix, &object.parentinv);
    let world = mat4_mul(&total, &local);
    let origin = if object.partype & PARTYPE_MASK == PARSKEL {
        [
            parent.object_to_world[3][0],
            parent.object_to_world[3][1],
            parent.object_to_world[3][2],
        ]
    } else {
        [parent_matrix[3][0], parent_matrix[3][1], parent_matrix[3][2]]
    };
    (world, total, origin)
}

pub fn object_where_is_calc_mat4(
    object: &Object,
    parent: Option<(&Object, &ParentEffect)>,
) -> Mat4 {
    match parent {
        Some((parent, effect)) => solve_parenting(object, parent, effect).0,
        None => object_to_mat4(object),
    }
}

/// Full where-is: parenting, then negative-scale flagging. Constraint
/// and rigid-body effects are applied by the caller between the two
/// steps upstream; `constraint_matrix` models their combined result.
pub fn object_where_is_calc(
    object: &mut Object,
    parent: Option<(&Object, &ParentEffect)>,
    constraint_matrix: Option<Mat4>,
) {
    match parent {
        Some((parent, effect)) => {
            let (world, _, origin) = solve_parenting(object, parent, effect);
            object.object_to_world = world;
            object.parent_display_origin = origin;
        }
        None => object.object_to_world = object_to_mat4(object),
    }
    if !object.constraints.is_empty() && object.transflag & OB_NO_CONSTRAINTS == 0 {
        if let Some(matrix) = constraint_matrix {
            object.object_to_world = matrix;
        }
    }
    if mat4_is_negative(&object.object_to_world) {
        object.transflag |= OB_NEG_SCALE;
    } else {
        object.transflag &= !OB_NEG_SCALE;
    }
    object.world_to_object = mat4_invert(&object.object_to_world);
}

/// Parent matrix as if the object had identity local transform, used
/// when (re)parenting to compute the parent inverse.
pub fn object_calc_parent(object: &Object, parent: &Object, effect: &ParentEffect) -> Mat4 {
    let mut workob = object.clone();
    workob.loc = [0.0; 3];
    workob.dloc = [0.0; 3];
    workob.scale = [1.0; 3];
    workob.dscale = [1.0; 3];
    workob.rot = [0.0; 3];
    workob.drot = [0.0; 3];
    workob.quat = [1.0, 0.0, 0.0, 0.0];
    workob.dquat = [1.0, 0.0, 0.0, 0.0];
    workob.rot_angle = 0.0;
    workob.drot_angle = 0.0;
    workob.parentinv = MAT4_IDENTITY;
    workob.constinv = MAT4_IDENTITY;
    workob.constraints.clear();
    solve_parenting(&workob, parent, effect).0
}

fn mat4_to_loc_rot_size(mat: &Mat4) -> ([f32; 3], Mat3, [f32; 3]) {
    let loc = [mat[3][0], mat[3][1], mat[3][2]];
    let mut size = [0.0f32; 3];
    let mut rot = MAT3_IDENTITY;
    for col in 0..3 {
        size[col] = vec_len([mat[col][0], mat[col][1], mat[col][2]]);
        if size[col] != 0.0 {
            for row in 0..3 {
                rot[col][row] = mat[col][row] / size[col];
            }
        }
    }
    if mat4_is_negative(mat) {
        // Keep the mirror on the first axis, as decomposition does.
        size[0] = -size[0];
        for row in 0..3 {
            rot[0][row] = -rot[0][row];
        }
    }
    (loc, rot, size)
}

pub fn object_apply_mat4_ex(
    object: &mut Object,
    mat: &Mat4,
    parent: Option<(&Object, &ParentEffect)>,
    parentinv: &Mat4,
    use_compat: bool,
) {
    let local_mat = match parent {
        Some((parent, effect)) => {
            let parent_matrix = object_get_parent_matrix(object, parent, effect);
            let diff = mat4_mul(&parent_matrix, parentinv);
            mat4_mul(&mat4_invert(&diff), mat)
        }
        None => *mat,
    };
    let (loc, rot, size) = mat4_to_loc_rot_size(&local_mat);
    object.loc = loc;
    object.scale = size;
    object_mat3_to_rot(object, &rot, use_compat);
    for i in 0..3 {
        object.loc[i] -= object.dloc[i];
        if object.dscale[i] != 0.0 {
            object.scale[i] /= object.dscale[i];
        }
    }
}

pub fn object_apply_mat4(
    object: &mut Object,
    mat: &Mat4,
    use_compat: bool,
    parent: Option<(&Object, &ParentEffect)>,
) {
    let parentinv = object.parentinv;
    object_apply_mat4_ex(object, mat, parent, &parentinv, use_compat);
}

fn orthogonalize_mat4(m: &Mat4) -> Mat4 {
    let mut basis = [
        vec_normalize([m[0][0], m[0][1], m[0][2]]),
        vec_normalize([m[1][0], m[1][1], m[1][2]]),
        vec_normalize([m[2][0], m[2][1], m[2][2]]),
    ];
    // Gram-Schmidt in axis order for stability.
    let dot01 = basis[0][0] * basis[1][0] + basis[0][1] * basis[1][1] + basis[0][2] * basis[1][2];
    for i in 0..3 {
        basis[1][i] -= basis[0][i] * dot01;
    }
    basis[1] = vec_normalize(basis[1]);
    basis[2] = vec_cross(basis[0], basis[1]);
    if mat4_is_negative(m) {
        basis[2] = basis[2].map(|v| -v);
    }
    mat4_from_mat3(&basis, [m[3][0], m[3][1], m[3][2]])
}

/// Recompute the parent inverse from the orthonormalized parent
/// matrix while preserving the object's world transform.
pub fn object_apply_parent_inverse(object: &mut Object, parent: &Object, effect: &ParentEffect) {
    let parent_matrix = object_get_parent_matrix(object, parent, effect);
    let parent_inverse = mat4_invert(&parent_matrix);
    let orthonormal = orthogonalize_mat4(&parent_matrix);
    object.parentinv = mat4_mul(&parent_inverse, &orthonormal);
    let mut local = mat4_invert(&object.parentinv);
    local = mat4_mul(&local, &parent_inverse);
    local = mat4_mul(&local, &object.object_to_world);
    object_apply_mat4(object, &local, false, None);
}

// ---------------------------------------------------------------------
// Bounds and dimensions.

pub type Bounds = ([f32; 3], [f32; 3]);

pub fn object_boundbox_get(object: &Object) -> Option<Bounds> {
    match object.object_type {
        OB_LIGHTPROBE => Some(([-1.0; 3], [1.0; 3])),
        OB_MBALL => object_evaluated_geometry_bounds(object),
        OB_MESH
        | OB_CURVES_LEGACY
        | OB_SURF
        | OB_FONT
        | OB_LATTICE
        | OB_ARMATURE
        | OB_CURVES
        | OB_POINTCLOUD
        | OB_VOLUME
        | OB_GREASE_PENCIL => object.data.as_ref().and_then(|d| d.bounds),
        _ => None,
    }
}

pub fn object_boundbox_eval_cached_get(object: &Object) -> Option<Bounds> {
    object.bounds_eval.or_else(|| object_boundbox_get(object))
}

pub fn object_evaluated_geometry_bounds(object: &Object) -> Option<Bounds> {
    object.evaluated_geometry_bounds
}

fn boundbox_to_dimensions(object: &Object, bounds: Option<Bounds>) -> [f32; 3] {
    let Some((min, max)) = bounds else {
        return [0.0; 3];
    };
    let mut dimensions = [0.0f32; 3];
    for i in 0..3 {
        let axis_scale = vec_len([
            object.object_to_world[i][0],
            object.object_to_world[i][1],
            object.object_to_world[i][2],
        ]);
        dimensions[i] = axis_scale * (max[i] - min[i]);
    }
    dimensions
}

pub fn object_dimensions_get(object: &Object) -> [f32; 3] {
    boundbox_to_dimensions(object, object_boundbox_get(object))
}
pub fn object_dimensions_eval_cached_get(object: &Object) -> [f32; 3] {
    boundbox_to_dimensions(object, object_boundbox_eval_cached_get(object))
}

/// Set dimensions on axes not masked out. Note the upstream mask
/// semantics: a set bit *skips* that axis.
pub fn object_dimensions_set_ex(
    object: &mut Object,
    value: [f32; 3],
    axis_mask: i32,
    original: Option<([f32; 3], Mat4)>,
) {
    let Some((min, max)) = object_boundbox_eval_cached_get(object) else {
        return;
    };
    let mut len = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    for i in 0..3 {
        if (1 << i) & axis_mask == 0 {
            if let Some((scale_orig, matrix_orig)) = &original {
                let axis_len = vec_len([
                    matrix_orig[i][0],
                    matrix_orig[i][1],
                    matrix_orig[i][2],
                ]);
                let scale_delta = axis_len / scale_orig[i];
                if scale_delta.is_finite() {
                    len[i] *= scale_delta;
                }
            }
            let scale = (value[i] / len[i]).copysign(object.scale[i]);
            if scale.is_finite() {
                object.scale[i] = scale;
            }
        }
    }
}

pub fn object_dimensions_set(object: &mut Object, value: [f32; 3], axis_mask: i32) {
    object_dimensions_set_ex(object, value, axis_mask, None);
}

pub fn object_minmax(object: &Object, min: &mut [f32; 3], max: &mut [f32; 3]) {
    let mut include = |point: [f32; 3]| {
        for i in 0..3 {
            min[i] = min[i].min(point[i]);
            max[i] = max[i].max(point[i]);
        }
    };
    if let Some((bounds_min, bounds_max)) = object_boundbox_get(object) {
        // All corners, so rotated bounds stay conservative.
        for corner in 0..8 {
            let point = [
                if corner & 1 == 0 { bounds_min[0] } else { bounds_max[0] },
                if corner & 2 == 0 { bounds_min[1] } else { bounds_max[1] },
                if corner & 4 == 0 { bounds_min[2] } else { bounds_max[2] },
            ];
            include(mat4_transform_point(&object.object_to_world, point));
        }
        return;
    }
    let mut size = object.scale;
    if object.object_type == OB_EMPTY {
        size = size.map(|v| v * object.empty_drawsize);
    }
    let loc = [
        object.object_to_world[3][0],
        object.object_to_world[3][1],
        object.object_to_world[3][2],
    ];
    include([loc[0] + size[0], loc[1] + size[1], loc[2] + size[2]]);
    include([loc[0] - size[0], loc[1] - size[1], loc[2] - size[2]]);
}

pub fn object_empty_draw_type_set(object: &mut Object, value: i8) {
    object.empty_drawtype = value;
    object.has_image_user = object.object_type == OB_EMPTY && value == OB_EMPTY_IMAGE;
}

pub fn object_empty_image_frame_is_visible(object: &Object, is_perspective: bool) -> bool {
    if is_perspective {
        object.empty_image_visibility_flag & OB_EMPTY_IMAGE_HIDE_PERSPECTIVE == 0
    } else {
        object.empty_image_visibility_flag & OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC == 0
    }
}

/// `view_direction` is the view Z axis (orthographic) or the vector
/// from the object to the camera (perspective).
pub fn object_empty_image_data_is_visible(
    object: &Object,
    is_perspective: bool,
    view_direction: [f32; 3],
) -> bool {
    let flag = object.empty_image_visibility_flag;
    let z_axis = [
        object.object_to_world[2][0],
        object.object_to_world[2][1],
        object.object_to_world[2][2],
    ];
    if flag & (OB_EMPTY_IMAGE_HIDE_BACK | OB_EMPTY_IMAGE_HIDE_FRONT) != 0 {
        let dot = z_axis[0] * view_direction[0]
            + z_axis[1] * view_direction[1]
            + z_axis[2] * view_direction[2];
        let eps = if is_perspective { 0.0 } else { 1e-5 };
        if flag & OB_EMPTY_IMAGE_HIDE_BACK != 0 && dot < eps {
            return false;
        }
        if flag & OB_EMPTY_IMAGE_HIDE_FRONT != 0 && dot > -eps {
            return false;
        }
    }
    if flag & OB_EMPTY_IMAGE_HIDE_NON_AXIS_ALIGNED != 0 {
        let axis = vec_normalize(z_axis);
        let view = vec_normalize(view_direction);
        let dot = axis[0] * view[0] + axis[1] * view[1] + axis[2] * view[2];
        let projected = [
            axis[0] - view[0] * dot,
            axis[1] - view[1] * dot,
            axis[2] - view[2] * dot,
        ];
        if projected.iter().map(|v| v * v).sum::<f32>() > 1e-5 {
            return false;
        }
    }
    true
}

pub fn object_minmax_empty_drawtype(object: &Object) -> Option<Bounds> {
    debug_assert_eq!(object.object_type, OB_EMPTY);
    let radius = object.empty_drawsize;
    let (mut min, mut max) = ([0.0f32; 3], [0.0f32; 3]);
    match object.empty_drawtype {
        OB_ARROWS => max = [radius; 3],
        OB_PLAINAXES | OB_CUBE | OB_EMPTY_SPHERE => {
            min = [-radius; 3];
            max = [radius; 3];
        }
        OB_CIRCLE => {
            min = [-radius, 0.0, -radius];
            max = [radius, 0.0, radius];
        }
        OB_SINGLE_ARROW => max[2] = radius,
        OB_EMPTY_CONE => {
            min = [-radius, 0.0, -radius];
            max = [radius, radius * 2.0, radius];
        }
        OB_EMPTY_IMAGE => {
            let ofs = object.image_offset;
            min[0] = ofs[0] * radius;
            min[1] = ofs[1] * radius;
            max[0] = radius + ofs[0] * radius;
            max[1] = radius + ofs[1] * radius;
            for i in 0..2 {
                min[i] = min[i].min(0.0);
                max[i] = max[i].max(0.0);
            }
        }
        _ => return None,
    }
    Some((min, max))
}

/// Merge bounds of instanced copies (matrix + local bounds + no-draw).
pub fn object_minmax_dupli(
    object: &Object,
    duplis: &[(Mat4, Option<Bounds>, bool)],
    use_hidden: bool,
    min: &mut [f32; 3],
    max: &mut [f32; 3],
) -> bool {
    if object.transflag & OB_DUPLI == 0 && !object.evaluated_data_present {
        return false;
    }
    let mut ok = false;
    for (mat, bounds, no_draw) in duplis {
        if (!use_hidden && *no_draw) || bounds.is_none() {
            continue;
        }
        let (bounds_min, bounds_max) = bounds.unwrap();
        for corner in 0..8 {
            let point = [
                if corner & 1 == 0 { bounds_min[0] } else { bounds_max[0] },
                if corner & 2 == 0 { bounds_min[1] } else { bounds_max[1] },
                if corner & 4 == 0 { bounds_min[2] } else { bounds_max[2] },
            ];
            let world = mat4_transform_point(mat, point);
            for i in 0..3 {
                min[i] = min[i].min(world[i]);
                max[i] = max[i].max(world[i]);
            }
        }
        ok = true;
    }
    ok
}

/// Visit display points (evaluated positions supplied on the data).
pub fn object_foreach_display_point<F: FnMut([f32; 3])>(
    object: &Object,
    matrix: &Mat4,
    mut callback: F,
) {
    if let Some(data) = &object.data {
        for position in &data.positions {
            callback(mat4_transform_point(matrix, *position));
        }
    }
}

pub fn scene_foreach_display_point<F: FnMut([f32; 3])>(scene: &[Object], mut callback: F) {
    for object in scene {
        if object.base_flag & BASE_SELECTED != 0 {
            let matrix = object.object_to_world;
            object_foreach_display_point(object, &matrix, &mut callback);
        }
    }
}

// ---------------------------------------------------------------------
// Transform backup and protected setters.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObTfmBack {
    pub channels: ObjectTfmProtectedChannels,
    pub object_to_world: Mat4,
    pub parentinv: Mat4,
    pub constinv: Mat4,
    pub world_to_object: Mat4,
}

pub fn object_tfm_backup(object: &Object) -> ObTfmBack {
    ObTfmBack {
        channels: object_tfm_protected_backup(object),
        object_to_world: object.object_to_world,
        parentinv: object.parentinv,
        constinv: object.constinv,
        world_to_object: object.world_to_object,
    }
}

pub fn object_tfm_restore(object: &mut Object, backup: &ObTfmBack) {
    let channels = backup.channels;
    object.loc = channels.loc;
    object.dloc = channels.dloc;
    object.scale = channels.scale;
    object.dscale = channels.dscale;
    object.rot = channels.rot;
    object.drot = channels.drot;
    object.quat = channels.quat;
    object.dquat = channels.dquat;
    object.rot_axis = channels.rot_axis;
    object.drot_axis = channels.drot_axis;
    object.rot_angle = channels.rot_angle;
    object.drot_angle = channels.drot_angle;
    object.object_to_world = backup.object_to_world;
    object.parentinv = backup.parentinv;
    object.constinv = backup.constinv;
    object.world_to_object = backup.world_to_object;
}

pub fn object_protected_location_set(object: &mut Object, location: [f32; 3]) {
    for i in 0..3 {
        if object.protectflag & (OB_LOCK_LOCX << i) == 0 {
            object.loc[i] = location[i];
        }
    }
}
pub fn object_protected_scale_set(object: &mut Object, scale: [f32; 3]) {
    for i in 0..3 {
        if object.protectflag & (OB_LOCK_SCALEX << i) == 0 {
            object.scale[i] = scale[i];
        }
    }
}
pub fn object_protected_rotation_quaternion_set(object: &mut Object, quat: [f32; 4]) {
    if object.protectflag & OB_LOCK_ROTW == 0 {
        object.quat[0] = quat[0];
    }
    for i in 0..3 {
        if object.protectflag & (OB_LOCK_ROTX << i) == 0 {
            object.quat[i + 1] = quat[i + 1];
        }
    }
}
pub fn object_protected_rotation_euler_set(object: &mut Object, euler: [f32; 3]) {
    for i in 0..3 {
        if object.protectflag & (OB_LOCK_ROTX << i) == 0 {
            object.rot[i] = euler[i];
        }
    }
}
pub fn object_protected_rotation_axisangle_set(
    object: &mut Object,
    axis: [f32; 3],
    angle: f32,
) {
    for i in 0..3 {
        if object.protectflag & (OB_LOCK_ROTX << i) == 0 {
            object.rot_axis[i] = axis[i];
        }
    }
    if object.protectflag & OB_LOCK_ROTW == 0 {
        object.rot_angle = angle;
    }
}

// ---------------------------------------------------------------------
// Evaluation dispatch, sculpt, texspace, evaluated data access.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectUpdateAction {
    None,
    TransformOnly,
    TransformAndData,
}

pub fn object_handle_update(
    object: &mut Object,
    recalc_object: bool,
    recalc_data: bool,
    parent: Option<(&Object, &ParentEffect)>,
) -> ObjectUpdateAction {
    if !recalc_object && !recalc_data {
        return ObjectUpdateAction::None;
    }
    if recalc_data && object.object_type == OB_ARMATURE && !object.has_pose {
        object.has_pose = true;
        object.pose_recalc = true;
    }
    object_where_is_calc(object, parent, None);
    if recalc_data {
        ObjectUpdateAction::TransformAndData
    } else {
        ObjectUpdateAction::TransformOnly
    }
}

pub fn object_use_sculptsession(mode: i32, experimental_texture_paint: bool) -> bool {
    let mut allowed = OB_MODE_ALL_SCULPT;
    if experimental_texture_paint {
        allowed |= OB_MODE_TEXTURE_PAINT;
    }
    mode & allowed != 0
}

pub fn object_sculpt_data_create(object: &mut Object) {
    debug_assert!(object.sculpt_session_mode.is_none());
    object.sculpt_session_mode = Some(object.mode);
}

pub fn object_obdata_texspace_get(object: &Object) -> Option<(i8, [f32; 3], [f32; 3])> {
    let data = object.data.as_ref()?;
    match &data.id_type {
        b"ME" | b"CU" | b"MB" => Some((
            data.texspace_flag,
            data.texspace_location,
            data.texspace_size,
        )),
        _ => None,
    }
}

pub fn object_get_evaluated_mesh(object: &Object, geometry_evaluated: bool) -> bool {
    geometry_evaluated && object.evaluated_data_present && object.evaluated_data_is_mesh
}

pub fn object_get_lattice(object: &Object) -> Option<&ObjectData> {
    object
        .data
        .as_ref()
        .filter(|data| data.id_type == *b"LT")
}

pub fn object_get_evaluated_lattice(object: &Object) -> bool {
    object.evaluated_data_present
        && object.data.as_ref().map_or(false, |d| d.id_type == *b"LT")
}

// ---------------------------------------------------------------------
// Point-cache IDs and shape keys.

/// Insert the smallest unused point-cache index.
pub fn object_insert_ptcache(object: &mut Object) -> i32 {
    object.point_cache_ids.sort_unstable();
    let mut index = 0i32;
    for &existing in &object.point_cache_ids {
        if index < existing {
            break;
        }
        index += 1;
    }
    object.point_cache_ids.push(index);
    index
}

pub fn object_delete_ptcache(object: &mut Object, index: i32) {
    if let Some(position) = object.point_cache_ids.iter().position(|&id| id == index) {
        object.point_cache_ids.remove(position);
    }
}

fn shapekey_supported(object_type: i16) -> bool {
    matches!(object_type, OB_MESH | OB_CURVES_LEGACY | OB_SURF | OB_LATTICE)
}

/// Insert a shape key. The first key becomes the reference; later keys
/// copy the reference data unless `from_mix` supplies evaluated data.
pub fn object_shapekey_insert(
    object: &mut Object,
    name: &str,
    from_mix: bool,
    evaluated_data: Option<Vec<f32>>,
    base_data: Vec<f32>,
) -> Option<usize> {
    if !shapekey_supported(object.object_type) {
        return None;
    }
    let data = object.data.as_mut()?;
    let keys = data.shape_keys.get_or_insert_with(ShapeKeys::default);
    let is_new = keys.blocks.is_empty();
    let block_data = if is_new {
        base_data
    } else if from_mix {
        evaluated_data.unwrap_or_else(|| keys.blocks[0].data.clone())
    } else if object.object_type == OB_MESH {
        base_data
    } else {
        keys.blocks[0].data.clone()
    };
    keys.blocks.push(KeyBlock {
        name: name.to_owned(),
        relative: 0,
        data: block_data,
        value: 0.0,
    });
    if is_new {
        keys.reference_index = Some(0);
    }
    let index = keys.blocks.len() - 1;
    if object.shape_number <= 0 {
        object.shape_number = (index + 1) as i32;
    }
    Some(index)
}

pub fn object_shapekey_free(object: &mut Object) -> bool {
    match object.data.as_mut() {
        Some(data) if data.shape_keys.is_some() => {
            data.shape_keys = None;
            object.shape_number = 0;
            true
        }
        _ => false,
    }
}

pub fn object_shapekey_remove(object: &mut Object, block_index: usize) -> bool {
    let Some(data) = object.data.as_mut() else {
        return false;
    };
    let Some(keys) = data.shape_keys.as_mut() else {
        return false;
    };
    if block_index >= keys.blocks.len() {
        return false;
    }
    keys.blocks.remove(block_index);
    for block in &mut keys.blocks {
        if block.relative == block_index as i32 {
            block.relative = 0;
        } else if block.relative > block_index as i32 {
            block.relative -= 1;
        }
    }
    if keys.reference_index == Some(block_index) {
        keys.reference_index = if keys.blocks.is_empty() { None } else { Some(0) };
    } else if let Some(reference) = keys.reference_index {
        if reference > block_index {
            keys.reference_index = Some(reference - 1);
        }
    }
    if keys.blocks.is_empty() {
        data.shape_keys = None;
        object.shape_number = 0;
    } else if object.shape_number > 1 {
        object.shape_number -= 1;
    }
    true
}

// ---------------------------------------------------------------------
// Relationship and modification queries.

pub fn object_parent_loop_check(scene: &[Object], parent: Option<usize>, object: usize) -> bool {
    let mut current = parent;
    while let Some(index) = current {
        if index == object {
            return true;
        }
        current = scene.get(index).and_then(|o| o.parent);
    }
    false
}

pub fn object_flag_test_recursive(scene: &[Object], object: usize, flag: i32) -> bool {
    let mut current = Some(object);
    while let Some(index) = current {
        let Some(entry) = scene.get(index) else {
            return false;
        };
        if entry.flag & flag != 0 {
            return true;
        }
        current = entry.parent;
    }
    false
}

pub fn object_is_child_recursive(scene: &[Object], parent: usize, child: usize) -> bool {
    let mut current = scene.get(child).and_then(|o| o.parent);
    while let Some(index) = current {
        if index == parent {
            return true;
        }
        current = scene.get(index).and_then(|o| o.parent);
    }
    false
}

fn modifier_mode_flags(object: &Object, infos: &HashMap<i32, ModifierTypeInfo>) -> i32 {
    let mut flag = 0;
    for modifier in &object.modifiers {
        let _ = infos.get(&modifier.modifier_type);
        if modifier.mode & MODIFIER_MODE_REALTIME != 0 {
            flag |= MODIFIER_MODE_REALTIME;
        }
        if modifier.mode & MODIFIER_MODE_RENDER != 0 {
            flag |= MODIFIER_MODE_RENDER;
        }
    }
    flag
}

/// Bitmask of modifier modes that modify the object, plus shape keys.
pub fn object_is_modified(object: &Object, infos: &HashMap<i32, ModifierTypeInfo>) -> i32 {
    let mut flag = modifier_mode_flags(object, infos);
    if object
        .data
        .as_ref()
        .map_or(false, |d| d.shape_keys.is_some())
    {
        flag |= MODIFIER_MODE_REALTIME | MODIFIER_MODE_RENDER;
    }
    flag
}

pub fn object_moves_in_time(scene: &[Object], object_index: usize, recurse_parent: bool) -> bool {
    let Some(object) = scene.get(object_index) else {
        return false;
    };
    if object.animated || !object.constraints.is_empty() {
        return true;
    }
    if recurse_parent {
        if let Some(parent) = object.parent {
            return object_moves_in_time(scene, parent, true);
        }
    }
    false
}

pub fn object_deforms_in_time(scene: &[Object], object_index: usize) -> bool {
    let Some(object) = scene.get(object_index) else {
        return false;
    };
    if object.data.as_ref().map_or(false, |d| d.shape_keys.is_some()) {
        return true;
    }
    if !object.modifiers.is_empty() {
        return true;
    }
    object_moves_in_time(scene, object_index, true)
}

pub fn modifiers_has_animation(object: &Object) -> bool {
    object
        .modifier_animation_paths
        .iter()
        .any(|path| path.contains("modifiers["))
}

pub fn object_is_deform_modified(
    scene: &[Object],
    object_index: usize,
    infos: &HashMap<i32, ModifierTypeInfo>,
) -> i32 {
    let Some(object) = scene.get(object_index) else {
        return 0;
    };
    let mut flag = 0;
    if object.data.as_ref().map_or(false, |d| d.shape_keys.is_some()) {
        flag |= MODIFIER_MODE_REALTIME | MODIFIER_MODE_RENDER;
    }
    for modifier in &object.modifiers {
        let info = infos.get(&modifier.modifier_type).copied().unwrap_or_default();
        let can_deform = info.is_deform_only
            || matches!(
                modifier.modifier_type,
                MODIFIER_TYPE_MESH_SEQUENCE_CACHE | MODIFIER_TYPE_NODES
            )
            || modifier
                .object_ref
                .map_or(false, |reference| object_moves_in_time(scene, reference, true));
        if can_deform {
            if modifier.mode & MODIFIER_MODE_REALTIME != 0 {
                flag |= MODIFIER_MODE_REALTIME;
            }
            if modifier.mode & MODIFIER_MODE_RENDER != 0 {
                flag |= MODIFIER_MODE_RENDER;
            }
        }
    }
    flag
}

pub fn object_get_mirror_axes(object: &Object) -> [bool; 3] {
    let mut axes = [false; 3];
    for modifier in &object.modifiers {
        if modifier.modifier_type == MODIFIER_TYPE_MIRROR
            && modifier.mode & MODIFIER_MODE_REALTIME != 0
            && modifier.object_ref.is_none()
            && !modifier.mirror_no_merge
        {
            for i in 0..3 {
                axes[i] |= modifier.mirror_axes[i];
            }
        }
    }
    axes
}

pub fn object_scenes_users_get(scene_collections: &[Vec<usize>], object: usize) -> usize {
    scene_collections
        .iter()
        .filter(|collection| collection.contains(&object))
        .count()
}

pub fn object_movieclip_get(object: &Object) -> Option<String> {
    object
        .constraints
        .iter()
        .find(|c| !c.off && c.clip.is_some())
        .and_then(|c| c.clip.clone())
}

pub fn object_supports_material_slots(object: &Object) -> bool {
    matches!(
        object.object_type,
        OB_MESH
            | OB_CURVES_LEGACY
            | OB_SURF
            | OB_FONT
            | OB_MBALL
            | OB_CURVES
            | OB_POINTCLOUD
            | OB_VOLUME
            | OB_GREASE_PENCIL
    )
}

pub fn object_runtime_reset(object: &mut Object) {
    object.object_to_world = MAT4_IDENTITY;
    object.world_to_object = MAT4_IDENTITY;
    object.bounds_eval = None;
    object.evaluated_data_present = false;
    object.evaluated_geometry_bounds = None;
    object.has_curve_cache = false;
    object.temp_mesh_present = false;
    object.temp_curve_present = false;
    object.sculpt_session_mode = None;
    object.has_geometry_set_instances = false;
}

pub fn object_runtime_reset_on_copy(object: &mut Object) {
    object.evaluated_data_present = false;
    object.has_curve_cache = false;
    object.temp_mesh_present = false;
    object.temp_curve_present = false;
    object.evaluated_geometry_bounds = None;
    object.sculpt_session_mode = None;
    object.has_geometry_set_instances = false;
}

pub fn object_runtime_free_data(object: &mut Object) {
    object_free_derived_caches(object);
    object.sculpt_session_mode = None;
    object_runtime_reset(object);
}

fn relational_armature_find(scene: &[Object], object_index: usize) -> Option<usize> {
    let object = scene.get(object_index)?;
    if let Some(parent) = object.parent {
        if object.partype == PARSKEL
            && scene.get(parent).map_or(false, |p| p.object_type == OB_ARMATURE)
        {
            return Some(parent);
        }
    }
    for modifier in &object.modifiers {
        if modifier.modifier_type == MODIFIER_TYPE_ARMATURE {
            if let Some(reference) = modifier.object_ref {
                return Some(reference);
            }
        }
    }
    None
}

/// Collect selected objects plus requested relatives, deduplicated.
pub fn object_relational_superset(
    scene: &[Object],
    selected: &[usize],
    include_filter: i32,
) -> Vec<usize> {
    let mut result: Vec<usize> = Vec::new();
    let mut add = |result: &mut Vec<usize>, index: usize| {
        if !result.contains(&index) {
            result.push(index);
        }
    };
    for &index in selected {
        add(&mut result, index);
    }
    for &index in selected {
        if include_filter & (OB_REL_PARENT | OB_REL_PARENT_RECURSIVE) != 0 {
            let mut current = scene.get(index).and_then(|o| o.parent);
            while let Some(parent) = current {
                add(&mut result, parent);
                if include_filter & OB_REL_PARENT_RECURSIVE == 0 {
                    break;
                }
                current = scene.get(parent).and_then(|o| o.parent);
            }
        }
        if include_filter & (OB_REL_CHILDREN | OB_REL_CHILDREN_RECURSIVE) != 0 {
            for candidate in 0..scene.len() {
                let direct = scene[candidate].parent == Some(index);
                let recursive = object_is_child_recursive(scene, index, candidate);
                if direct || (include_filter & OB_REL_CHILDREN_RECURSIVE != 0 && recursive) {
                    add(&mut result, candidate);
                }
            }
        }
        if include_filter & OB_REL_MOD_ARMATURE != 0 {
            if let Some(armature) = relational_armature_find(scene, index) {
                add(&mut result, armature);
            }
        }
    }
    result
}

pub fn object_groups(collections: &[Vec<usize>], object: usize) -> Vec<usize> {
    collections
        .iter()
        .enumerate()
        .filter(|(_, members)| members.contains(&object))
        .map(|(i, _)| i)
        .collect()
}

pub fn object_groups_clear(collections: &mut [Vec<usize>], object: usize) {
    for members in collections {
        members.retain(|&member| member != object);
    }
}

/// Positions with original indices for KD-tree building; entries with
/// original index -1 are dropped for meshes.
pub fn object_positions_for_kdtree(object: &Object) -> (Vec<[f32; 3]>, Vec<i32>) {
    let Some(data) = &object.data else {
        return (Vec::new(), Vec::new());
    };
    match object.object_type {
        OB_MESH => {
            let mut positions = Vec::new();
            let mut indices = Vec::new();
            for (i, position) in data.positions.iter().enumerate() {
                let original = data
                    .original_indices
                    .as_ref()
                    .and_then(|list| list.get(i).copied())
                    .unwrap_or(i as i32);
                if original != -1 {
                    positions.push(*position);
                    indices.push(original);
                }
            }
            (positions, indices)
        }
        OB_CURVES_LEGACY | OB_SURF => (
            data.positions.clone(),
            (0..data.positions.len() as i32).collect(),
        ),
        OB_LATTICE => (
            data.lattice_points.clone(),
            (0..data.lattice_points.len() as i32).collect(),
        ),
        _ => (Vec::new(), Vec::new()),
    }
}

/// Whether a modifier of `modifier_type` on this object needs
/// subframe updates through its referenced objects.
pub fn object_modifier_needs_subframe_update(
    scene: &[Object],
    object_index: usize,
    modifier_type: i32,
    visited: &mut HashSet<usize>,
) -> bool {
    if !visited.insert(object_index) {
        return false;
    }
    let Some(object) = scene.get(object_index) else {
        return false;
    };
    if object_moves_in_time(scene, object_index, false) {
        return true;
    }
    for modifier in &object.modifiers {
        if modifier.modifier_type == modifier_type {
            if let Some(reference) = modifier.object_ref {
                if object_modifier_needs_subframe_update(scene, reference, modifier_type, visited)
                {
                    return true;
                }
            }
        }
    }
    for constraint in &object.constraints {
        for target in constraint.targets.iter().flatten() {
            if object_modifier_needs_subframe_update(scene, *target, modifier_type, visited) {
                return true;
            }
        }
    }
    if let Some(parent) = object.parent {
        if !matches!(object.partype & PARTYPE_MASK, PARVERT1 | PARVERT3)
            && object_modifier_needs_subframe_update(scene, parent, modifier_type, visited)
        {
            return true;
        }
    }
    false
}

pub fn object_update_select_id(scene: &mut [Object]) {
    for (i, object) in scene.iter_mut().enumerate() {
        object.select_id = i as i32 + 1;
    }
}

pub fn object_to_mesh(object: &mut Object) -> bool {
    object.temp_mesh_present = object.evaluated_data_present;
    object.temp_mesh_present
}
pub fn object_to_mesh_clear(object: &mut Object) {
    object.temp_mesh_present = false;
}
pub fn object_to_curve(object: &mut Object) -> bool {
    object.temp_curve_present = object.evaluated_data_present;
    object.temp_curve_present
}
pub fn object_to_curve_clear(object: &mut Object) {
    object.temp_curve_present = false;
}

/// Session UIDs must be unique and non-zero; returns offending indices.
pub fn object_check_uids_unique(scene: &[Object]) -> Vec<usize> {
    let mut seen: HashMap<u64, usize> = HashMap::new();
    let mut offenders = Vec::new();
    for (i, object) in scene.iter().enumerate() {
        if object.session_uid == 0 || seen.insert(object.session_uid, i).is_some() {
            offenders.push(i);
        }
    }
    offenders
}

pub fn object_get_last_subsurf_modifier(object: &Object) -> Option<usize> {
    object
        .modifiers
        .iter()
        .rposition(|m| m.modifier_type == MODIFIER_TYPE_SUBSURF)
}

pub fn object_replace_data_on_shallow_copy(object: &mut Object, new_data: Option<ObjectData>) {
    object.data = new_data;
    object.bounds_eval = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn euler_round_trip_all_orders() {
        for rotmode in [ROT_MODE_XYZ, ROT_MODE_XZY, ROT_MODE_YXZ, ROT_MODE_YZX, ROT_MODE_ZXY, ROT_MODE_ZYX] {
            let euler = [0.3, -0.5, 1.1];
            let quat = euler_to_quat(euler, rotmode);
            let back = quat_to_euler(quat, rotmode);
            let quat_back = euler_to_quat(back, rotmode);
            let dot: f32 = quat.iter().zip(&quat_back).map(|(a, b)| a * b).sum();
            assert!(dot.abs() > 0.99999, "rotmode {rotmode}: {euler:?} -> {back:?}");
        }
    }

    #[test]
    fn local_matrix_and_apply_round_trip() {
        let mut object = Object::new("Ob", OB_MESH);
        object.loc = [1.0, 2.0, 3.0];
        object.rot = [0.1, 0.2, 0.3];
        object.scale = [2.0, 3.0, 4.0];
        object.dloc = [0.5, 0.0, 0.0];
        let mat = object_to_mat4(&object);
        let mut copy = Object::new("Copy", OB_MESH);
        copy.dloc = object.dloc;
        object_apply_mat4(&mut copy, &mat, false, None);
        for i in 0..3 {
            assert!(approx(copy.loc[i], object.loc[i]), "loc {i}");
            assert!(approx(copy.scale[i], object.scale[i]), "scale {i}");
        }
        let mat_back = object_to_mat4(&copy);
        for col in 0..4 {
            for row in 0..4 {
                assert!(approx(mat[col][row], mat_back[col][row]));
            }
        }
    }

    #[test]
    fn delta_rotation_composes() {
        let mut object = Object::new("Ob", OB_EMPTY);
        object.rotmode = ROT_MODE_QUAT;
        object.quat = axis_angle_to_quat([0.0, 0.0, 1.0], 0.5);
        object.dquat = axis_angle_to_quat([0.0, 0.0, 1.0], 0.25);
        let mat = object_rot_to_mat3(&object, true);
        let expected = quat_to_mat3(axis_angle_to_quat([0.0, 0.0, 1.0], 0.75));
        for col in 0..3 {
            for row in 0..3 {
                assert!(approx(mat[col][row], expected[col][row]));
            }
        }
        // mat3_to_rot removes the delta again.
        object_mat3_to_rot(&mut object, &mat, false);
        let angle = quat_to_axis_angle(object.quat).1;
        assert!(approx(angle, 0.5));
    }

    #[test]
    fn parenting_and_parent_inverse_preserve_world() {
        let mut parent = Object::new("Parent", OB_EMPTY);
        parent.loc = [5.0, 0.0, 0.0];
        parent.scale = [2.0, 1.0, 1.0];
        parent.object_to_world = object_to_mat4(&parent);
        let mut child = Object::new("Child", OB_MESH);
        child.loc = [1.0, 1.0, 0.0];
        let effect = ParentEffect::default();
        object_where_is_calc(&mut child, Some((&parent, &effect)), None);
        assert!(approx(child.object_to_world[3][0], 7.0));
        assert!(approx(child.object_to_world[3][1], 1.0));
        let world_before = child.object_to_world;
        object_apply_parent_inverse(&mut child, &parent, &effect);
        object_where_is_calc(&mut child, Some((&parent, &effect)), None);
        for col in 0..4 {
            for row in 0..4 {
                assert!(
                    (child.object_to_world[col][row] - world_before[col][row]).abs() < 1e-4,
                    "col {col} row {row}"
                );
            }
        }
    }

    #[test]
    fn vertex_parenting() {
        let mut parent = Object::new("Parent", OB_MESH);
        parent.data = Some(ObjectData::new("Mesh", *b"ME"));
        parent.data.as_mut().unwrap().positions =
            vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
        parent.object_to_world = MAT4_IDENTITY;
        let mut child = Object::new("Child", OB_EMPTY);
        child.partype = PARVERT3;
        child.par1 = 0;
        child.par2 = 1;
        child.par3 = 2;
        let mat = object_get_parent_matrix(&child, &parent, &ParentEffect::default());
        assert!(approx(mat[3][0], 2.0 / 3.0));
        assert!(approx(mat[3][1], 2.0 / 3.0));
        child.partype = PARVERT1;
        child.par1 = 1;
        let mat = object_get_parent_matrix(&child, &parent, &ParentEffect::default());
        assert_eq!(mat[3], [2.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn visibility_and_mode_queries() {
        let mut object = Object::new("Ob", OB_MESH);
        assert_eq!(object_visibility(&object, DAG_EVAL_VIEWPORT), 0);
        object.base_flag = BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
        object.transflag = OB_DUPLIVERTS;
        object.duplicator_visibility_flag = OB_DUPLI_FLAG_RENDER;
        assert_eq!(
            object_visibility(&object, DAG_EVAL_VIEWPORT),
            OB_VISIBLE_INSTANCES
        );
        assert_eq!(
            object_visibility(&object, DAG_EVAL_RENDER),
            OB_VISIBLE_SELF | OB_VISIBLE_INSTANCES
        );
        object.mode = OB_MODE_WEIGHT_PAINT;
        assert!(object_is_mode_compat(&object, OB_MODE_WEIGHT_PAINT));
        assert!(!object_has_mode_data(&object, OB_MODE_WEIGHT_PAINT));
        object.sculpt_session_mode = Some(OB_MODE_WEIGHT_PAINT);
        assert!(object_has_mode_data(&object, OB_MODE_WEIGHT_PAINT));
    }

    #[test]
    fn modifier_support_rules() {
        let empty = Object::new("Empty", OB_EMPTY);
        let info = ModifierTypeInfo::default();
        assert!(object_support_modifier_type_check(&empty, MODIFIER_TYPE_NODES, &info));
        assert!(!object_support_modifier_type_check(&empty, MODIFIER_TYPE_MIRROR, &info));
        let mesh = Object::new("Mesh", OB_MESH);
        let mesh_info = ModifierTypeInfo {
            flags: MODIFIER_TYPE_FLAG_ACCEPTS_MESH,
            ..Default::default()
        };
        assert!(object_support_modifier_type_check(&mesh, MODIFIER_TYPE_MIRROR, &mesh_info));
        assert!(!object_modifier_type_copy_check(MODIFIER_TYPE_HOOK));
        let mut destination = Object::new("Dst", OB_MESH);
        let hook = Modifier::new(MODIFIER_TYPE_HOOK, "Hook");
        assert!(!object_copy_modifier(&mut destination, &hook, &mesh_info, false));
        assert!(object_copy_modifier(&mut destination, &hook, &mesh_info, true));
    }

    #[test]
    fn dimensions_and_minmax() {
        let mut object = Object::new("Ob", OB_MESH);
        let mut data = ObjectData::new("Mesh", *b"ME");
        data.bounds = Some(([0.0, 0.0, 0.0], [2.0, 1.0, 1.0]));
        object.data = Some(data);
        object.scale = [1.0, 1.0, 1.0];
        object.object_to_world = object_to_mat4(&object);
        assert_eq!(object_dimensions_get(&object), [2.0, 1.0, 1.0]);
        object_dimensions_set(&mut object, [4.0, 1.0, 1.0], 0);
        assert!(approx(object.scale[0], 2.0));
        // Masked axis is skipped.
        object_dimensions_set(&mut object, [10.0, 5.0, 1.0], 1);
        assert!(approx(object.scale[0], 2.0));
        assert!(approx(object.scale[1], 5.0));
    }

    #[test]
    fn shape_keys_and_ptcache() {
        let mut object = Object::new("Ob", OB_MESH);
        object.data = Some(ObjectData::new("Mesh", *b"ME"));
        assert_eq!(object_shapekey_insert(&mut object, "Basis", false, None, vec![0.0; 3]), Some(0));
        assert_eq!(
            object_shapekey_insert(&mut object, "Key1", false, None, vec![1.0; 3]),
            Some(1)
        );
        assert!(object_shapekey_remove(&mut object, 0));
        assert_eq!(object.data.as_ref().unwrap().shape_keys.as_ref().unwrap().blocks.len(), 1);
        assert!(object_shapekey_free(&mut object));
        assert_eq!(object_insert_ptcache(&mut object), 0);
        assert_eq!(object_insert_ptcache(&mut object), 1);
        object_delete_ptcache(&mut object, 0);
        assert_eq!(object_insert_ptcache(&mut object), 0);
    }

    #[test]
    fn protected_channels_and_backup() {
        let mut object = Object::new("Ob", OB_EMPTY);
        object.protectflag = OB_LOCK_LOCX | OB_LOCK_ROTW | OB_LOCK_ROT4D;
        object.loc = [1.0, 2.0, 3.0];
        object_protected_location_set(&mut object, [9.0, 8.0, 7.0]);
        assert_eq!(object.loc, [1.0, 8.0, 7.0]);
        let backup = object_tfm_backup(&object);
        object.loc = [0.0; 3];
        object_tfm_restore(&mut object, &backup);
        assert_eq!(object.loc, [1.0, 8.0, 7.0]);
    }

    #[test]
    fn relational_superset_and_loops() {
        let mut grandparent = Object::new("GP", OB_EMPTY);
        grandparent.session_uid = 1;
        let mut parent = Object::new("P", OB_EMPTY);
        parent.parent = Some(0);
        parent.session_uid = 2;
        let mut child = Object::new("C", OB_MESH);
        child.parent = Some(1);
        child.session_uid = 3;
        let scene = vec![grandparent, parent, child];
        assert!(object_is_child_recursive(&scene, 0, 2));
        assert!(object_parent_loop_check(&scene, Some(2), 0));
        let superset = object_relational_superset(
            &scene,
            &[2],
            OB_REL_PARENT_RECURSIVE | OB_REL_CHILDREN_RECURSIVE,
        );
        assert_eq!(superset.len(), 3);
        assert!(object_check_uids_unique(&scene).is_empty());
    }

    #[test]
    fn add_and_duplicate() {
        let mut scene = Vec::new();
        let index = object_add(&mut scene, OB_CAMERA, None);
        assert_eq!(scene[index].name, "Camera");
        assert_eq!(scene[index].track_axis, OB_NEGZ);
        assert_eq!(object_obdata_to_type(scene[index].data.as_ref().unwrap()), i32::from(OB_CAMERA));
        let copy = object_duplicate(&scene[index], USER_DUP_CAMERA | USER_DUP_MAT);
        assert_eq!(copy.object_type, OB_CAMERA);
        let empty = object_add_only_object(OB_EMPTY, None);
        assert!(empty.data.is_none());
    }

    #[test]
    fn empty_image_bounds_and_visibility() {
        let mut object = Object::new("Empty", OB_EMPTY);
        object.empty_drawsize = 2.0;
        object_empty_draw_type_set(&mut object, OB_EMPTY_IMAGE);
        assert!(object.has_image_user);
        object.image_offset = [-0.5, -0.5];
        let (min, max) = object_minmax_empty_drawtype(&object).unwrap();
        assert_eq!(min, [-1.0, -1.0, 0.0]);
        assert_eq!(max, [1.0, 1.0, 0.0]);
        object.empty_image_visibility_flag = OB_EMPTY_IMAGE_HIDE_BACK;
        assert!(!object_empty_image_data_is_visible(&object, false, [0.0, 0.0, -1.0]));
        assert!(object_empty_image_data_is_visible(&object, false, [0.0, 0.0, 1.0]));
    }
}

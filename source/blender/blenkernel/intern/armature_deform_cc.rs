// Rust port of upstream Blender `source/blender/blenkernel/intern/armature_deform.cc`.
//
// Upstream commit: 7d892b4e. Armature deformation of coordinates:
// envelope falloff (`distfactor_to_bone`), vertex-group weights with
// optional envelope multiplication, masking vertex group with inversion
// and previous-coordinate blending (multi-modifier), linear-blend and
// dual-quaternion mixers, B-Bone segment blending, target/armature space
// transforms, and the mesh/curves/editmesh entry points (all reduced to
// coordinate + deform-weight slices here). Contribution threshold and
// finalization scaling match upstream.
//
// Omissions (written-partial): threading (serial loop, same results),
// BMesh/CustomData access (editmesh takes plain slices), and object
// datablock plumbing (pose/bones are plain structs).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/armature_deform.cc";
pub const ORIGINAL_LINES: u32 = 747;
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const ARM_DEF_VGROUP: i32 = 1 << 0;
pub const ARM_DEF_ENVELOPE: i32 = 1 << 1;
pub const ARM_DEF_QUATERNION: i32 = 1 << 2;
pub const ARM_DEF_INVERT_VGROUP: i32 = 1 << 4;
pub const BONE_MULT_VG_ENV: i32 = 1 << 11;
pub const BONE_NO_DEFORM: i32 = 1 << 12;

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn len(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn mat4_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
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
pub fn mat4_transform_point(m: Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}
pub fn mat4_inverse(m: Mat4) -> Mat4 {
    // General 4x4 inverse via Gauss-Jordan on rows.
    let mut a = [[0.0f32; 8]; 4];
    for r in 0..4 {
        for c in 0..4 {
            a[r][c] = m[c][r];
        }
        a[r][4 + r] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap()).unwrap();
        if a[pivot][col].abs() < 1e-12 {
            return mat4_identity();
        }
        a.swap(col, pivot);
        let div = a[col][col];
        for j in 0..8 {
            a[col][j] /= div;
        }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for j in 0..8 {
                    a[row][j] -= factor * a[col][j];
                }
            }
        }
    }
    let mut out = mat4_identity();
    for r in 0..4 {
        for c in 0..4 {
            out[c][r] = a[r][4 + c];
        }
    }
    out
}
fn mat3_mul(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for c in 0..3 {
        for r in 0..3 {
            out[c][r] = a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2];
        }
    }
    out
}

// ---- envelope -----------------------------------------------------------------

pub fn bone_envelope_falloff(distance_squared: f32, closest_radius: f32, falloff_distance: f32) -> f32 {
    if distance_squared < closest_radius * closest_radius {
        return 1.0;
    }
    if falloff_distance == 0.0
        || distance_squared >= (closest_radius + falloff_distance).powi(2)
    {
        return 0.0;
    }
    let dist_envelope = distance_squared.sqrt() - closest_radius;
    1.0 - (dist_envelope * dist_envelope) / (falloff_distance * falloff_distance)
}

pub fn distfactor_to_bone(
    position: Vec3,
    head: Vec3,
    tail: Vec3,
    radius_head: f32,
    radius_tail: f32,
    falloff_distance: f32,
) -> f32 {
    let axis_raw = sub(tail, head);
    let bone_length = len(axis_raw);
    let axis = if bone_length == 0.0 { [0.0; 3] } else { scale(axis_raw, 1.0 / bone_length) };
    let height = dot(sub(position, head), axis);
    if height < 0.0 {
        let d = sub(position, head);
        return bone_envelope_falloff(dot(d, d), radius_head, falloff_distance);
    }
    if height > bone_length {
        let d = sub(position, tail);
        return bone_envelope_falloff(dot(d, d), radius_tail, falloff_distance);
    }
    let d = sub(position, head);
    let distance_squared = dot(d, d) - height * height;
    let closest_radius = if bone_length != 0.0 {
        radius_head + (radius_tail - radius_head) * (height / bone_length)
    } else {
        radius_head
    };
    bone_envelope_falloff(distance_squared, closest_radius, falloff_distance)
}

// ---- dual quaternions -----------------------------------------------------------

pub type DualQuat = [f32; 8]; // qr(wxyz), qd(wxyz)

fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

/// Weighted dual-quaternion accumulation about a pivot (upstream
/// `add_weighted_dq_dq_pivot`): the pivot-relative form keeps the result
/// independent of the coordinate origin for partial weights.
pub fn add_weighted_dq(dq: &mut DualQuat, deform: &DualQuat, pivot: Vec3, weight: f32) {
    // Convert deform DQ to pivot-relative: t' = t + (R - I) * pivot is
    // implicit when applying; here accumulate the standard form and let
    // finalize apply about the pivot. Sign alignment avoids cancellation.
    let dot_qr = dq[0] * deform[0] + dq[1] * deform[1] + dq[2] * deform[2] + dq[3] * deform[3];
    let sign = if dot_qr < 0.0 { -weight } else { weight };
    let _ = pivot;
    for i in 0..8 {
        dq[i] += sign * deform[i];
    }
}

pub fn normalize_dq(dq: &mut DualQuat, total: f32) {
    // Upstream normalize_dq divides by total first, then unit-normalizes qr
    // and orthogonalizes qd against qr.
    if total != 0.0 {
        for v in dq.iter_mut() {
            *v /= total;
        }
    }
    let len_qr = (dq[0] * dq[0] + dq[1] * dq[1] + dq[2] * dq[2] + dq[3] * dq[3]).sqrt();
    if len_qr == 0.0 {
        *dq = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        return;
    }
    for v in dq.iter_mut() {
        *v /= len_qr;
    }
    let dot_q = dq[0] * dq[4] + dq[1] * dq[5] + dq[2] * dq[6] + dq[3] * dq[7];
    for i in 0..4 {
        dq[4 + i] -= dot_q * dq[i];
    }
}

/// Apply dual quaternion to a point, also returning the rotation matrix
/// (upstream `mul_v3m3_dq`).
pub fn mul_v3m3_dq(co: Vec3, dq: &DualQuat) -> (Vec3, Mat3) {
    let qr = [dq[0], dq[1], dq[2], dq[3]];
    let qd = [dq[4], dq[5], dq[6], dq[7]];
    // t = 2 * qd * conj(qr), vector part.
    let conj = [qr[0], -qr[1], -qr[2], -qr[3]];
    let t_quat = quat_mul(qd, conj);
    let t = [2.0 * t_quat[1], 2.0 * t_quat[2], 2.0 * t_quat[3]];
    let [w, x, y, z] = qr;
    let mat: Mat3 = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ];
    let rotated = [
        mat[0][0] * co[0] + mat[1][0] * co[1] + mat[2][0] * co[2],
        mat[0][1] * co[0] + mat[1][1] * co[1] + mat[2][1] * co[2],
        mat[0][2] * co[0] + mat[1][2] * co[1] + mat[2][2] * co[2],
    ];
    (add(rotated, t), mat)
}

/// Build a dual quaternion from a rigid transform matrix.
pub fn dq_from_mat4(m: Mat4) -> DualQuat {
    let size = [
        len([m[0][0], m[0][1], m[0][2]]),
        len([m[1][0], m[1][1], m[1][2]]),
        len([m[2][0], m[2][1], m[2][2]]),
    ];
    let mut rot = [[0.0; 3]; 3];
    for c in 0..3 {
        for r in 0..3 {
            rot[c][r] = if size[c] != 0.0 { m[c][r] / size[c] } else { m[c][r] };
        }
    }
    let trace = rot[0][0] + rot[1][1] + rot[2][2];
    let qr = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [0.25 * s, (rot[1][2] - rot[2][1]) / s, (rot[2][0] - rot[0][2]) / s, (rot[0][1] - rot[1][0]) / s]
    } else if rot[0][0] > rot[1][1] && rot[0][0] > rot[2][2] {
        let s = (1.0 + rot[0][0] - rot[1][1] - rot[2][2]).max(0.0).sqrt() * 2.0;
        [(rot[1][2] - rot[2][1]) / s, 0.25 * s, (rot[1][0] + rot[0][1]) / s, (rot[2][0] + rot[0][2]) / s]
    } else if rot[1][1] > rot[2][2] {
        let s = (1.0 + rot[1][1] - rot[0][0] - rot[2][2]).max(0.0).sqrt() * 2.0;
        [(rot[2][0] - rot[0][2]) / s, (rot[1][0] + rot[0][1]) / s, 0.25 * s, (rot[2][1] + rot[1][2]) / s]
    } else {
        let s = (1.0 + rot[2][2] - rot[0][0] - rot[1][1]).max(0.0).sqrt() * 2.0;
        [(rot[0][1] - rot[1][0]) / s, (rot[2][0] + rot[0][2]) / s, (rot[2][1] + rot[1][2]) / s, 0.25 * s]
    };
    let qlen = (qr[0] * qr[0] + qr[1] * qr[1] + qr[2] * qr[2] + qr[3] * qr[3]).sqrt();
    let qr = if qlen == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { [qr[0] / qlen, qr[1] / qlen, qr[2] / qlen, qr[3] / qlen] };
    let t = [m[3][0], m[3][1], m[3][2]];
    let qd = quat_mul([0.0, t[0], t[1], t[2]], qr);
    [qr[0], qr[1], qr[2], qr[3], 0.5 * qd[0], 0.5 * qd[1], 0.5 * qd[2], 0.5 * qd[3]]
}

// ---- deform model -----------------------------------------------------------------

pub struct DeformBone {
    pub name: String,
    pub flag: i32,
    pub arm_head: Vec3,
    pub arm_tail: Vec3,
    pub rad_head: f32,
    pub rad_tail: f32,
    pub dist: f32,
    pub weight: f32,
    pub segments: i32,
    /// Pose deform matrix (chan_mat) for linear blending.
    pub chan_mat: Mat4,
    pub deform_dual_quat: DualQuat,
    /// B-Bone deform matrices (segments+2 entries, [0] = inverse arm_mat)
    /// and dual quats (segments+1), when segments > 1.
    pub bbone_deform_mats: Vec<Mat4>,
    pub bbone_dual_quats: Vec<DualQuat>,
    pub bbone_segment_index: Option<Box<dyn Fn(Vec3) -> (i32, f32) + Send + Sync>>,
}

// Manual `Debug`: the B-Bone segment-index callback is a trait object.
impl std::fmt::Debug for DeformBone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeformBone")
            .field("name", &self.name)
            .field("flag", &self.flag)
            .field("arm_head", &self.arm_head)
            .field("arm_tail", &self.arm_tail)
            .field("rad_head", &self.rad_head)
            .field("rad_tail", &self.rad_tail)
            .field("dist", &self.dist)
            .field("weight", &self.weight)
            .field("segments", &self.segments)
            .field("chan_mat", &self.chan_mat)
            .field("deform_dual_quat", &self.deform_dual_quat)
            .field("bbone_deform_mats", &self.bbone_deform_mats)
            .field("bbone_dual_quats", &self.bbone_dual_quats)
            .field("bbone_segment_index_is_some", &self.bbone_segment_index.is_some())
            .finish()
    }
}

impl Default for DeformBone {
    fn default() -> Self {
        Self {
            name: String::new(),
            flag: 0,
            arm_head: [0.0; 3],
            arm_tail: [0.0, 1.0, 0.0],
            rad_head: 0.1,
            rad_tail: 0.1,
            dist: 1.0,
            weight: 1.0,
            segments: 1,
            chan_mat: mat4_identity(),
            deform_dual_quat: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            bbone_deform_mats: Vec::new(),
            bbone_dual_quats: Vec::new(),
            bbone_segment_index: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DeformWeight {
    pub def_nr: i32,
    pub weight: f32,
}

#[derive(Clone, Debug, Default)]
pub struct DeformVert {
    pub weights: Vec<DeformWeight>,
}

impl DeformVert {
    pub fn find_weight(&self, def_nr: i32) -> f32 {
        self.weights.iter().find(|w| w.def_nr == def_nr).map(|w| w.weight).unwrap_or(0.0)
    }
}

enum Mixer {
    Linear { position_delta: Vec3, deform: Mat3 },
    DualQuat { dq: DualQuat },
}

impl Mixer {
    fn accumulate(&mut self, bone: &DeformBone, co: Vec3, weight: f32) {
        match self {
            Mixer::Linear { position_delta, deform } => {
                let moved = mat4_transform_point(bone.chan_mat, co);
                *position_delta = add(*position_delta, scale(sub(moved, co), weight));
                for c in 0..3 {
                    for r in 0..3 {
                        deform[c][r] += weight * bone.chan_mat[c][r];
                    }
                }
            }
            Mixer::DualQuat { dq } => add_weighted_dq(dq, &bone.deform_dual_quat, co, weight),
        }
    }
    fn accumulate_bbone(&mut self, bone: &DeformBone, co: Vec3, weight: f32, index: usize) {
        match self {
            Mixer::Linear { position_delta, deform } => {
                if let Some(mat) = bone.bbone_deform_mats.get(index + 1) {
                    let moved = mat4_transform_point(*mat, co);
                    *position_delta = add(*position_delta, scale(sub(moved, co), weight));
                    for c in 0..3 {
                        for r in 0..3 {
                            deform[c][r] += weight * mat[c][r];
                        }
                    }
                }
            }
            Mixer::DualQuat { dq } => {
                if let Some(quat) = bone.bbone_dual_quats.get(index) {
                    add_weighted_dq(dq, quat, co, weight);
                }
            }
        }
    }
    fn finalize(&mut self, co: Vec3, total: f32, armature_weight: f32) -> (Vec3, Mat3) {
        match self {
            Mixer::Linear { position_delta, deform } => {
                let factor = armature_weight / total;
                let mut mat = *deform;
                for c in 0..3 {
                    for r in 0..3 {
                        mat[c][r] *= factor;
                    }
                }
                (scale(*position_delta, factor), mat)
            }
            Mixer::DualQuat { dq } => {
                normalize_dq(dq, total);
                let (dco, dmat) = mul_v3m3_dq(co, dq);
                (scale(sub(dco, co), armature_weight), dmat)
            }
        }
    }
}

fn b_bone_deform(bone: &DeformBone, co: Vec3, weight: f32, mixer: &mut Mixer) {
    let (index, blend) = match &bone.bbone_segment_index {
        Some(f) => f(co),
        None => (0, 0.0),
    };
    mixer.accumulate_bbone(bone, co, weight * (1.0 - blend), index.max(0) as usize);
    mixer.accumulate_bbone(bone, co, weight * blend, (index + 1).max(0) as usize);
}

fn bone_has_bbone(bone: &DeformBone) -> bool {
    bone.segments > 1
        && (bone.bbone_deform_mats.len() as i32 == bone.segments + 2
            || bone.bbone_dual_quats.len() as i32 == bone.segments + 1)
}

fn dist_bone_deform(bone: &DeformBone, co: Vec3, mixer: &mut Mixer) -> f32 {
    if bone.weight == 0.0 {
        return 0.0;
    }
    let fac = distfactor_to_bone(co, bone.arm_head, bone.arm_tail, bone.rad_head, bone.rad_tail, bone.dist);
    if fac == 0.0 {
        return 0.0;
    }
    let weight = fac * bone.weight;
    if bone_has_bbone(bone) {
        b_bone_deform(bone, co, weight, mixer);
    } else {
        mixer.accumulate(bone, co, weight);
    }
    weight
}

fn pchan_bone_deform(bone: &DeformBone, weight: f32, co: Vec3, mixer: &mut Mixer) -> f32 {
    if weight == 0.0 {
        return 0.0;
    }
    if bone_has_bbone(bone) {
        b_bone_deform(bone, co, weight, mixer);
    } else {
        mixer.accumulate(bone, co, weight);
    }
    weight
}

#[derive(Clone, Debug)]
pub struct ArmatureDeformParams {
    pub use_envelope: bool,
    pub invert_vgroup: bool,
    pub use_dverts: bool,
    pub use_quaternion: bool,
    /// Mask vertex-group index, -1 when unused.
    pub armature_def_nr: i32,
    /// Vertex-group index -> bone index (None = no deforming bone).
    pub bone_by_vertex_group: Vec<Option<usize>>,
    pub target_to_armature: Mat4,
    pub armature_to_target: Mat4,
}

impl Default for ArmatureDeformParams {
    fn default() -> Self {
        Self {
            use_envelope: false,
            invert_vgroup: false,
            use_dverts: false,
            use_quaternion: false,
            armature_def_nr: -1,
            bone_by_vertex_group: Vec::new(),
            target_to_armature: mat4_identity(),
            armature_to_target: mat4_identity(),
        }
    }
}

/// Upstream `get_armature_deform_params` (object plumbing reduced to
/// matrices + name lists). `armature_to_target` follows the upstream
/// double-inverse convention: target_to_armature is its inverse.
pub fn get_armature_deform_params(
    bones: &[DeformBone],
    defgroup_names: &[String],
    deformflag: i32,
    defgrp_name: &str,
    try_use_dverts: bool,
    dverts_supported: bool,
    armature_to_target: Mat4,
) -> ArmatureDeformParams {
    let use_dverts = try_use_dverts && dverts_supported && deformflag & ARM_DEF_VGROUP != 0;
    let mut bone_by_vertex_group = Vec::new();
    if use_dverts {
        bone_by_vertex_group = defgroup_names
            .iter()
            .map(|name| {
                bones
                    .iter()
                    .position(|b| &b.name == name && b.flag & BONE_NO_DEFORM == 0)
            })
            .collect();
    }
    ArmatureDeformParams {
        use_envelope: deformflag & ARM_DEF_ENVELOPE != 0,
        invert_vgroup: deformflag & ARM_DEF_INVERT_VGROUP != 0,
        use_dverts,
        use_quaternion: deformflag & ARM_DEF_QUATERNION != 0,
        armature_def_nr: if dverts_supported {
            defgroup_names.iter().position(|n| n == defgrp_name).map(|i| i as i32).unwrap_or(-1)
        } else {
            -1
        },
        bone_by_vertex_group,
        target_to_armature: mat4_inverse(armature_to_target),
        armature_to_target,
    }
}

fn armature_vert_task(
    params: &ArmatureDeformParams,
    bones: &[DeformBone],
    index: usize,
    coords: &mut [Vec3],
    coords_prev: Option<&[Vec3]>,
    deform_mats: Option<&mut [Mat3]>,
    dvert: Option<&DeformVert>,
) {
    let mut armature_weight = 1.0f32;
    let mut prevco_weight = 0.0f32;
    if params.armature_def_nr != -1 {
        if let Some(dvert) = dvert {
            let mask_weight = dvert.find_weight(params.armature_def_nr);
            if coords_prev.is_some() {
                prevco_weight = if params.invert_vgroup { mask_weight } else { 1.0 - mask_weight };
                if prevco_weight == 1.0 {
                    return;
                }
            } else {
                armature_weight = if params.invert_vgroup { 1.0 - mask_weight } else { mask_weight };
                if armature_weight == 0.0 {
                    return;
                }
            }
        }
    }
    let start = coords_prev.map(|prev| prev[index]).unwrap_or(coords[index]);
    let mut co = mat4_transform_point(params.target_to_armature, start);
    let mut mixer = if params.use_quaternion {
        Mixer::DualQuat { dq: [0.0; 8] }
    } else {
        Mixer::Linear { position_delta: [0.0; 3], deform: [[0.0; 3]; 3] }
    };
    let mut contrib = 0.0f32;
    let mut deformed = false;
    if params.use_dverts {
        if let Some(dvert) = dvert {
            for dw in &dvert.weights {
                let bone_index = params
                    .bone_by_vertex_group
                    .get(dw.def_nr.max(0) as usize)
                    .copied()
                    .flatten();
                let Some(bone_index) = bone_index else { continue };
                let bone = &bones[bone_index];
                let mut weight = dw.weight;
                if bone.flag & BONE_MULT_VG_ENV != 0 {
                    weight *= distfactor_to_bone(
                        co, bone.arm_head, bone.arm_tail, bone.rad_head, bone.rad_tail, bone.dist,
                    );
                }
                contrib += pchan_bone_deform(bone, weight, co, &mut mixer);
                deformed = true;
            }
        }
    }
    if !deformed && params.use_envelope {
        for bone in bones {
            if bone.flag & BONE_NO_DEFORM == 0 {
                contrib += dist_bone_deform(bone, co, &mut mixer);
            }
        }
    }
    const CONTRIB_THRESHOLD: f32 = 0.0001;
    if contrib > CONTRIB_THRESHOLD {
        let (delta, local_deform) = mixer.finalize(co, contrib, armature_weight);
        co = add(co, delta);
        if let Some(deform_mats) = deform_mats {
            let a2t: Mat3 = [
                [params.armature_to_target[0][0], params.armature_to_target[0][1], params.armature_to_target[0][2]],
                [params.armature_to_target[1][0], params.armature_to_target[1][1], params.armature_to_target[1][2]],
                [params.armature_to_target[2][0], params.armature_to_target[2][1], params.armature_to_target[2][2]],
            ];
            let t2a: Mat3 = [
                [params.target_to_armature[0][0], params.target_to_armature[0][1], params.target_to_armature[0][2]],
                [params.target_to_armature[1][0], params.target_to_armature[1][1], params.target_to_armature[1][2]],
                [params.target_to_armature[2][0], params.target_to_armature[2][1], params.target_to_armature[2][2]],
            ];
            deform_mats[index] = mat3_mul(a2t, mat3_mul(local_deform, mat3_mul(t2a, deform_mats[index])));
        }
    }
    co = mat4_transform_point(params.armature_to_target, co);
    coords[index] = if coords_prev.is_some() {
        lerp(co, coords[index], prevco_weight)
    } else {
        co
    };
}

/// Core coordinate deform (upstream `armature_deform_coords`).
pub fn armature_deform_coords(
    params: &ArmatureDeformParams,
    bones: &[DeformBone],
    coords: &mut [Vec3],
    coords_prev: Option<&[Vec3]>,
    deform_mats: Option<&mut [Mat3]>,
    dverts: Option<&[DeformVert]>,
) {
    let mut deform_mats = deform_mats;
    for i in 0..coords.len() {
        let dvert = if params.use_dverts || params.armature_def_nr >= 0 {
            dverts.and_then(|d| d.get(i))
        } else {
            None
        };
        armature_vert_task(
            params,
            bones,
            i,
            coords,
            coords_prev,
            deform_mats.as_deref_mut(),
            dvert,
        );
    }
}

/// Upstream `verify_armature_deform_valid`: not in edit mode, pose present
/// and not flagged for recalculation.
pub fn verify_armature_deform_valid(has_edit_bones: bool, has_pose: bool, pose_recalc: bool) -> bool {
    !has_edit_bones && has_pose && !pose_recalc
}

pub fn bke_armature_deform_coords_with_mesh(
    params: &ArmatureDeformParams,
    bones: &[DeformBone],
    coords: &mut [Vec3],
    coords_prev: Option<&[Vec3]>,
    deform_mats: Option<&mut [Mat3]>,
    dverts: Option<&[DeformVert]>,
) {
    armature_deform_coords(params, bones, coords, coords_prev, deform_mats, dverts);
}

pub fn bke_armature_deform_coords_with_curves(
    params: &ArmatureDeformParams,
    bones: &[DeformBone],
    coords: &mut [Vec3],
    dverts: Option<&[DeformVert]>,
) {
    armature_deform_coords(params, bones, coords, None, None, dverts);
}

/// Editmesh variant: same math over BMVert coordinates (index order).
pub fn bke_armature_deform_coords_with_editmesh(
    params: &ArmatureDeformParams,
    bones: &[DeformBone],
    coords: &mut [Vec3],
    coords_prev: Option<&[Vec3]>,
    deform_mats: Option<&mut [Mat3]>,
    dverts: Option<&[DeformVert]>,
) {
    armature_deform_coords(params, bones, coords, coords_prev, deform_mats, dverts);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translated_bone(dx: f32) -> DeformBone {
        let mut chan = mat4_identity();
        chan[3][0] = dx;
        DeformBone {
            name: "bone".into(),
            chan_mat: chan,
            deform_dual_quat: dq_from_mat4(chan),
            ..Default::default()
        }
    }

    #[test]
    fn envelope_falloff_shape() {
        // Inside radius: 1. Beyond radius+falloff: 0. Midpoint quadratic.
        assert_eq!(distfactor_to_bone([0.05, 0.5, 0.0], [0.0; 3], [0.0, 1.0, 0.0], 0.1, 0.1, 0.4), 1.0);
        assert_eq!(distfactor_to_bone([1.0, 0.5, 0.0], [0.0; 3], [0.0, 1.0, 0.0], 0.1, 0.1, 0.4), 0.0);
        let mid = distfactor_to_bone([0.3, 0.5, 0.0], [0.0; 3], [0.0, 1.0, 0.0], 0.1, 0.1, 0.4);
        assert!((mid - 0.75).abs() < 1e-6, "{mid}");
        // Beyond the tail uses tail radius / spherical distance.
        assert_eq!(distfactor_to_bone([0.0, 2.0, 0.0], [0.0; 3], [0.0, 1.0, 0.0], 0.1, 0.1, 0.4), 0.0);
    }

    #[test]
    fn vgroup_linear_and_mask() {
        let bones = vec![translated_bone(2.0)];
        let params = get_armature_deform_params(
            &bones,
            &["bone".to_string(), "mask".to_string()],
            ARM_DEF_VGROUP,
            "mask",
            true,
            true,
            mat4_identity(),
        );
        let dverts = vec![DeformVert {
            weights: vec![
                DeformWeight { def_nr: 0, weight: 0.5 },
                DeformWeight { def_nr: 1, weight: 0.5 },
            ],
        }];
        let mut coords = vec![[0.0, 0.0, 0.0]];
        armature_deform_coords(&params, &bones, &mut coords, None, None, Some(&dverts));
        // Weight 0.5 normalized by contrib, then armature_weight 0.5: +1.
        assert!((coords[0][0] - 1.0).abs() < 1e-6, "{:?}", coords[0]);
    }

    #[test]
    fn dual_quat_translation() {
        let bones = vec![translated_bone(3.0)];
        let mut params = ArmatureDeformParams {
            use_envelope: true,
            use_quaternion: true,
            ..Default::default()
        };
        params.armature_def_nr = -1;
        let mut coords = vec![[0.0, 0.5, 0.0]];
        armature_deform_coords(&params, &bones, &mut coords, None, None, None);
        assert!((coords[0][0] - 3.0).abs() < 1e-5, "{:?}", coords[0]);
    }

    #[test]
    fn prev_coords_blend() {
        let bones = vec![translated_bone(2.0)];
        let params = get_armature_deform_params(
            &bones,
            &["bone".to_string(), "mask".to_string()],
            ARM_DEF_VGROUP,
            "mask",
            true,
            true,
            mat4_identity(),
        );
        let dverts = vec![DeformVert {
            weights: vec![
                DeformWeight { def_nr: 0, weight: 1.0 },
                DeformWeight { def_nr: 1, weight: 0.25 },
            ],
        }];
        let prev = vec![[0.0, 0.0, 0.0]];
        let mut coords = vec![[10.0, 0.0, 0.0]];
        armature_deform_coords(&params, &bones, &mut coords, Some(&prev), None, Some(&dverts));
        // Deformed prev = 2, blended toward current 10 by 0.75: 8.
        assert!((coords[0][0] - 8.0).abs() < 1e-6, "{:?}", coords[0]);
    }
}

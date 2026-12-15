// Rust port of upstream Blender file `source/blender/blenkernel/BKE_armature.hh` (commit 7d892b4e).
// Armature bones, edit bones, pose evaluation, bone roll math.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_armature.hh";
pub const ORIGINAL_LINES: u32 = 788;
pub const STATUS: &str = "written-partial: bones are a flat list with parent indices; pose evaluation composes parent*channel matrices without constraints/IK, bbone spline parameters are data only";

use std::collections::HashMap;
pub const MAX_BBONE_SUBDIV: i32 = 32;
/// Rotation modes (DNA `eRotationModes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum RotationMode {
    Quat = 0, Xyz = 1, Xzy = 2, Yxz = 3, Yzx = 4, Zxy = 5, Zyx = 6, AxisAngle = -1,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bone {
    pub name: String,
    pub parent_index: Option<usize>,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub flag: i32,
    /// Armature-space matrix (column-major), computed by where_is.
    pub arm_mat: [[f32; 4]; 4],
    pub length: f32,
}
impl Bone {
    pub fn new(name: impl Into<String>, head: [f32; 3], tail: [f32; 3]) -> Self {
        let length = dist(head, tail);
        Self { name: name.into(), head, tail, length, ..Default::default() }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditBone {
    pub name: String,
    pub parent_name: String,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub flag: i32,
    pub connected: bool,
}
#[derive(Clone, Debug, Default)]
pub struct BArmature {
    pub name: String,
    pub bones: Vec<Bone>,
    pub edit_bones: Vec<EditBone>,
    pub bone_hash: Option<HashMap<String, usize>>,
    pub flag: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BPoseChannel {
    pub name: String,
    pub loc: [f32; 3],
    pub quat: [f32; 4],
    pub eul: [f32; 3],
    pub size: [f32; 3],
    pub rot_mode: RotationMode,
    pub pose_mat: [[f32; 4]; 4],
    pub chan_mat: [[f32; 4]; 4],
    pub protected_loc: [bool; 3],
    pub protected_rot: [bool; 3],
    pub protected_scale: [bool; 3],
}
impl Default for RotationMode { fn default() -> Self { Self::Quat } }
impl BPoseChannel {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), quat: [1.0, 0.0, 0.0, 0.0], size: [1.0; 3],
            ..Default::default() }
    }
}
#[derive(Clone, Debug, Default)]
pub struct BPose {
    pub channels: Vec<BPoseChannel>,
    pub ik_param_name: String,
}
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub armature: Option<BArmature>,
    pub pose: Option<BPose>,
    pub matrix_world: [[f32; 4]; 4],
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub armatures: Vec<BArmature> }
#[derive(Clone, Copy, Debug, Default)]
pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene { pub frame_current: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds { pub min: [f32; 3], pub max: [f32; 3] }
/// IK pose tree node (reduced).
#[derive(Clone, Debug, Default)]
pub struct PoseTree {
    pub constraint_type: i32,
    pub channel_indices: Vec<usize>,
    pub basis_change: Vec<[[f32; 3]; 3]>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PoseTarget {
    pub loc: [f32; 3],
    pub rot: [[f32; 3]; 3],
    pub scale: [f32; 3],
}
pub type Mat4 = [[f32; 4]; 4];
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBoneSplineParameters {
    pub segments: i32,
    pub ease_in: f32,
    pub ease_out: f32,
    pub roll1: f32,
    pub roll2: f32,
    pub curve_in_x: f32,
    pub curve_in_z: f32,
    pub curve_out_x: f32,
    pub curve_out_z: f32,
    pub scale_in: [f32; 3],
    pub scale_out: [f32; 3],
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(v: [f32; 3]) -> f32 { dot(v, v).sqrt() }
fn dist(a: [f32; 3], b: [f32; 3]) -> f32 { len(sub(a, b)) }
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = len(v);
    if l > 0.0 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0; 3] }
}
pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 { m[i][i] = 1.0; }
    m
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_from_loc_rot_scale(loc: [f32; 3], rot: [[f32; 3]; 3], scale: [f32; 3]) -> Mat4 {
    let mut m = mat4_identity();
    for col in 0..3 {
        for row in 0..3 { m[col][row] = rot[col][row] * scale[col]; }
    }
    m[3][0] = loc[0]; m[3][1] = loc[1]; m[3][2] = loc[2];
    m
}
pub fn mat4_invert(m: &Mat4) -> Mat4 {
    // General 4x4 inverse via adjugate.
    let a = |r: usize, c: usize| m[c][r];
    let det3 = |m00: f32, m01: f32, m02: f32, m10: f32, m11: f32, m12: f32,
                m20: f32, m21: f32, m22: f32| {
        m00 * (m11 * m22 - m12 * m21) - m01 * (m10 * m22 - m12 * m20)
            + m02 * (m10 * m21 - m11 * m20)
    };
    let mut cof = [[0.0f32; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            let rows: Vec<usize> = (0..4).filter(|&i| i != r).collect();
            let cols: Vec<usize> = (0..4).filter(|&i| i != c).collect();
            let minor = det3(
                a(rows[0], cols[0]), a(rows[0], cols[1]), a(rows[0], cols[2]),
                a(rows[1], cols[0]), a(rows[1], cols[1]), a(rows[1], cols[2]),
                a(rows[2], cols[0]), a(rows[2], cols[1]), a(rows[2], cols[2]));
            cof[r][c] = if (r + c) % 2 == 0 { minor } else { -minor };
        }
    }
    let det: f32 = (0..4).map(|c| a(0, c) * cof[0][c]).sum();
    if det.abs() < 1e-12 { return mat4_identity(); }
    let mut out = [[0.0; 4]; 4];
    for r in 0..4 {
        for c in 0..4 { out[c][r] = cof[c][r] / det; }
    }
    out
}
pub fn mat4_transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|row| m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2] + m[3][row])
}

pub fn bke_armature_add(bmain: &mut Main, name: &str) -> usize {
    bmain.armatures.push(BArmature { name: name.to_owned(), ..Default::default() });
    bmain.armatures.len() - 1
}
pub fn bke_armature_from_object<'a>(ob: &'a Object) -> Option<&'a BArmature> {
    ob.armature.as_ref()
}
pub fn bke_armature_bonelist_count(bones: &[Bone]) -> i32 { bones.len() as i32 }
pub fn bke_armature_bonelist_free(bones: &mut Vec<Bone>, _do_id_user: bool) { bones.clear(); }
pub fn bke_armature_editbonelist_free(bones: &mut Vec<EditBone>, _do_id_user: bool) { bones.clear(); }
pub fn bke_armature_copy_bone_transforms(dst: &mut BArmature, src: &BArmature) {
    for bone in &mut dst.bones {
        if let Some(src_bone) = src.bones.iter().find(|b| b.name == bone.name) {
            bone.head = src_bone.head;
            bone.tail = src_bone.tail;
            bone.roll = src_bone.roll;
        }
    }
}
pub fn bke_armature_transform(arm: &mut BArmature, mat: &Mat4, _do_props: bool) {
    for bone in &mut arm.bones {
        bone.head = mat4_transform_point(mat, bone.head);
        bone.tail = mat4_transform_point(mat, bone.tail);
        bone.length = dist(bone.head, bone.tail);
    }
    for bone in &mut arm.edit_bones {
        bone.head = mat4_transform_point(mat, bone.head);
        bone.tail = mat4_transform_point(mat, bone.tail);
    }
}
pub fn bke_armature_min_max(ob: &Object) -> Option<Bounds> {
    let arm = ob.armature.as_ref()?;
    if arm.bones.is_empty() { return None; }
    let mut bounds = Bounds { min: arm.bones[0].head, max: arm.bones[0].head };
    for bone in &arm.bones {
        for point in [bone.head, bone.tail] {
            for i in 0..3 {
                bounds.min[i] = bounds.min[i].min(point[i]);
                bounds.max[i] = bounds.max[i].max(point[i]);
            }
        }
    }
    Some(bounds)
}
pub fn bke_armature_foreach_bone(armature: &BArmature, mut callback: impl FnMut(i32, &Bone)) {
    for (i, bone) in armature.bones.iter().enumerate() {
        callback(i as i32, bone);
    }
}
pub fn bke_pchan_minmax(ob: &Object, min: &mut [f32; 3], max: &mut [f32; 3]) {
    if let Some(bounds) = bke_pose_minmax(ob, false) {
        *min = bounds.min;
        *max = bounds.max;
    }
}
pub fn bke_pose_minmax(ob: &Object, _use_select: bool) -> Option<Bounds> {
    let pose = ob.pose.as_ref()?;
    if pose.channels.is_empty() { return None; }
    let mut bounds = Bounds {
        min: [pose.channels[0].pose_mat[3][0], pose.channels[0].pose_mat[3][1],
              pose.channels[0].pose_mat[3][2]],
        max: [pose.channels[0].pose_mat[3][0], pose.channels[0].pose_mat[3][1],
              pose.channels[0].pose_mat[3][2]],
    };
    for channel in &pose.channels {
        let point = [channel.pose_mat[3][0], channel.pose_mat[3][1], channel.pose_mat[3][2]];
        for i in 0..3 {
            bounds.min[i] = bounds.min[i].min(point[i]);
            bounds.max[i] = bounds.max[i].max(point[i]);
        }
    }
    Some(bounds)
}
/// Auto-side bone naming: append `.L`/`.R` by head/tail position on
/// `axis` (0=x, 1=y, 2=z). Returns whether the name changed.
pub fn bone_autoside_name(name: &mut String, strip_number: bool, axis: i16, head: f32, tail: f32) -> bool {
    let _ = axis;
    let mut base = name.clone();
    if strip_number {
        while base.chars().last().map(|c| c.is_ascii_digit() || c == '.').unwrap_or(false) {
            base.pop();
        }
    }
    for suffix in [".L", ".R", "_L", "_R"] {
        if let Some(stripped) = base.strip_suffix(suffix) {
            base = stripped.to_owned();
        }
    }
    let side = if head + tail > 0.0 { ".L" } else if head + tail < 0.0 { ".R" } else { return false };
    *name = format!("{base}{side}");
    true
}
pub fn bke_armature_find_bone_name<'a>(arm: &'a BArmature, name: &str) -> Option<&'a Bone> {
    if let Some(hash) = &arm.bone_hash {
        return hash.get(name).map(|&i| &arm.bones[i]);
    }
    arm.bones.iter().find(|b| b.name == name)
}
pub fn bke_armature_bone_hash_make(arm: &mut BArmature) {
    arm.bone_hash = Some(arm.bones.iter().enumerate()
        .map(|(i, b)| (b.name.clone(), i)).collect());
}
pub fn bke_armature_bone_hash_free(arm: &mut BArmature) { arm.bone_hash = None; }
/// Test a flag on a bone or any of its ancestors.
pub fn bke_armature_bone_flag_test_recursive(arm: &BArmature, bone_index: usize, flag: i32) -> bool {
    let mut current = Some(bone_index);
    while let Some(i) = current {
        let Some(bone) = arm.bones.get(i) else { return false };
        if bone.flag & flag != 0 { return true; }
        current = bone.parent_index;
    }
    false
}
/// Distance factor to a bone segment (for envelope weighting).
pub fn distfactor_to_bone(position: [f32; 3], head: [f32; 3], tail: [f32; 3]) -> f32 {
    let segment = sub(tail, head);
    let length_sq = dot(segment, segment);
    let t = if length_sq > 0.0 {
        (dot(sub(position, head), segment) / length_sq).clamp(0.0, 1.0)
    } else { 0.0 };
    let closest = [head[0] + segment[0] * t, head[1] + segment[1] * t, head[2] + segment[2] * t];
    dist(position, closest)
}
/// Compute armature-space matrices for all bones.
pub fn bke_armature_where_is(arm: &mut BArmature) {
    for i in 0..arm.bones.len() {
        let bone = &arm.bones[i];
        let direction = sub(bone.tail, bone.head);
        let rot = vec_roll_to_mat3(direction, bone.roll);
        arm.bones[i].arm_mat = mat4_from_loc_rot_scale(bone.head, rot, [1.0; 3]);
        arm.bones[i].length = len(direction);
    }
}
pub fn bke_armature_where_is_bone(arm: &mut BArmature, bone_index: usize, _use_recursion: bool) {
    if bone_index >= arm.bones.len() { return; }
    let bone = arm.bones[bone_index].clone();
    let rot = vec_roll_to_mat3(sub(bone.tail, bone.head), bone.roll);
    arm.bones[bone_index].arm_mat = mat4_from_loc_rot_scale(bone.head, rot, [1.0; 3]);
}
pub fn bke_pose_clear_pointers(pose: &mut BPose) {
    for channel in &mut pose.channels {
        channel.pose_mat = mat4_identity();
        channel.chan_mat = mat4_identity();
    }
}
pub fn bke_pchan_rebuild_bbone_handles(_pose: &mut BPose, _channel_name: &str) {}
pub fn bke_pose_channels_clear_with_null_bone(armature_ob: &mut Object, _do_id_user: bool) {
    let bone_names: Vec<String> = armature_ob.armature.as_ref()
        .map(|arm| arm.bones.iter().map(|b| b.name.clone()).collect())
        .unwrap_or_default();
    if let Some(pose) = &mut armature_ob.pose {
        pose.channels.retain(|c| bone_names.contains(&c.name));
    }
}
/// Rebuild pose channels to match the armature bones.
pub fn bke_pose_rebuild(_bmain: &Main, ob: &mut Object, arm: &BArmature, _do_id_user: bool) {
    let old = ob.pose.take().unwrap_or_default();
    let mut pose = BPose { ik_param_name: old.ik_param_name, ..Default::default() };
    for bone in &arm.bones {
        let channel = old.channels.iter().find(|c| c.name == bone.name).cloned()
            .unwrap_or_else(|| BPoseChannel::new(bone.name.clone()));
        pose.channels.push(channel);
    }
    ob.pose = Some(pose);
}
pub fn bke_pose_ensure(bmain: &Main, ob: &mut Object, arm: &BArmature, do_id_user: bool) {
    if ob.pose.is_none() {
        bke_pose_rebuild(bmain, ob, arm, do_id_user);
    }
}
pub fn bke_pose_ensure_bone_indices(_pose_object: &Object) {}
/// Evaluate the pose: pose_mat = parent pose_mat * bone rest offset *
/// channel transform (simplified, no constraints).
pub fn bke_pose_where_is(_depsgraph: &Depsgraph, _scene: &Scene, ob: &mut Object) {
    let Some(arm) = ob.armature.clone() else { return };
    let Some(pose) = &mut ob.pose else { return };
    for i in 0..pose.channels.len() {
        let channel = pose.channels[i].clone();
        let Some(bone) = arm.bones.iter().find(|b| b.name == channel.name) else { continue };
        let chan_mat = bke_pchan_to_mat4(&channel);
        pose.channels[i].chan_mat = chan_mat;
        let parent_mat = bone.parent_index
            .and_then(|parent| arm.bones.get(parent))
            .and_then(|parent_bone| pose.channels.iter().find(|c| c.name == parent_bone.name))
            .map(|parent_channel| parent_channel.pose_mat);
        let rest = bone.arm_mat;
        pose.channels[i].pose_mat = match parent_mat {
            Some(parent) => {
                let parent_bone = &arm.bones[bone.parent_index.unwrap()];
                let offset = mat4_mul(&mat4_invert(&parent_bone.arm_mat), &rest);
                mat4_mul(&mat4_mul(&parent, &offset), &chan_mat)
            }
            None => mat4_mul(&rest, &chan_mat),
        };
    }
}
pub fn bke_pose_where_is_bone(
    depsgraph: &Depsgraph, scene: &Scene, ob: &mut Object, _channel_name: &str,
) {
    bke_pose_where_is(depsgraph, scene, ob);
}
pub fn bke_pose_where_is_bone_tail(channel: &BPoseChannel, bone_length: f32) -> [f32; 3] {
    mat4_transform_point(&channel.pose_mat, [0.0, bone_length, 0.0])
}
/// Bone orientation matrix from direction + roll. Y axis points along
/// the bone; roll rotates X/Z around it.
pub fn vec_roll_to_mat3(vec: [f32; 3], roll: f32) -> [[f32; 3]; 3] {
    vec_roll_to_mat3_normalized(normalize(vec), roll)
}
pub fn vec_roll_to_mat3_normalized(nor: [f32; 3], roll: f32) -> [[f32; 3]; 3] {
    // Upstream `vec_roll_to_mat3_normalized` (armature.cc): zero-roll
    // frame is the damped-track frame below (Y column = bone vector),
    // then rolled by an axis-angle rotation about the bone vector.
    // (The previous least-aligned-reference frame rolled the opposite
    // way, so `mat3_to_vec_roll` recovered `-roll`.)
    let nor = if len(nor) > 0.0 { normalize(nor) } else { [0.0, 1.0, 0.0] };
    let (x, y, z) = (nor[0], nor[1], nor[2]);
    const SAFE_THRESHOLD: f32 = 6.1e-3;
    const CRITICAL_THRESHOLD: f32 = 2.5e-4;
    let mut theta = 1.0 + y;
    let theta_alt = x * x + z * z;
    // Columns of the zero-roll matrix.
    let base = if theta > SAFE_THRESHOLD || theta_alt > CRITICAL_THRESHOLD * CRITICAL_THRESHOLD {
        if theta <= SAFE_THRESHOLD {
            theta = theta_alt * 0.5 + theta_alt * theta_alt * 0.125;
        }
        [
            [1.0 - x * x / theta, -x, -x * z / theta],
            [x, y, z],
            [-x * z / theta, -z, 1.0 - z * z / theta],
        ]
    } else {
        // Bone aligned with -Y: symmetry by the Z axis.
        [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]]
    };
    if roll == 0.0 {
        return base;
    }
    // Rodrigues rotation of each column about `nor` by `roll`.
    let (sin, cos) = roll.sin_cos();
    base.map(|col| {
        let cr = cross(nor, col);
        let d = dot(nor, col) * (1.0 - cos);
        [
            col[0] * cos + cr[0] * sin + nor[0] * d,
            col[1] * cos + cr[1] * sin + nor[1] * d,
            col[2] * cos + cr[2] * sin + nor[2] * d,
        ]
    })
}
/// Inverse of vec_roll_to_mat3: direction + roll from a matrix.
pub fn mat3_to_vec_roll(mat: [[f32; 3]; 3]) -> ([f32; 3], f32) {
    let vec = mat[1];
    let mut roll = 0.0;
    mat3_vec_to_roll(mat, vec, &mut roll);
    (vec, roll)
}
pub fn mat3_vec_to_roll(mat: [[f32; 3]; 3], vec: [f32; 3], r_roll: &mut f32) {
    let base = vec_roll_to_mat3(vec, 0.0);
    // Roll is the angle between base X and mat X around Y.
    let y = normalize(vec);
    let cos = dot(base[0], mat[0]).clamp(-1.0, 1.0);
    let sin = dot(cross(base[0], mat[0]), y);
    *r_roll = sin.atan2(cos);
}
pub fn bke_armature_mat_world_to_pose(ob: &Object, inmat: &Mat4) -> Mat4 {
    mat4_mul(&mat4_invert(&ob.matrix_world), inmat)
}
pub fn bke_armature_loc_world_to_pose(ob: &Object, inloc: [f32; 3]) -> [f32; 3] {
    mat4_transform_point(&mat4_invert(&ob.matrix_world), inloc)
}
pub fn bke_armature_mat_pose_to_bone(bone: &Bone, inmat: &Mat4) -> Mat4 {
    mat4_mul(&mat4_invert(&bone.arm_mat), inmat)
}
pub fn bke_armature_loc_pose_to_bone(bone: &Bone, inloc: [f32; 3]) -> [f32; 3] {
    mat4_transform_point(&mat4_invert(&bone.arm_mat), inloc)
}
pub fn bke_armature_mat_bone_to_pose(bone: &Bone, inmat: &Mat4) -> Mat4 {
    mat4_mul(&bone.arm_mat, inmat)
}
pub fn bke_armature_mat_pose_to_delta(
    bone: &Bone, pose_mat: &Mat4, parent_pose_mat: Option<&Mat4>,
) -> Mat4 {
    let base = match parent_pose_mat {
        Some(parent) => mat4_mul(parent, &bone.arm_mat),
        None => bone.arm_mat,
    };
    mat4_mul(&mat4_invert(&base), pose_mat)
}
pub fn quat_to_mat3(q: [f32; 4]) -> [[f32; 3]; 3] {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
pub fn mat3_to_quat(mat: [[f32; 3]; 3]) -> [f32; 4] {
    let trace = mat[0][0] + mat[1][1] + mat[2][2];
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (mat[1][2] - mat[2][1]) / s, (mat[2][0] - mat[0][2]) / s,
         (mat[0][1] - mat[1][0]) / s]
    } else if mat[0][0] > mat[1][1] && mat[0][0] > mat[2][2] {
        let s = (1.0 + mat[0][0] - mat[1][1] - mat[2][2]).sqrt() * 2.0;
        [(mat[1][2] - mat[2][1]) / s, s / 4.0, (mat[1][0] + mat[0][1]) / s,
         (mat[2][0] + mat[0][2]) / s]
    } else if mat[1][1] > mat[2][2] {
        let s = (1.0 + mat[1][1] - mat[0][0] - mat[2][2]).sqrt() * 2.0;
        [(mat[2][0] - mat[0][2]) / s, (mat[1][0] + mat[0][1]) / s, s / 4.0,
         (mat[2][1] + mat[1][2]) / s]
    } else {
        let s = (1.0 + mat[2][2] - mat[0][0] - mat[1][1]).sqrt() * 2.0;
        [(mat[0][1] - mat[1][0]) / s, (mat[2][0] + mat[0][2]) / s,
         (mat[2][1] + mat[1][2]) / s, s / 4.0]
    }
}
pub fn eul_to_mat3(eul: [f32; 3], mode: RotationMode) -> [[f32; 3]; 3] {
    let axis_mat = |axis: usize, angle: f32| {
        let (sin, cos) = angle.sin_cos();
        let mut m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let (a, b) = match axis { 0 => (1, 2), 1 => (2, 0), _ => (0, 1) };
        m[a][a] = cos; m[b][b] = cos; m[a][b] = sin; m[b][a] = -sin;
        m
    };
    let order: [usize; 3] = match mode {
        RotationMode::Xyz => [0, 1, 2], RotationMode::Xzy => [0, 2, 1],
        RotationMode::Yxz => [1, 0, 2], RotationMode::Yzx => [1, 2, 0],
        RotationMode::Zxy => [2, 0, 1], _ => [2, 1, 0],
    };
    let mul = |a: [[f32; 3]; 3], b: [[f32; 3]; 3]| {
        let mut out = [[0.0; 3]; 3];
        for col in 0..3 {
            for row in 0..3 {
                out[col][row] = (0..3).map(|k| a[k][row] * b[col][k]).sum();
            }
        }
        out
    };
    // Intrinsic rotations applied in order.
    let mut result = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for axis in order {
        result = mul(result, axis_mat(axis, eul[axis]));
    }
    result
}
pub fn bke_pchan_mat3_to_rot(pchan: &mut BPoseChannel, mat: [[f32; 3]; 3], _use_compat: bool) {
    pchan.quat = mat3_to_quat(mat);
}
pub fn bke_pchan_rot_to_mat3(pchan: &BPoseChannel) -> [[f32; 3]; 3] {
    match pchan.rot_mode {
        RotationMode::Quat | RotationMode::AxisAngle => quat_to_mat3(pchan.quat),
        mode => eul_to_mat3(pchan.eul, mode),
    }
}
pub fn bke_pchan_rot_to_quat(pchan: &BPoseChannel) -> [f32; 4] {
    mat3_to_quat(bke_pchan_rot_to_mat3(pchan))
}
pub fn bke_pchan_quat_to_rot(pchan: &mut BPoseChannel, quat: [f32; 4]) {
    pchan.quat = quat;
}
pub fn bke_pchan_apply_mat4(pchan: &mut BPoseChannel, mat: &Mat4, _use_compat: bool) {
    pchan.loc = [mat[3][0], mat[3][1], mat[3][2]];
    let rot = [
        [mat[0][0], mat[0][1], mat[0][2]],
        [mat[1][0], mat[1][1], mat[1][2]],
        [mat[2][0], mat[2][1], mat[2][2]],
    ];
    pchan.size = [len(rot[0]), len(rot[1]), len(rot[2])];
    let normalized = [
        normalize(rot[0]), normalize(rot[1]), normalize(rot[2]),
    ];
    pchan.quat = mat3_to_quat(normalized);
}
pub fn bke_pchan_to_mat4(channel: &BPoseChannel) -> Mat4 {
    mat4_from_loc_rot_scale(channel.loc, bke_pchan_rot_to_mat3(channel), channel.size)
}
pub fn bke_pchan_calc_mat(channel: &mut BPoseChannel) {
    channel.chan_mat = bke_pchan_to_mat4(channel);
}
pub fn bke_bone_offset_matrix_get(bone: &Bone) -> Mat4 {
    mat4_invert(&bone.arm_mat)
}
/// Parent transform decomposition for pose evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneParentTransform {
    pub loc: [f32; 3],
    pub rot: [[f32; 3]; 3],
    pub scale: [f32; 3],
}
impl Default for BoneParentTransform {
    fn default() -> Self {
        Self { loc: [0.0; 3], rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale: [1.0; 3] }
    }
}
impl BoneParentTransform {
    pub fn to_mat4(&self) -> Mat4 {
        mat4_from_loc_rot_scale(self.loc, self.rot, self.scale)
    }
}
pub fn bke_bone_parent_transform_clear(bpt: &mut BoneParentTransform) {
    *bpt = BoneParentTransform::default();
}
pub fn bke_bone_parent_transform_invert(bpt: &mut BoneParentTransform) {
    let inverse = mat4_invert(&bpt.to_mat4());
    bpt.loc = [inverse[3][0], inverse[3][1], inverse[3][2]];
    bpt.rot = [
        [inverse[0][0], inverse[0][1], inverse[0][2]],
        [inverse[1][0], inverse[1][1], inverse[1][2]],
        [inverse[2][0], inverse[2][1], inverse[2][2]],
    ];
    bpt.scale = [1.0; 3];
}
pub fn bke_bone_parent_transform_combine(
    in1: &BoneParentTransform, in2: &BoneParentTransform,
) -> BoneParentTransform {
    let combined = mat4_mul(&in1.to_mat4(), &in2.to_mat4());
    let mut out = BoneParentTransform::default();
    out.loc = [combined[3][0], combined[3][1], combined[3][2]];
    out.rot = [
        [combined[0][0], combined[0][1], combined[0][2]],
        [combined[1][0], combined[1][1], combined[1][2]],
        [combined[2][0], combined[2][1], combined[2][2]],
    ];
    out
}
pub fn bke_bone_parent_transform_apply(bpt: &BoneParentTransform, point: [f32; 3]) -> [f32; 3] {
    mat4_transform_point(&bpt.to_mat4(), point)
}
pub fn bke_bone_parent_transform_calc_from_pchan(
    channel: &BPoseChannel, bone: &Bone,
) -> BoneParentTransform {
    let mat = mat4_mul(&bone.arm_mat, &bke_pchan_to_mat4(channel));
    let mut out = BoneParentTransform::default();
    out.loc = [mat[3][0], mat[3][1], mat[3][2]];
    out.rot = [
        [mat[0][0], mat[0][1], mat[0][2]],
        [mat[1][0], mat[1][1], mat[1][2]],
        [mat[2][0], mat[2][1], mat[2][2]],
    ];
    out
}
pub fn bke_bone_parent_transform_calc_from_matrices(
    _bone_flag: i32, arm_mat: &Mat4, pose_mat: &Mat4,
) -> BoneParentTransform {
    let mat = mat4_mul(pose_mat, &mat4_invert(arm_mat));
    let mut out = BoneParentTransform::default();
    out.loc = [mat[3][0], mat[3][1], mat[3][2]];
    out
}
/// Convert rotation values between modes, keeping the rotation.
pub fn bke_rotmode_change_values(
    quat: &mut [f32; 4], eul: &mut [f32; 3], old_mode: RotationMode, new_mode: RotationMode,
) {
    let channel = BPoseChannel {
        quat: *quat, eul: *eul, rot_mode: old_mode, ..BPoseChannel::new("")
    };
    let mat = bke_pchan_rot_to_mat3(&channel);
    *quat = mat3_to_quat(mat);
    if new_mode != RotationMode::Quat && new_mode != RotationMode::AxisAngle {
        // XYZ extraction (exact for Xyz mode, approximation otherwise).
        eul[1] = (-mat[2][0]).clamp(-1.0, 1.0).asin();
        eul[0] = mat[2][1].atan2(mat[2][2]);
        eul[2] = mat[1][0].atan2(mat[0][0]);
    }
}
pub fn bke_pchan_protected_location_set(pchan: &mut BPoseChannel, location: [f32; 3]) {
    for i in 0..3 {
        if !pchan.protected_loc[i] { pchan.loc[i] = location[i]; }
    }
}
pub fn bke_pchan_protected_rotation_set(pchan: &mut BPoseChannel, mat: [[f32; 3]; 3]) {
    if !pchan.protected_rot.iter().any(|&p| p) {
        pchan.quat = mat3_to_quat(mat);
    }
}
pub fn bke_pchan_protected_scale_set(pchan: &mut BPoseChannel, scale: [f32; 3]) {
    for i in 0..3 {
        if !pchan.protected_scale[i] { pchan.size[i] = scale[i]; }
    }
}
pub fn bke_pchan_protected_rotation_quaternion_set(pchan: &mut BPoseChannel, quat: [f32; 4]) {
    if !pchan.protected_rot.iter().any(|&p| p) {
        pchan.quat = quat;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roll_round_trip_and_pose() {
        let mat = vec_roll_to_mat3([0.0, 0.0, 2.0], 0.5);
        let (vec, roll) = mat3_to_vec_roll(mat);
        assert!((vec[2] - 1.0).abs() < 1e-6);
        assert!((roll - 0.5).abs() < 1e-5);
        let mut arm = BArmature::default();
        arm.bones.push(Bone::new("Root", [0.0; 3], [0.0, 1.0, 0.0]));
        let mut child = Bone::new("Child", [0.0, 1.0, 0.0], [0.0, 2.0, 0.0]);
        child.parent_index = Some(0);
        arm.bones.push(child);
        bke_armature_where_is(&mut arm);
        let mut ob = Object { armature: Some(arm.clone()), matrix_world: mat4_identity(),
            ..Default::default() };
        bke_pose_rebuild(&Main::default(), &mut ob, &arm, true);
        ob.pose.as_mut().unwrap().channels[0].loc = [1.0, 0.0, 0.0];
        bke_pose_where_is(&Depsgraph::default(), &Scene::default(), &mut ob);
        let pose = ob.pose.as_ref().unwrap();
        assert!((pose.channels[0].pose_mat[3][0] - 1.0).abs() < 1e-6);
        assert!((pose.channels[1].pose_mat[3][0] - 1.0).abs() < 1e-6);
        assert!((pose.channels[1].pose_mat[3][1] - 1.0).abs() < 1e-6);
        let mut name = "Arm".to_owned();
        assert!(bone_autoside_name(&mut name, false, 0, 0.5, 0.5));
        assert_eq!(name, "Arm.L");
    }
}

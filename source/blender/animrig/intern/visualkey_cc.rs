//! Rust equivalent of upstream `visualkey.cc`: visual keyframing support.
//! Stand-ins: object/pose-bone state is plain data; matrices are row-major
//! `[f32; 16]` with translation in elements 12..15 (Blender `mat[3]`).

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/visualkey.cc";
pub const ORIGINAL_LINES: u32 = 272;
pub const STATUS: &str = "written-partial: matrix-to-euler/quaternion/axis-angle uses local math stand-ins (XYZ euler order); RNA value fallback is caller data";

// Constraint types (DNA_constraint_types.h), verified against header.
pub const CONSTRAINT_TYPE_CHILDOF: i16 = 1;
pub const CONSTRAINT_TYPE_TRACKTO: i16 = 2;
pub const CONSTRAINT_TYPE_KINEMATIC: i16 = 3;
pub const CONSTRAINT_TYPE_FOLLOWPATH: i16 = 4;
pub const CONSTRAINT_TYPE_ROTLIMIT: i16 = 5;
pub const CONSTRAINT_TYPE_LOCLIMIT: i16 = 6;
pub const CONSTRAINT_TYPE_SIZELIMIT: i16 = 7;
pub const CONSTRAINT_TYPE_ROTLIKE: i16 = 8;
pub const CONSTRAINT_TYPE_LOCLIKE: i16 = 9;
pub const CONSTRAINT_TYPE_SIZELIKE: i16 = 10;
pub const CONSTRAINT_TYPE_LOCKTRACK: i16 = 13;
pub const CONSTRAINT_TYPE_DISTLIMIT: i16 = 14;
pub const CONSTRAINT_TYPE_MINMAX: i16 = 16;
pub const CONSTRAINT_TYPE_TRANSFORM: i16 = 19;
pub const CONSTRAINT_TYPE_DAMPTRACK: i16 = 21;
pub const CONSTRAINT_TYPE_TRANSLIKE: i16 = 23;
pub const CONSTRAINT_TYPE_ARMATURE: i16 = 30;
pub const CONSTRAINT_DISABLE: i32 = 1 << 2;
// ePChan_ConstFlag bits used here (DNA_action_types.h).
pub const PCHAN_HAS_IK: i16 = 1 << 0;
pub const PCHAN_INFLUENCED_BY_IK: i16 = 1 << 6;
pub const RBO_TYPE_ACTIVE: i16 = 0;
pub const BONE_CONNECTED: i16 = 1 << 4;
// Rotation modes (DNA_object_types.h).
pub const ROT_MODE_QUAT: i16 = 0;
pub const ROT_MODE_AXISANGLE: i16 = -1;

#[derive(Clone, Copy, Debug)]
pub struct Constraint {
    pub constraint_type: i16,
    pub flag: i32,
    pub enforce: f32,
}

#[derive(Clone, Debug, Default)]
pub struct ObjectData {
    pub constraints: Vec<Constraint>,
    pub has_parent: bool,
    /// Rigid-body type, if the object has a rigid body.
    pub rigidbody_type: Option<i16>,
    pub object_to_world: [f32; 16],
    pub rotmode: i16,
}

#[derive(Clone, Debug, Default)]
pub struct PoseBoneData {
    pub constraints: Vec<Constraint>,
    pub has_parent: bool,
    pub constflag: i16,
    /// Pose matrix already converted to bone space.
    pub pose_to_bone: [f32; 16],
    pub rotmode: i16,
    pub bone_has_parent: bool,
    pub bone_flag: i16,
}

#[derive(Clone, Debug)]
pub enum VisualKeyTarget {
    Object(ObjectData),
    PoseBone(PoseBoneData),
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SearchType { None, Loc, Rot, Sca }

fn search_type(identifier: &str) -> SearchType {
    if identifier.contains("location") {
        SearchType::Loc
    } else if identifier.contains("rotation") {
        SearchType::Rot
    } else if identifier.contains("scale") {
        SearchType::Sca
    } else {
        SearchType::None
    }
}

fn constraint_affects(constraint_type: i16, search: SearchType) -> bool {
    match constraint_type {
        // Multi-transform constraints always qualify.
        CONSTRAINT_TYPE_CHILDOF | CONSTRAINT_TYPE_ARMATURE | CONSTRAINT_TYPE_TRANSFORM
        | CONSTRAINT_TYPE_TRANSLIKE | CONSTRAINT_TYPE_FOLLOWPATH
        | CONSTRAINT_TYPE_KINEMATIC => true,
        CONSTRAINT_TYPE_TRACKTO | CONSTRAINT_TYPE_DAMPTRACK | CONSTRAINT_TYPE_ROTLIMIT
        | CONSTRAINT_TYPE_ROTLIKE | CONSTRAINT_TYPE_LOCKTRACK => search == SearchType::Rot,
        CONSTRAINT_TYPE_LOCLIMIT | CONSTRAINT_TYPE_DISTLIMIT | CONSTRAINT_TYPE_LOCLIKE
        | CONSTRAINT_TYPE_MINMAX => search == SearchType::Loc,
        CONSTRAINT_TYPE_SIZELIMIT | CONSTRAINT_TYPE_SIZELIKE => search == SearchType::Sca,
        _ => false,
    }
}

/// Whether visual keying should be used for this property.
pub fn visualkey_can_use(target: Option<&VisualKeyTarget>, identifier: Option<&str>) -> bool {
    let Some(target) = target else { return false };
    let Some(identifier) = identifier else { return false };
    let (constraints, has_parent, has_rigidbody) = match target {
        VisualKeyTarget::Object(ob) => (
            &ob.constraints,
            ob.has_parent,
            ob.rigidbody_type == Some(RBO_TYPE_ACTIVE),
        ),
        VisualKeyTarget::PoseBone(pchan) => {
            if pchan.constflag & (PCHAN_HAS_IK | PCHAN_INFLUENCED_BY_IK) != 0 {
                return true;
            }
            (&pchan.constraints, pchan.has_parent, false)
        }
        VisualKeyTarget::Other => return false,
    };
    if has_parent || has_rigidbody {
        return true;
    }
    let search = search_type(identifier);
    if search == SearchType::None {
        return false;
    }
    constraints.iter().any(|con| {
        con.flag & CONSTRAINT_DISABLE == 0
            && con.enforce != 0.0
            && constraint_affects(con.constraint_type, search)
    })
}

// ---- Matrix decomposition stand-ins (rotation part assumed orthonormal
// up to per-axis scale, as in upstream mat4_to_* helpers). ----
fn mat4_to_size(m: &[f32; 16]) -> [f32; 3] {
    let col = |c: usize| (m[c * 4].powi(2) + m[c * 4 + 1].powi(2) + m[c * 4 + 2].powi(2)).sqrt();
    [col(0), col(1), col(2)]
}
fn normalized_rotation(m: &[f32; 16]) -> [[f32; 3]; 3] {
    let size = mat4_to_size(m);
    let mut r = [[0.0; 3]; 3];
    for c in 0..3 {
        let s = if size[c] == 0.0 { 1.0 } else { size[c] };
        for row in 0..3 {
            r[c][row] = m[c * 4 + row] / s;
        }
    }
    r
}
fn mat4_to_quat(m: &[f32; 16]) -> [f32; 4] {
    let r = normalized_rotation(m);
    // r[col][row]; convert to row-major access m[row][col] = r[col][row].
    let (m00, m11, m22) = (r[0][0], r[1][1], r[2][2]);
    let trace = m00 + m11 + m22;
    let (mut w, mut x, mut y, mut z);
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        w = 0.25 * s;
        x = (r[1][2] - r[2][1]) / s;
        y = (r[2][0] - r[0][2]) / s;
        z = (r[0][1] - r[1][0]) / s;
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        w = (r[1][2] - r[2][1]) / s;
        x = 0.25 * s;
        y = (r[1][0] + r[0][1]) / s;
        z = (r[2][0] + r[0][2]) / s;
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        w = (r[2][0] - r[0][2]) / s;
        x = (r[1][0] + r[0][1]) / s;
        y = 0.25 * s;
        z = (r[2][1] + r[1][2]) / s;
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        w = (r[0][1] - r[1][0]) / s;
        x = (r[2][0] + r[0][2]) / s;
        y = (r[2][1] + r[1][2]) / s;
        z = 0.25 * s;
    }
    let len = (w * w + x * x + y * y + z * z).sqrt();
    if len > 0.0 { w /= len; x /= len; y /= len; z /= len; }
    [w, x, y, z]
}
fn mat4_to_euler_xyz(m: &[f32; 16]) -> [f32; 3] {
    let r = normalized_rotation(m);
    // XYZ intrinsic: R = Rz? Blender XYZ applies X then Y then Z extrinsic
    // equivalent R = Rz*Ry*Rx is not assumed; use standard XYZ extraction
    // from R = Rx*Ry*Rz column-major layout r[col][row].
    let sy = (-r[2][0]).clamp(-1.0, 1.0);
    let y = sy.asin();
    let (x, z) = if y.cos().abs() > 1e-6 {
        ((r[2][1]).atan2(r[2][2]), (r[1][0]).atan2(r[0][0]))
    } else {
        ((r[1][2]).atan2(r[1][1]), 0.0)
    };
    [x, y, z]
}
fn mat4_to_axis_angle(m: &[f32; 16]) -> [f32; 4] {
    // Returns [angle, x, y, z] (upstream property order).
    let [w, x, y, z] = mat4_to_quat(m);
    let w = w.clamp(-1.0, 1.0);
    let angle = 2.0 * w.acos();
    let s = (1.0 - w * w).sqrt();
    if s < 1e-6 {
        [angle, 1.0, 0.0, 0.0]
    } else {
        [angle, x / s, y / s, z / s]
    }
}

/// Values to keyframe for visual keying; `rna_values` is the plain property
/// value used as fallback.
pub fn visualkey_get_values(
    target: &VisualKeyTarget, identifier: &str, rna_values: Vec<f32>,
) -> Vec<f32> {
    let (tmat, _rotmode) = match target {
        VisualKeyTarget::Object(ob) => {
            if identifier.contains("location") {
                return ob.object_to_world[12..15].to_vec();
            }
            (ob.object_to_world, ob.rotmode)
        }
        VisualKeyTarget::PoseBone(pchan) => {
            if identifier.contains("location")
                && (!pchan.bone_has_parent || pchan.bone_flag & BONE_CONNECTED == 0) {
                return pchan.pose_to_bone[12..15].to_vec();
            }
            (pchan.pose_to_bone, pchan.rotmode)
        }
        VisualKeyTarget::Other => return rna_values,
    };
    if identifier.contains("rotation_euler") {
        return mat4_to_euler_xyz(&tmat).to_vec();
    }
    if identifier.contains("rotation_quaternion") {
        return mat4_to_quat(&tmat).to_vec();
    }
    if identifier.contains("rotation_axis_angle") {
        return mat4_to_axis_angle(&tmat).to_vec();
    }
    if identifier.contains("scale") {
        return mat4_to_size(&tmat).to_vec();
    }
    rna_values
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> [f32; 16] {
        let mut m = [0.0; 16];
        m[0] = 1.0; m[5] = 1.0; m[10] = 1.0; m[15] = 1.0;
        m
    }
    fn con(t: i16) -> Constraint { Constraint { constraint_type: t, flag: 0, enforce: 1.0 } }

    #[test]
    fn can_use_parent_rigidbody_ik() {
        let mut ob = ObjectData::default();
        assert!(!visualkey_can_use(Some(&VisualKeyTarget::Object(ob.clone())), Some("location")));
        ob.has_parent = true;
        assert!(visualkey_can_use(Some(&VisualKeyTarget::Object(ob.clone())), Some("location")));
        ob.has_parent = false;
        ob.rigidbody_type = Some(RBO_TYPE_ACTIVE);
        assert!(visualkey_can_use(Some(&VisualKeyTarget::Object(ob)), Some("scale")));
        let pchan = PoseBoneData { constflag: PCHAN_HAS_IK, ..Default::default() };
        assert!(visualkey_can_use(Some(&VisualKeyTarget::PoseBone(pchan)), Some("location")));
        assert!(!visualkey_can_use(None, Some("location")));
        assert!(!visualkey_can_use(Some(&VisualKeyTarget::Other), Some("location")));
    }

    #[test]
    fn can_use_constraint_kinds() {
        let mut ob = ObjectData::default();
        ob.constraints = vec![con(CONSTRAINT_TYPE_LOCLIMIT)];
        assert!(visualkey_can_use(Some(&VisualKeyTarget::Object(ob.clone())), Some("location")));
        assert!(!visualkey_can_use(Some(&VisualKeyTarget::Object(ob.clone())), Some("rotation_euler")));
        ob.constraints[0].flag = CONSTRAINT_DISABLE;
        assert!(!visualkey_can_use(Some(&VisualKeyTarget::Object(ob.clone())), Some("location")));
        ob.constraints = vec![con(CONSTRAINT_TYPE_CHILDOF)];
        assert!(visualkey_can_use(Some(&VisualKeyTarget::Object(ob)), Some("scale")));
    }

    #[test]
    fn get_values_location_scale_quat() {
        let mut m = identity();
        m[12] = 1.0; m[13] = 2.0; m[14] = 3.0;
        m[0] = 2.0; // scale x
        let ob = ObjectData { object_to_world: m, ..Default::default() };
        let target = VisualKeyTarget::Object(ob);
        assert_eq!(visualkey_get_values(&target, "location", vec![]), [1.0, 2.0, 3.0]);
        assert_eq!(visualkey_get_values(&target, "scale", vec![]), [2.0, 1.0, 1.0]);
        assert_eq!(visualkey_get_values(&target, "rotation_quaternion", vec![]),
                   [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(visualkey_get_values(&target, "hide_render", vec![1.0]), [1.0]);
    }

    #[test]
    fn connected_bone_location_falls_through() {
        let mut m = identity();
        m[12] = 5.0;
        let pchan = PoseBoneData {
            pose_to_bone: m, bone_has_parent: true, bone_flag: BONE_CONNECTED,
            ..Default::default()
        };
        let values = visualkey_get_values(
            &VisualKeyTarget::PoseBone(pchan), "location", vec![0.0, 0.0, 0.0]);
        assert_eq!(values, [0.0, 0.0, 0.0]);
    }
}

//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Node TRS animation import: channel filtering (incl.
//! KHR_animation_pointer), cubic-spline value extraction, bone
//! pose-space conversion, antipodal quaternion flipping and fcurve
//! coordinate building. bpy action/fcurve mutation is the omission;
//! axis conversion of values is supplied by the caller.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/imp/animation_node.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 170;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy action/fcurve mutation omitted (channel filtering, spline extraction, bone-space math and coordinate building modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_animation_channel_before_hook";
pub const HOOK_AFTER: &str = "gather_import_animation_channel_after_hook";

/// Resolved TRS path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrsPath {
    Translation,
    Rotation,
    Scale,
}

impl TrsPath {
    pub fn blender_path(self) -> &'static str {
        match self {
            TrsPath::Translation => "location",
            TrsPath::Rotation => "rotation_quaternion",
            TrsPath::Scale => "scale",
        }
    }
    pub fn num_components(self) -> usize {
        match self {
            TrsPath::Rotation => 4,
            _ => 3,
        }
    }
    pub fn from_name(name: &str) -> Option<TrsPath> {
        match name {
            "translation" => Some(TrsPath::Translation),
            "rotation" => Some(TrsPath::Rotation),
            "scale" => Some(TrsPath::Scale),
            _ => None,
        }
    }
}

/// Channel filter from `anim`: plain TRS paths pass; pointer
/// channels must carry KHR_animation_pointer targeting
/// /nodes/<i>/(translation|rotation|scale).
pub fn channel_path(path: &str, pointer: Option<&str>) -> Option<TrsPath> {
    if let Some(trs) = TrsPath::from_name(path) {
        return Some(trs);
    }
    if path != "pointer" {
        return None;
    }
    let pointer = pointer?;
    let tab: Vec<&str> = pointer.split('/').collect();
    if tab.len() >= 4 && tab[1] == "nodes" {
        TrsPath::from_name(tab[3])
    } else {
        None
    }
}

/// CUBICSPLINE stores (in, value, out) per key: keep values only.
pub fn spline_values<T: Clone>(values: &[T], interpolation: Option<&str>) -> Vec<T> {
    if interpolation == Some("CUBICSPLINE") {
        values.iter().skip(1).step_by(3).cloned().collect()
    } else {
        values.to_vec()
    }
}

/// Object parented to a bone: shift translation back from bone tip
/// to root by (0, -bone_length, 0) in Blender space.
pub fn bone_parent_offset(values: &mut [[f32; 3]], bone_length: f32) {
    for v in values.iter_mut() {
        v[1] -= bone_length;
    }
}

/// Quaternion (w, x, y, z) helpers for pose-bone conversion.
pub fn quat_conjugate(q: [f32; 4]) -> [f32; 4] {
    [q[0], -q[1], -q[2], -q[3]]
}

pub fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let (aw, ax, ay, az) = (a[0], a[1], a[2], a[3]);
    let (bw, bx, by, bz) = (b[0], b[1], b[2], b[3]);
    [
        aw * bw - ax * bx - ay * by - az * bz,
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
    ]
}

pub fn quat_rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let p = [0.0, v[0], v[1], v[2]];
    let r = quat_mul(quat_mul(q, p), quat_conjugate(q));
    [r[1], r[2], r[3]]
}

/// Pose-bone translation: pt = Rot[er^-1] (ft - et).
pub fn pose_translation(
    final_trans: [f32; 3],
    edit_trans: [f32; 3],
    edit_rot: [f32; 4],
) -> [f32; 3] {
    let d = [
        final_trans[0] - edit_trans[0],
        final_trans[1] - edit_trans[1],
        final_trans[2] - edit_trans[2],
    ];
    quat_rotate(quat_conjugate(edit_rot), d)
}

/// Pose-bone rotation: pr = er^-1 * fr. Scale passes through.
pub fn pose_rotation(final_rot: [f32; 4], edit_rot: [f32; 4]) -> [f32; 4] {
    quat_mul(quat_conjugate(edit_rot), final_rot)
}

/// Flip adjacent antipodal quaternions for shortest-path rotation.
pub fn flip_antipodal(values: &mut [[f32; 4]]) {
    for i in 1..values.len() {
        let dot: f32 = values[i].iter().zip(values[i - 1].iter()).map(|(a, b)| a * b).sum();
        if dot < 0.0 {
            for c in values[i].iter_mut() {
                *c = -*c;
            }
        }
    }
}

/// Pose-bone data path with escaped bone name. Escaping follows
/// bpy.utils.escape_identifier for quotes/backslashes.
pub fn pose_bone_path(bone_name: &str, blender_path: &str) -> String {
    let escaped = bone_name.replace('\\', "\\\\").replace('"', "\\\"");
    format!("pose.bones[\"{escaped}\"].{blender_path}")
}

/// Fcurve coordinates for one component: flat (frame, value) pairs,
/// frames = key seconds * fps (fps * fps_base in the original).
pub fn fcurve_coords(keys: &[f32], values: &[Vec<f32>], component: usize, fps: f32) -> Vec<f32> {
    let mut coords = Vec::with_capacity(keys.len() * 2);
    for (i, key) in keys.iter().enumerate() {
        coords.push(key * fps);
        coords.push(values[i][component]);
    }
    coords
}

/// Group name: bone name for bones, else "Object Transforms".
pub fn group_name(is_bone: bool, bone_name: &str) -> String {
    if is_bone {
        bone_name.to_string()
    } else {
        "Object Transforms".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_filtering() {
        assert_eq!(channel_path("rotation", None), Some(TrsPath::Rotation));
        assert_eq!(
            channel_path("pointer", Some("/nodes/3/scale")),
            Some(TrsPath::Scale)
        );
        assert_eq!(channel_path("pointer", Some("/materials/0/emissiveFactor")), None);
        assert_eq!(channel_path("weights", None), None);
        assert_eq!(spline_values(&[0, 1, 2, 3, 4, 5], Some("CUBICSPLINE")), vec![1, 4]);
    }

    #[test]
    fn pose_and_flip() {
        let identity = [1.0, 0.0, 0.0, 0.0];
        assert_eq!(pose_translation([1.0, 2.0, 3.0], [1.0, 0.0, 0.0], identity), [0.0, 2.0, 3.0]);
        let mut qs = [[1.0, 0.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]];
        flip_antipodal(&mut qs);
        assert_eq!(qs[1], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(fcurve_coords(&[0.5], &[vec![2.0]], 0, 24.0), vec![12.0, 2.0]);
    }
}

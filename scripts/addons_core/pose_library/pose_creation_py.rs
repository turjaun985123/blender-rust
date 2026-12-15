//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Pose-storage planning, value resolution and keyframe search logic
//! are modelled over plain Rust data; bpy Action/FCurve creation and
//! RNA path resolution are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/pose_library/pose_creation.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 413;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy Action/slot/channelbag/FCurve creation and RNA path resolution omitted (pose storage plan, filtering, value-resolution and binary-search logic modelled)";

use std::collections::BTreeSet;

/// Bendy-bone properties stored per bone: (name, array length).
pub const BBONE_PROPS: &[(&str, Option<usize>)] = &[
    ("bbone_curveinx", None), ("bbone_curveoutx", None),
    ("bbone_curveinz", None), ("bbone_curveoutz", None),
    ("bbone_rollin", None), ("bbone_rollout", None),
    ("bbone_scalein", Some(3)), ("bbone_scaleout", Some(3)),
    ("bbone_easein", None), ("bbone_easeout", None),
];

/// `PoseCreationParams` (frozen, hashable upstream).
#[derive(Debug, Clone, PartialEq)]
pub struct PoseCreationParams {
    pub armature_name: String,
    pub armature_id_type: String,
    pub has_src_action: bool,
    pub has_src_slot: bool,
    pub src_frame_nr: f32,
    pub bone_names: BTreeSet<String>,
    pub new_asset_name: String,
}

/// Current pose values of one bone, as read through RNA upstream.
#[derive(Debug, Clone, PartialEq)]
pub struct BonePose {
    pub name: String,
    pub rotation_mode: String,
    pub location: [f32; 3],
    pub rotation_quaternion: [f32; 4],
    pub rotation_axis_angle: [f32; 4],
    pub rotation_euler: [f32; 3],
    pub scale: [f32; 3],
    /// Values for `BBONE_PROPS` in order (scalars or 3-arrays flattened
    /// per property by the caller into one entry per element).
    pub bbone_values: Vec<f32>,
}

/// One FCurve key to create: data path, array index, group (bone)
/// name, frame and value.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedKey {
    pub data_path: String,
    pub array_index: i32,
    pub group_name: String,
    pub frame: f32,
    pub value: f32,
}

pub fn bone_data_path(bone_name: &str, property: &str) -> String {
    format!("pose.bones[\"{}\"].{}", bone_name, property)
}

fn store_array(keys: &mut Vec<PlannedKey>, bone: &str, property: &str,
               values: &[f32], frame: f32) {
    for (i, value) in values.iter().enumerate() {
        keys.push(PlannedKey { data_path: bone_data_path(bone, property),
            array_index: i as i32, group_name: bone.to_string(),
            frame, value: *value });
    }
}

/// `_store_bone_pose_parameters`: bones in sorted order; location,
/// rotation (by mode), scale, then bendy-bone properties.
pub fn store_bone_pose_parameters(params: &PoseCreationParams,
                                  bones: &[BonePose]) -> Vec<PlannedKey> {
    let mut keys = Vec::new();
    for bone_name in &params.bone_names {
        let Some(bone) = bones.iter().find(|b| &b.name == bone_name) else { continue };
        store_array(&mut keys, bone_name, "location", &bone.location, params.src_frame_nr);
        match bone.rotation_mode.as_str() {
            "QUATERNION" => store_array(&mut keys, bone_name,
                "rotation_quaternion", &bone.rotation_quaternion, params.src_frame_nr),
            "AXIS_ANGLE" => store_array(&mut keys, bone_name,
                "rotation_axis_angle", &bone.rotation_axis_angle, params.src_frame_nr),
            _ => store_array(&mut keys, bone_name,
                "rotation_euler", &bone.rotation_euler, params.src_frame_nr),
        }
        store_array(&mut keys, bone_name, "scale", &bone.scale, params.src_frame_nr);
        let mut offset = 0usize;
        for (prop, array_length) in BBONE_PROPS {
            match array_length {
                Some(len) => {
                    let values: Vec<f32> = (0..*len)
                        .map(|i| bone.bbone_values.get(offset + i).cloned().unwrap_or(0.0))
                        .collect();
                    store_array(&mut keys, bone_name, prop, &values, params.src_frame_nr);
                    offset += len;
                }
                None => {
                    keys.push(PlannedKey {
                        data_path: bone_data_path(bone_name, prop),
                        array_index: -1, group_name: bone_name.clone(),
                        frame: params.src_frame_nr,
                        value: bone.bbone_values.get(offset).cloned().unwrap_or(0.0) });
                    offset += 1;
                }
            }
        }
    }
    keys
}

/// Bone name from an FCurve data path, as the upstream regex.
pub fn bone_name_from_data_path(data_path: &str) -> Option<String> {
    let rest = data_path.strip_prefix("pose.bones[\"")?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// A source FCurve for animated-parameter storage.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceFCurve {
    pub data_path: String,
    pub array_index: i32,
    pub keyframe_frames: Vec<f32>,
    /// Current resolved value; `None` when the path no longer resolves
    /// (`UnresolvablePathError` upstream, skipped).
    pub current_value: Option<f32>,
}

/// `_has_key_on_frame`: binary search with 0.001 margin.
pub fn has_key_on_frame(frames: &[f32], frame_to_find: f32) -> bool {
    if frames.is_empty() { return false; }
    let margin = 0.001f32;
    let (mut low, mut high) = (0isize, frames.len() as isize - 1);
    while low <= high {
        let mid = (high + low) / 2;
        let diff = frames[mid as usize] - frame_to_find;
        if diff.abs() < margin { return true; }
        if diff < 0.0 { low = mid + 1; } else { high = mid - 1; }
    }
    false
}

/// `_store_animated_parameters`: copy current values of animated bone
/// properties that are in the export set, not already stored, keyed on
/// the source frame, and still resolvable.
pub fn store_animated_parameters(params: &PoseCreationParams,
                                 existing: &[PlannedKey],
                                 src_fcurves: &[SourceFCurve]) -> Vec<PlannedKey> {
    if !params.has_src_action { return Vec::new(); }
    let mut keys = Vec::new();
    for fcurve in src_fcurves {
        let Some(bone_name) = bone_name_from_data_path(&fcurve.data_path)
            else { continue };
        if !params.bone_names.contains(&bone_name) { continue; }
        let already = existing.iter().chain(keys.iter()).any(|k|
            k.data_path == fcurve.data_path && k.array_index == fcurve.array_index);
        if already { continue; }
        if !has_key_on_frame(&fcurve.keyframe_frames, params.src_frame_nr) { continue; }
        let Some(value) = fcurve.current_value else { continue };
        keys.push(PlannedKey { data_path: fcurve.data_path.clone(),
            array_index: fcurve.array_index, group_name: bone_name,
            frame: params.src_frame_nr, value });
    }
    keys
}

/// `_current_value` resolution over an already-resolved RNA value:
/// enum strings resolve through the custom-property dictionary,
/// index -1 is scalar, index 0 may be scalar or array element.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedValue {
    Scalar(f32),
    Array(Vec<f32>),
    EnumString,
}
pub fn current_value(resolved: &ResolvedValue, array_index: i32,
                     enum_lookup: Option<f32>) -> Option<f32> {
    match resolved {
        ResolvedValue::EnumString => enum_lookup,
        ResolvedValue::Scalar(v) => Some(*v),
        ResolvedValue::Array(values) => {
            if array_index == -1 { None }
            else { values.get(array_index as usize).cloned() }
        }
    }
}

/// Enum custom-property name extraction from a data path: split at the
/// last `[`, unescape, strip quotes/bracket (`[1:-2]` upstream).
pub fn enum_property_name(data_path: &str) -> Option<String> {
    let (_, tail) = data_path.rsplit_once('[')?;
    let unescaped = tail.replace("\\\"", "\"").replace("\\\\", "\\");
    if unescaped.len() < 3 { return None; }
    Some(unescaped[1..unescaped.len() - 2].to_string())
}

/// `PoseActionCreator.create` plan: new action (user cleared), slot
/// for the armature, channelbag, stored keys; empty channelbag
/// removes the action and yields None. The bone cache is always
/// cleared afterwards upstream.
#[derive(Debug, Clone, PartialEq)]
pub enum CreateOutcome {
    Created { action_name: String, slot_id_type: String, slot_name: String,
              keys: Vec<PlannedKey> },
    NoAnimData,
}
pub fn create(params: &PoseCreationParams, bones: &[BonePose],
              src_fcurves: &[SourceFCurve]) -> CreateOutcome {
    let mut keys = store_bone_pose_parameters(params, bones);
    let animated = store_animated_parameters(params, &keys, src_fcurves);
    keys.extend(animated);
    if keys.is_empty() { return CreateOutcome::NoAnimData; }
    CreateOutcome::Created { action_name: params.new_asset_name.clone(),
        slot_id_type: params.armature_id_type.clone(),
        slot_name: params.armature_name.clone(), keys }
}

/// `create_pose_asset`: create, then mark as asset and generate preview.
pub fn create_pose_asset_steps(created: bool) -> Vec<&'static str> {
    if created {
        vec!["asset_mark()", "asset_generate_preview()"]
    } else { Vec::new() }
}

/// FCurve properties copied by `copy_fcurve_without_keys`.
pub const FCURVE_COPIED_PROPS: &[&str] =
    &["auto_smoothing", "color", "color_mode", "extrapolation"];
/// Keyframe properties copied by `copy_keyframe` (inserted FAST with
/// the source keyframe type, then curve updated).
pub const KEYFRAME_COPIED_PROPS: &[&str] = &[
    "amplitude", "back", "easing", "handle_left", "handle_left_type",
    "handle_right", "handle_right_type", "interpolation", "period",
];

/// `find_keyframe`: binary search accepting frames within 1e-4.
pub fn find_keyframe(frames: &[f32], frame: f32) -> Option<usize> {
    let epsilon = 1e-4f32;
    let (lower, upper) = (frame - epsilon, frame + epsilon);
    let (mut low, mut high) = (0isize, frames.len() as isize - 1);
    while low <= high {
        let mid = (high + low) / 2;
        let x = frames[mid as usize];
        if x < lower { low = mid + 1; }
        else if x > upper { high = mid - 1; }
        else { return Some(mid as usize); }
    }
    None
}

/// `assign_from_asset_browser`: copy the browser catalog to the asset.
pub fn assign_from_asset_browser(catalog_id: &str) -> String {
    format!("asset.asset_data.catalog_id = {}", catalog_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> PoseCreationParams {
        PoseCreationParams { armature_name: "Rig".into(),
            armature_id_type: "OBJECT".into(), has_src_action: false,
            has_src_slot: false, src_frame_nr: 1.0,
            bone_names: ["hand.L".to_string()].into_iter().collect(),
            new_asset_name: "Pose".into() }
    }
    fn bone() -> BonePose {
        BonePose { name: "hand.L".into(), rotation_mode: "QUATERNION".into(),
            location: [0.0; 3], rotation_quaternion: [1.0, 0.0, 0.0, 0.0],
            rotation_axis_angle: [0.0; 4], rotation_euler: [0.0; 3],
            scale: [1.0; 3], bbone_values: vec![0.0; 14] }
    }
    #[test]
    fn stores_loc_quat_scale_bbone() {
        let keys = store_bone_pose_parameters(&params(), &[bone()]);
        // 3 loc + 4 quat + 3 scale + 8 scalar bbone + 2*3 array bbone.
        assert_eq!(keys.len(), 3 + 4 + 3 + 8 + 6);
        assert_eq!(keys[0].data_path, "pose.bones[\"hand.L\"].location");
    }
    #[test]
    fn key_searches() {
        assert!(has_key_on_frame(&[1.0, 5.0, 9.0], 5.0005));
        assert!(!has_key_on_frame(&[1.0, 5.0], 3.0));
        assert_eq!(find_keyframe(&[1.0, 5.0, 9.0], 9.0), Some(2));
        assert_eq!(find_keyframe(&[1.0], 2.0), None);
    }
    #[test]
    fn empty_pose_is_no_anim_data() {
        let mut p = params();
        p.bone_names.clear();
        assert_eq!(create(&p, &[], &[]), CreateOutcome::NoAnimData);
    }
}

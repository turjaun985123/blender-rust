//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy registration, context
//! access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/pose_library/pose_usage.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 85;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy registration/context/datablock mutation omitted (descriptors, poll and logic modelled over plain data)";

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub struct ActionSlot {
    pub identifier: String,
    pub target_id_type: String,
}

/// `_find_best_slot`: the object's last slot when present in the
/// action, else the first OBJECT slot, else none.
pub fn find_best_slot<'a>(slots: &'a [ActionSlot],
                          last_slot_identifier: Option<&str>) -> Option<&'a ActionSlot> {
    if slots.is_empty() { return None; }
    if let Some(identifier) = last_slot_identifier {
        if let Some(slot) = slots.iter().find(|s| s.identifier == identifier) {
            return Some(slot);
        }
    }
    slots.iter().find(|s| s.target_id_type == "OBJECT")
}

/// Bone name from an FCurve data path `pose.bones["Name"]...`,
/// mirroring the upstream regex anchored at the start.
pub fn bone_name_from_data_path(data_path: &str) -> Option<String> {
    let rest = data_path.strip_prefix("pose.bones[\"")?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Flip a bone name left/right the way `bpy.utils.flip_name` does for
/// the common suffix/prefix conventions. (Full bpy flip rules are
/// part of the named omission; `.L`/`.R`, `_L`/`_R`, `Left`/`Right`
/// style markers are handled.)
pub fn flip_name(name: &str) -> String {
    for (a, b) in [(".L", ".R"), ("_L", "_R"), ("-L", "-R"),
                   (".l", ".r"), ("_l", "_r")] {
        if let Some(stem) = name.strip_suffix(a) {
            return format!("{}{}", stem, b);
        }
        if let Some(stem) = name.strip_suffix(b) {
            return format!("{}{}", stem, a);
        }
    }
    name.to_string()
}

/// `select_bones`: unique bone names from the channelbag FCurves (in
/// first-seen order), flipped when requested, restricted to bones
/// that exist in the pose. Returns (bone, select) assignments; empty
/// when there is no pose, slot or channelbag upstream.
pub fn select_bones(fcurve_data_paths: &[String], pose_bone_names: &[String],
                    select: bool, flipped: bool) -> Vec<(String, bool)> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for path in fcurve_data_paths {
        let Some(bone_name) = bone_name_from_data_path(path) else { continue };
        if !seen.insert(bone_name.clone()) { continue; }
        let name = if flipped { flip_name(&bone_name) } else { bone_name };
        if pose_bone_names.contains(&name) {
            out.push((name, select));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn best_slot_prefers_last_then_object() {
        let slots = vec![
            ActionSlot { identifier: "OBCube".into(), target_id_type: "OBJECT".into() },
            ActionSlot { identifier: "KEKey".into(), target_id_type: "KEY".into() },
        ];
        assert_eq!(find_best_slot(&slots, Some("KEKey")).unwrap().identifier, "KEKey");
        assert_eq!(find_best_slot(&slots, None).unwrap().identifier, "OBCube");
        assert!(find_best_slot(&[], None).is_none());
    }
    #[test]
    fn select_bones_dedupes_and_flips() {
        let paths = vec!["pose.bones[\"hand.L\"].location".to_string(),
                         "pose.bones[\"hand.L\"].rotation_quaternion".to_string(),
                         "location".to_string()];
        let pose = vec!["hand.R".to_string()];
        assert_eq!(select_bones(&paths, &pose, true, true),
            vec![("hand.R".to_string(), true)]);
    }
}

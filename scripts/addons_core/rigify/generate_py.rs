//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Generation pipeline and naming/layer logic modelled; bpy
//! mutation is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/generate.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 791;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy object/armature/collection/widget mutation and finalize-script exec omitted (generation pipeline, naming, layer/colour/selection logic modelled)";

use std::collections::{BTreeMap, BTreeSet};

pub const RIG_MODULE: &str = "rigs";
/// Collection and prefix names from the utils modules.
pub const ORG_COLLECTION: &str = "ORG";
pub const MCH_COLLECTION: &str = "MCH";
pub const DEF_COLLECTION: &str = "DEF";
pub const ROOT_COLLECTION: &str = "Root";
pub const ORG_PREFIX: &str = "ORG-";
pub const MCH_PREFIX: &str = "MCH-";
pub const DEF_PREFIX: &str = "DEF-";
pub const ROOT_NAME: &str = "root";
pub const WGT_PREFIX: &str = "WGT-";
pub const WGT_GROUP_PREFIX: &str = "WGTS_";

/// `Timer`: tick prints label plus elapsed seconds to 3 decimals.
pub fn timer_tick(label: &str, elapsed: f32) -> String {
    format!("{}{:.3}", label, elapsed)
}

/// Rig object naming: explicit basename wins; else `metarig` becomes
/// `rig`, `META` becomes `RIG`, else prefix `RIG-`.
pub fn rig_new_name(basename: &str, metarig_name: &str) -> String {
    if !basename.is_empty() { return basename.to_string(); }
    if metarig_name.contains("metarig") {
        metarig_name.replace("metarig", "rig")
    } else if metarig_name.contains("META") {
        metarig_name.replace("META", "RIG")
    } else {
        format!("RIG-{}", metarig_name)
    }
}

/// Widget collection name: group prefix plus rig name without `RIG-`.
pub fn widget_collection_name(rig_name: &str) -> String {
    format!("{}{}", WGT_GROUP_PREFIX, rig_name.replace("RIG-", ""))
}

/// Widget object name for a bone, truncated to 63 characters.
pub fn widget_name(rig_name: &str, bone_name: &str) -> String {
    let full = format!("{}{}_{}", WGT_PREFIX, rig_name, bone_name);
    full.chars().take(63).collect()
}

/// Root bone scale from metarig spread: spread rounded to 3
/// significant figures, divided by 0.589; tail is (0, scale, 0).
pub fn root_bone_scale(spread: f32) -> f32 {
    let rounded = if spread == 0.0 { 0.0 } else {
        let digits = spread.abs().log10().floor();
        let factor = 10f32.powf(2.0 - digits);
        (spread * factor).round() / factor
    };
    rounded / 0.589
}

/// `get_xy_spread`: max absolute head/tail x or y over bones.
/// Entries are (head, tail).
pub fn get_xy_spread(bones: &[([f32; 3], [f32; 3])]) -> f32 {
    let mut x_max = 0.0f32;
    let mut y_max = 0.0f32;
    for (head, tail) in bones {
        x_max = x_max.max(head[0].abs()).max(tail[0].abs());
        y_max = y_max.max(head[1].abs()).max(tail[1].abs());
    }
    x_max.max(y_max)
}

/// ORG renaming validation for one bone.
#[derive(Debug, Clone, PartialEq)]
pub enum OrgRename {
    /// Root bone preserved as-is.
    KeepRoot,
    /// `basic.raw_copy` preserves the name.
    KeepRawCopy,
    Rename(String),
    Error(&'static str),
}
pub fn org_rename(bone_name: &str, has_parent: bool, rigify_type: &str,
                  make_original_name: &dyn Fn(&str) -> String) -> OrgRename {
    if bone_name == ROOT_NAME {
        if has_parent { return OrgRename::Error("Root bone must have no parent"); }
        if rigify_type != "" && rigify_type != "basic.raw_copy" {
            return OrgRename::Error(
                "Root bone must have no rig, or use basic.raw_copy");
        }
        return OrgRename::KeepRoot;
    }
    if rigify_type == "basic.raw_copy" { return OrgRename::KeepRawCopy; }
    OrgRename::Rename(make_original_name(bone_name))
}

/// Driver variable freeze: single-prop custom-property paths on pose
/// bones get the `RIGIFY-` marker prefix.
pub fn freeze_driver_path(var_type: &str, data_path: &str) -> String {
    let is_custom_prop = var_type == "SINGLE_PROP"
        && data_path.starts_with("pose.bones[\"")
        && data_path.matches("[\"").count() == 2
        && data_path.ends_with("\"]")
        && !data_path[12..].contains(']');
    if is_custom_prop { format!("RIGIFY-{}", data_path) }
    else { data_path.to_string() }
}

/// Driver restore: unmark when bone and property still exist, else
/// retarget to the ORG bone (through the rename table).
pub fn restore_driver_path(data_path: &str, bone_exists: bool, prop_exists: bool,
                           org_name: &str) -> String {
    if !data_path.starts_with("RIGIFY-") { return data_path.to_string(); }
    if bone_exists && prop_exists {
        return data_path[7..].to_string();
    }
    let parts: Vec<&str> = data_path.split("[\"").collect();
    let prop = parts.get(2).map(|s| s.trim_matches(|c| c == '"' || c == ']'))
        .unwrap_or("");
    format!("pose.bones[\"{}\"][\"{}\"]", org_name, prop)
}

/// Transform locking: names starting with three capitals and a dash
/// get all location/rotation/scale locks.
pub fn lock_transforms(bone_name: &str) -> bool {
    let chars: Vec<char> = bone_name.chars().collect();
    chars.len() >= 4
        && chars[0].is_ascii_uppercase() && chars[1].is_ascii_uppercase()
        && chars[2].is_ascii_uppercase() && chars[3] == '-'
}

/// Layer assignment per bone name prefix; deform only for DEF bones.
/// Returns (use_deform, collection to move to, clear custom shape).
pub fn assign_layer(bone_name: &str) -> (bool, Option<&'static str>, bool) {
    let deform = bone_name.starts_with(DEF_PREFIX);
    let collection = if bone_name.starts_with(ORG_PREFIX) { Some(ORG_COLLECTION) }
        else if bone_name.starts_with(MCH_PREFIX) { Some(MCH_COLLECTION) }
        else if bone_name.starts_with(DEF_PREFIX) { Some(DEF_COLLECTION) }
        else { None };
    (deform, collection, collection.is_some())
}

/// bbone display size assigned to every bone: length * 0.05.
pub fn bbone_size(length: f32) -> f32 { length * 0.05 }

/// Visible-layer computation: collections with UI buttons (or an
/// ancestor with one) keep their saved visibility; others hide.
/// Entries: (name, ui_row, ancestor names, saved visibility).
pub fn compute_visible_layers(
    collections: &[(&str, i32, Vec<&str>, Option<bool>, bool)])
    -> Vec<(String, bool)> {
    let mut has_buttons: BTreeSet<&str> = BTreeSet::new();
    for (name, ui_row, ancestors, _, _) in collections {
        if *ui_row > 0 {
            has_buttons.insert(name);
            for ancestor in ancestors { has_buttons.insert(ancestor); }
        }
    }
    collections.iter().map(|(name, _, _, saved, current)| {
        let user_visible = saved.unwrap_or(*current);
        (name.to_string(), user_visible && has_buttons.contains(name))
    }).collect()
}

/// Selection-set creation: bones in the collection not already added.
pub fn selection_set_bones(collection: &str,
                           bones: &[(&str, Vec<&str>)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (name, collections) in bones {
        if collections.contains(&collection) && !out.contains(&name.to_string()) {
            out.push(name.to_string());
        }
    }
    out
}

/// Bone colour choice: among the bone's collections that have a colour
/// set, highest (priority, earliest collection) wins.
pub fn choose_color_collection<'a>(
    bone_collections: &[&'a str],
    collection_table: &BTreeMap<&str, (usize, usize)>,
    priorities: &BTreeMap<&str, f32>) -> Option<&'a str> {
    bone_collections.iter().cloned()
        .filter(|name| collection_table.contains_key(name))
        .max_by(|a, b| {
            let pa = priorities.get(a).cloned().unwrap_or(0.0);
            let pb = priorities.get(b).cloned().unwrap_or(0.0);
            pa.partial_cmp(&pb).unwrap()
                .then(collection_table[b].0.cmp(&collection_table[a].0))
        })
}

/// The full `Generator.generate` pipeline as ordered steps with modes
/// and timer labels, mirroring upstream sequencing.
pub const GENERATE_PIPELINE: &[&str] = &[
    "list usable layer collections (selectable)",
    "mode OBJECT",
    "ensure_rig_object (find or create, wire display, link collection)",
    "unhide rig object (visible + selectable + usable collection checks)",
    "ArtifactManager init; save visible layers for existing rig",
    "activate working layer collection",
    "ensure_root_bone_collection (validate refs, ui row)",
    "clear rig + armature animation data",
    "select rig only",
    "ensure_widget_collection [tick: Create widgets collection]",
    "remember child parent bones",
    "duplicate_rig: clear bones/collections, duplicate metarig, freeze drivers, rename ORG, join, clear action/NLA [tick: Duplicate rig]",
    "use_mirror_x = False; rig_id custom property",
    "ScriptGenerator + ActionLayerBuilder",
    "mode OBJECT; instantiate_rig_tree [tick: Instantiate rigs]",
    "mode OBJECT; invoke_initialize [tick: Initialize rigs]",
    "mode EDIT; invoke_prepare_bones [tick: Prepare bones]",
    "mode OBJECT then EDIT; create_root_bone; invoke_generate_bones [tick: Generate bones]",
    "mode OBJECT then EDIT; invoke_parent_bones; parent loose bones to root [tick: Parent bones]",
    "mode OBJECT; invoke_configure_bones [tick: Configure bones]",
    "mode OBJECT; invoke_preapply_bones [tick: Preapply bones]",
    "mode EDIT; invoke_apply_bones [tick: Apply bones]",
    "mode OBJECT; invoke_rig_bones [tick: Rig bones]",
    "mode OBJECT; invoke_generate_widgets; create_root_widget [tick: Generate widgets]",
    "mode OBJECT; lock_transforms; assign_layers; compute_visible_layers; restore_driver_vars [tick: Assign layers]",
    "mode OBJECT; invoke_finalize [tick: Finalize]",
    "mode OBJECT; assign_widgets; create_selection_sets; apply_bone_colors [tick: The rest]",
    "mode OBJECT; pose_position POSE; restore child parent bones with matrices",
    "refresh_all_drivers",
    "exec finalize script when set (OBJECT mode around it)",
    "collections.active_index = 0; artifacts cleanup; restore active collection",
];

/// `generate_rig` wrapper: rest pose backup, generator instance
/// registration, restore on success and on failure (re-raising), and
/// instance cleared in finally.
pub const GENERATE_RIG_STEPS: &[&str] = &[
    "rest_backup = pose_position; pose_position = REST",
    "generator = Generator(context, metarig); BaseGenerator.instance = generator",
    "generator.generate()",
    "pose_position = rest_backup",
    "on exception: print failure, mode OBJECT, restore pose_position, re-raise",
    "finally: BaseGenerator.instance = None",
];

/// Unhide checks with upstream error messages.
pub fn unhide_checks(visible: bool, selectable: bool, usable_collection: bool)
    -> Result<(), &'static str> {
    if !visible {
        return Err("Could not generate: Target rig is not visible");
    }
    if !selectable {
        return Err("Could not generate: Cannot select target rig");
    }
    if !usable_collection {
        return Err("Could not generate: Could not find a usable collection.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn naming_rules() {
        assert_eq!(rig_new_name("", "metarig"), "rig");
        assert_eq!(rig_new_name("", "META-hero"), "RIG-hero");
        assert_eq!(rig_new_name("", "hero"), "RIG-hero");
        assert_eq!(rig_new_name("Custom", "metarig"), "Custom");
        assert_eq!(widget_collection_name("RIG-hero"), "WGTS_hero");
    }
    #[test]
    fn layers_and_locks() {
        assert_eq!(assign_layer("DEF-arm"), (true, Some("DEF"), true));
        assert_eq!(assign_layer("arm"), (false, None, false));
        assert!(lock_transforms("ORG-arm"));
        assert!(!lock_transforms("arm"));
    }
    #[test]
    fn spread_and_root_scale() {
        let bones = [([0.0, 0.0, 0.0], [0.3, 0.4, 0.0])];
        assert_eq!(get_xy_spread(&bones), 0.4);
        assert!((root_bone_scale(0.589) - 1.0).abs() < 0.01);
    }
}

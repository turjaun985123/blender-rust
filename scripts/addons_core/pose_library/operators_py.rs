//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy registration, context
//! access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/pose_library/operators.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 299;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy registration/context/datablock mutation omitted (descriptors, poll and logic modelled over plain data)";

/// Operator descriptors: (class, bl_idname, bl_label, bl_description, options).
pub const OPERATORS: &[(&str, &str, &str, &str, &[&str])] = &[
    ("POSELIB_OT_restore_previous_action", "poselib.restore_previous_action",
     "Restore Previous Action",
     "Switch back to the previous Action, after creating a pose asset",
     &["REGISTER", "UNDO"]),
    ("ASSET_OT_assign_action", "asset.assign_action", "Assign Action",
     "Set this pose Action as active Action on the active Object",
     &["REGISTER", "UNDO"]),
    ("POSELIB_OT_copy_as_asset", "poselib.copy_as_asset", "Copy Pose as Asset",
     "Create a new pose asset on the clipboard, to be pasted into an Asset Browser",
     &["REGISTER"]),
    ("POSELIB_OT_paste_asset", "poselib.paste_asset", "Paste as New Asset",
     "Paste the Asset that was previously copied using Copy As Asset",
     &["REGISTER", "UNDO"]),
    ("POSELIB_OT_pose_asset_select_bones", "poselib.pose_asset_select_bones",
     "Select Bones", "Select those bones that are used in this pose",
     &["REGISTER", "UNDO"]),
];
pub const CLASSES: &[&str] = &[
    "ASSET_OT_assign_action", "POSELIB_OT_copy_as_asset", "POSELIB_OT_paste_asset",
    "POSELIB_OT_pose_asset_select_bones", "POSELIB_OT_restore_previous_action",
];
pub const CLIPBOARD_ASSET_MARKER: &str = "ASSET-BLEND=";
pub const COPIED_ASSET_FILENAME: &str = "copied_asset.blend";

/// `PoseAssetCreator.poll`: object in pose mode with selected bones.
pub fn pose_asset_creator_poll(has_object: bool, object_mode: &str,
                               has_pose: bool, selected_bones: usize) -> bool {
    has_object && object_mode == "POSE" && has_pose && selected_bones > 0
}

/// Restore-previous poll: stored previous action, object with an
/// asset action assigned.
pub fn restore_previous_poll(has_previous: bool, has_object: bool,
                             has_animation_data: bool, has_action: bool,
                             action_is_asset: bool) -> bool {
    has_previous && has_object && has_animation_data && has_action && action_is_asset
}

/// Restore execute/modal plan: remember the pose action, switch to the
/// previous action, clear the stored one, wait one 0.001s timer tick,
/// then re-apply the pose from the remembered action.
pub const RESTORE_TIMER_SECONDS: f32 = 0.001;
pub fn restore_steps() -> Vec<&'static str> {
    vec!["pose_action = object.animation_data.action",
         "object.animation_data.action = poselib_previous_action",
         "poselib_previous_action = None",
         "event_timer_add(0.001) + modal_handler_add -> RUNNING_MODAL",
         "on TIMER: event_timer_remove, pose.apply_pose_from_action(pose_action) -> FINISHED"]
}

/// Assign-action poll/execute.
pub fn assign_action_poll(context_id_is_action: bool, has_object: bool) -> bool {
    context_id_is_action && has_object
}

/// Copy-as-asset outcome plan. The asset is saved to a temp blend
/// (path_remap NONE, fake user, compressed), the clipboard gets the
/// marker plus path, then the temporary asset is cleared and removed.
#[derive(Debug, Clone, PartialEq)]
pub enum CopyOutcome {
    Finished { clipboard: String, info: String, warn_nonzero_users: bool },
    /// Warning "No animation data found to create asset from".
    Cancelled,
}
pub fn copy_as_asset(asset_created: bool, tempdir: &str, asset_users: i32) -> CopyOutcome {
    if !asset_created { return CopyOutcome::Cancelled; }
    CopyOutcome::Finished {
        clipboard: format!("{}{}/{}", CLIPBOARD_ASSET_MARKER, tempdir,
            COPIED_ASSET_FILENAME),
        info: "Pose Asset copied, use Paste As New Asset in any Asset Browser to paste"
            .into(),
        warn_nonzero_users: asset_users > 0,
    }
}

/// Paste poll with upstream messages, cheapest checks first.
pub fn paste_poll(is_asset_browser: bool, asset_library_reference: &str,
                  clipboard: &str) -> Result<(), &'static str> {
    if !is_asset_browser {
        return Err("Current editor is not an asset browser");
    }
    if asset_library_reference != "LOCAL" {
        return Err("Asset Browser must be set to the Current File library");
    }
    if clipboard.is_empty() { return Err("Clipboard is empty"); }
    if !clipboard.starts_with(CLIPBOARD_ASSET_MARKER) {
        return Err("Clipboard does not contain an asset");
    }
    Ok(())
}

/// Paste execute plan: load assets from the clipboard path, refresh
/// the library, assign the browser catalog, activate the first asset
/// deferred. `None` assets cancels with an error report.
pub fn paste_plan(clipboard: &str, loaded_assets: &[String],
                  catalog_id: Option<&str>) -> Result<Vec<String>, &'static str> {
    if loaded_assets.is_empty() {
        return Err("Did not find any assets on clipboard");
    }
    let filepath = &clipboard[CLIPBOARD_ASSET_MARKER.len()..];
    let mut steps = vec![
        format!("load_assets_from({})", filepath),
        format!("report INFO Pasted {} assets", loaded_assets.len()),
        "asset.library_refresh()".into(),
    ];
    if let Some(catalog) = catalog_id {
        steps.push(format!("assign catalog_id {} to {} asset(s)",
            catalog, loaded_assets.len()));
        steps.push(format!("activate_asset({}, deferred=True)", loaded_assets[0]));
    }
    Ok(steps)
}

/// `PoseAssetUser.poll`: pose-mode object and an ACTION asset.
pub fn pose_asset_user_poll(has_object: bool, object_mode: &str,
                            has_asset: bool, asset_id_type: &str) -> bool {
    has_object && object_mode == "POSE" && has_asset && asset_id_type == "ACTION"
}

/// Load-and-use decision for non-local assets.
#[derive(Debug, Clone, PartialEq)]
pub enum UsePosePlan {
    UseLocal,
    LoadFromLibrary { path: String, action_name: String },
    Cancelled(String),
}
pub fn use_pose_plan(has_local_id: bool, full_library_path: &str,
                     asset_id_type: &str, asset_name: &str) -> UsePosePlan {
    if has_local_id { return UsePosePlan::UseLocal; }
    if full_library_path.is_empty() {
        return UsePosePlan::Cancelled(format!(
            "Selected asset {} could not be located inside the asset library",
            asset_name));
    }
    if asset_id_type != "ACTION" {
        return UsePosePlan::Cancelled(format!(
            "Selected asset {} is not an Action", asset_name));
    }
    UsePosePlan::LoadFromLibrary { path: full_library_path.into(),
        action_name: asset_name.into() }
}

/// Select-bones operator properties and dynamic description/message.
pub const SELECT_BONES_PROPS: &[(&str, &str, bool)] =
    &[("select", "Select", true), ("flipped", "Flipped", false)];
pub fn select_bones_description(select: bool) -> &'static str {
    if select { "Select those bones that are used in this pose" }
    else { "Deselect those bones that are used in this pose" }
}
pub fn select_bones_message(select: bool, pose_name: &str) -> String {
    if select { format!("Selected bones from {}", pose_name) }
    else { format!("Deselected bones from {}", pose_name) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paste_poll_messages() {
        assert_eq!(paste_poll(false, "LOCAL", "x"),
            Err("Current editor is not an asset browser"));
        assert_eq!(paste_poll(true, "LOCAL", ""), Err("Clipboard is empty"));
        assert!(paste_poll(true, "LOCAL", "ASSET-BLEND=/tmp/a.blend").is_ok());
    }
    #[test]
    fn copy_clipboard_marker() {
        match copy_as_asset(true, "/tmp", 0) {
            CopyOutcome::Finished { clipboard, .. } =>
                assert_eq!(clipboard, "ASSET-BLEND=/tmp/copied_asset.blend"),
            CopyOutcome::Cancelled => panic!("expected copy"),
        }
    }
}

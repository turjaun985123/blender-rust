//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy registration, context
//! access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/pose_library/gui.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 213;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy registration/context/datablock mutation omitted (descriptors, poll and logic modelled over plain data)";

/// One layout row: operator/menu idname, text, icon, property
/// assignments and whether it runs in INVOKE_DEFAULT context.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutRow {
    pub kind: &'static str,
    pub idname: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub props: Vec<(&'static str, &'static str)>,
    pub invoke_default: bool,
}

fn op(idname: &'static str, text: &'static str) -> LayoutRow {
    LayoutRow { kind: "operator", idname, text, icon: "", props: Vec::new(),
        invoke_default: false }
}
fn separator() -> LayoutRow {
    LayoutRow { kind: "separator", idname: "", text: "", icon: "",
        props: Vec::new(), invoke_default: false }
}

/// `VIEW3D_MT_pose_modify` ("Modify Pose Asset") rows.
pub const MODIFY_MENU_LABEL: &str = "Modify Pose Asset";
pub fn modify_menu_rows() -> Vec<LayoutRow> {
    ["REPLACE", "ADD", "REMOVE"].into_iter()
        .zip(["Replace", "Add Selected Bones", "Remove Selected Bones"])
        .map(|(mode, text)| {
            let mut row = op("poselib.asset_modify", text);
            row.props = vec![("mode", mode)];
            row
        }).collect()
}

/// Panel poll: pose mode only.
pub fn pose_library_panel_poll(mode: &str) -> bool { mode == "POSE" }

/// `VIEW3D_AST_pose_library` asset shelf descriptor.
pub const SHELF_SPACE_TYPE: &str = "VIEW_3D";
pub const SHELF_ACTIVATE_OPERATOR: &str = "POSELIB_OT_apply_pose_asset";
pub const SHELF_DRAG_OPERATOR: &str = "POSELIB_OT_blend_pose_asset";
pub const SHELF_DEFAULT_PREVIEW_SIZE: i32 = 64;
pub const SHELF_FILTER_ACTION: bool = true;
pub fn shelf_asset_poll(asset_id_type: &str) -> bool { asset_id_type == "ACTION" }

fn apply_blend_rows() -> Vec<LayoutRow> {
    let mut rows = Vec::new();
    for (text, flipped) in [("Apply Pose", "False"), ("Apply Pose Flipped", "True")] {
        let mut row = op("poselib.apply_pose_asset", text);
        row.props = vec![("flipped", flipped)];
        rows.push(row);
    }
    for (text, flipped) in [("Blend Pose", "False"), ("Blend Pose Flipped", "True")] {
        let mut row = op("poselib.blend_pose_asset", text);
        row.props = vec![("flipped", flipped)];
        row.invoke_default = true;
        rows.push(row);
    }
    rows.push(separator());
    for (text, select) in [("Select Pose Bones", "True"), ("Deselect Pose Bones", "False")] {
        let mut row = op("poselib.pose_asset_select_bones", text);
        row.props = vec![("select", select)];
        rows.push(row);
    }
    rows.push(separator());
    let mut adjust = op("poselib.asset_modify", "Adjust Pose Asset");
    adjust.props = vec![("mode", "ADJUST")];
    rows.push(adjust);
    rows.push(LayoutRow { kind: "menu", idname: "VIEW3D_MT_pose_modify",
        text: "", icon: "", props: Vec::new(), invoke_default: false });
    rows
}

/// Shelf context menu rows (ends with delete, separator, open blend).
pub fn shelf_context_menu_rows() -> Vec<LayoutRow> {
    let mut rows = apply_blend_rows();
    let mut delete = op("poselib.asset_delete", "");
    delete.icon = "X";
    rows.push(delete);
    rows.push(separator());
    let mut open = op("asset.open_containing_blend_file", "");
    open.icon = "FILE_BLEND";
    rows.push(open);
    rows
}

/// Asset Browser context menu extension: only for ACTION assets in an
/// asset browser; delete runs INVOKE_DEFAULT and an assign-action row
/// plus trailing separator replace the open-blend row.
pub fn asset_browser_context_menu_rows(has_asset_library_reference: bool,
                                       asset_id_type: Option<&str>)
    -> Vec<LayoutRow> {
    if !has_asset_library_reference || asset_id_type != Some("ACTION") {
        return Vec::new();
    }
    let mut rows = vec![separator()];
    rows.extend(apply_blend_rows());
    let mut delete = op("poselib.asset_delete", "");
    delete.icon = "X";
    delete.invoke_default = true;
    rows.push(delete);
    rows.push(separator());
    rows.push(op("asset.assign_action", ""));
    rows.push(separator());
    rows
}

/// `DOPESHEET_PT_asset_panel` descriptor and rows. The restore button
/// (LOOP_BACK icon, no text) appears only when its operator polls.
pub const PANEL_SPACE_TYPE: &str = "DOPESHEET_EDITOR";
pub const PANEL_REGION_TYPE: &str = "UI";
pub const PANEL_LABEL: &str = "Create Pose Asset";
pub const PANEL_CATEGORY: &str = "Action";
pub fn dopesheet_panel_rows(restore_polls: bool) -> Vec<LayoutRow> {
    let mut rows = vec![op("poselib.create_pose_asset", "")];
    if restore_polls {
        let mut restore = op("poselib.restore_previous_action", "");
        restore.icon = "LOOP_BACK";
        rows.push(restore);
    }
    let mut copy = op("poselib.copy_as_asset", "");
    copy.icon = "COPYDOWN";
    rows.push(copy);
    rows
}

/// Asset menu extension rows.
pub fn asset_menu_rows() -> Vec<LayoutRow> {
    let mut paste = op("poselib.paste_asset", "Paste Pose as New Asset");
    paste.icon = "PASTEDOWN";
    vec![separator(), paste, op("poselib.create_pose_asset", "")]
}

/// Areas refreshed when the asset library changes.
pub const REFRESH_AREA_TYPES: &[&str] = &["DOPESHEET_EDITOR", "VIEW_3D"];
pub fn areas_to_refresh(area_types: &[&str]) -> Vec<usize> {
    area_types.iter().enumerate()
        .filter(|(_, t)| REFRESH_AREA_TYPES.contains(t)).map(|(i, _)| i).collect()
}

/// Message-bus subscription descriptor.
pub const MSGBUS_KEY: (&str, &str) = ("FileAssetSelectParams", "asset_library_reference");
pub const MSGBUS_OPTIONS: &[&str] = &["PERSISTENT"];

pub const CLASSES: &[&str] = &[
    "DOPESHEET_PT_asset_panel", "VIEW3D_MT_pose_modify", "VIEW3D_AST_pose_library",
];

/// Register: classes, prepend/append menu extensions, message bus,
/// load_pre/load_post handlers (persistent). Unregister reverses the
/// menu/message-bus parts after unregistering classes; note upstream
/// does not remove the load handlers on unregister.
pub fn register_steps() -> Vec<String> {
    let mut steps: Vec<String> = CLASSES.iter()
        .map(|c| format!("register_class {}", c)).collect();
    steps.extend([
        "ASSETBROWSER_MT_context_menu.prepend(pose_library_asset_browser_context_menu)",
        "ASSETBROWSER_MT_asset.append(pose_library_asset_menu)",
        "register_message_bus()",
        "handlers.load_pre.append(_on_blendfile_load_pre)",
        "handlers.load_post.append(_on_blendfile_load_post)",
    ].into_iter().map(|s| s.to_string()));
    steps
}
pub fn unregister_steps() -> Vec<String> {
    let mut steps: Vec<String> = CLASSES.iter()
        .map(|c| format!("unregister_class {}", c)).collect();
    steps.extend([
        "unregister_message_bus()",
        "ASSETBROWSER_MT_context_menu.remove(pose_library_asset_browser_context_menu)",
        "ASSETBROWSER_MT_asset.remove(pose_library_asset_menu)",
    ].into_iter().map(|s| s.to_string()));
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menus_and_polls() {
        assert_eq!(modify_menu_rows().len(), 3);
        assert!(pose_library_panel_poll("POSE"));
        assert!(shelf_asset_poll("ACTION"));
        assert!(asset_browser_context_menu_rows(false, Some("ACTION")).is_empty());
        assert_eq!(dopesheet_panel_rows(false).len(), 2);
        assert_eq!(dopesheet_panel_rows(true).len(), 3);
    }
}

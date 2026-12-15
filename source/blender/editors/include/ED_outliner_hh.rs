//! Outliner editor: selection synchronisation, icons and searching support.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_outliner.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: selection-sync logic over stand-ins; tree UI execution recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "Base"),
    ("struct", "SpaceOutliner"),
    ("struct", "bContext"),
    ("struct", "ID"),
    ("struct", "Bone"),
    ("struct", "PointerRNA"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_outliner_collections_editor_poll", signature: "bool ED_outliner_collections_editor_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_outliner_selected_objects_get", signature: "void ED_outliner_selected_objects_get(const bContext *C, ListBaseT<LinkData> *objects)", category: "selection" },
    FunctionSpec { name: "ED_outliner_give_base_under_cursor", signature: "Base * ED_outliner_give_base_under_cursor(bContext *C, const int mval[2])", category: "editor" },
    FunctionSpec { name: "ED_outliner_give_rna_under_cursor", signature: "bool ED_outliner_give_rna_under_cursor(bContext *C, const int mval[2], PointerRNA *r_ptr)", category: "editor" },
    FunctionSpec { name: "ED_outliner_select_sync_from_object_tag", signature: "void ED_outliner_select_sync_from_object_tag(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_outliner_select_sync_from_edit_bone_tag", signature: "void ED_outliner_select_sync_from_edit_bone_tag(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_outliner_select_sync_from_pose_bone_tag", signature: "void ED_outliner_select_sync_from_pose_bone_tag(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_outliner_select_sync_from_sequence_tag", signature: "void ED_outliner_select_sync_from_sequence_tag(const bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_outliner_select_sync_from_all_tag", signature: "void ED_outliner_select_sync_from_all_tag(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_outliner_select_sync_is_dirty", signature: "bool ED_outliner_select_sync_is_dirty(const bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_outliner_select_sync_from_outliner", signature: "void ED_outliner_select_sync_from_outliner(bContext *C, SpaceOutliner *space_outliner)", category: "selection" },
    FunctionSpec { name: "ED_outliner_select_sync_flag_outliners", signature: "void ED_outliner_select_sync_flag_outliners(const bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_outliner_icon_from_id", signature: "int ED_outliner_icon_from_id(const ID &id)", category: "editor" },
    FunctionSpec { name: "ED_outliner_support_searching", signature: "bool ED_outliner_support_searching(const SpaceOutliner *space_outliner)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlinerSyncSource { Object, EditBone, PoseBone, Sequence, All }
#[derive(Clone, Debug, Default)]
pub struct OutlinerSyncState { pub dirty: [bool; 5] }
impl OutlinerSyncState {
    fn slot(source: OutlinerSyncSource) -> usize {
        match source { OutlinerSyncSource::Object => 0, OutlinerSyncSource::EditBone => 1,
            OutlinerSyncSource::PoseBone => 2, OutlinerSyncSource::Sequence => 3,
            OutlinerSyncSource::All => 4 }
    }
    pub fn tag(&mut self, source: OutlinerSyncSource) {
        if source == OutlinerSyncSource::All { self.dirty = [true; 5]; }
        else { self.dirty[Self::slot(source)] = true; }
    }
    pub fn is_dirty(&self) -> bool { self.dirty.iter().any(|d| *d) }
    pub fn sync_from_outliner(&mut self) -> Vec<HostAction> {
        let actions = self.dirty.iter().enumerate().filter(|(_, d)| **d)
            .map(|_| HostAction::TagUpdate("outliner_selection")).collect();
        self.dirty = [false; 5];
        actions
    }
}
pub fn icon_from_id_type(id_type: &str) -> &'static str {
    match id_type { "OB" => "OBJECT_DATA", "ME" => "MESH_DATA", "CU" => "CURVE_DATA",
        "CA" => "CAMERA_DATA", "LA" => "LIGHT_DATA", "AR" => "ARMATURE_DATA",
        "MA" => "MATERIAL", "TE" => "TEXTURE", "IM" => "IMAGE_DATA",
        "AC" => "ACTION", "SC" => "SCENE_DATA", "WO" => "WORLD", _ => "DOT" }
}
pub fn support_searching(display_mode: &str) -> bool {
    matches!(display_mode, "VIEW_LAYER" | "SCENES" | "DATA_API" | "LIBRARIES"
        | "ORPHAN_DATA" | "BLENDER_FILE")
}
#[derive(Clone, Debug)]
pub struct OutlinerRow { pub name: String, pub id_type: String, pub depth: usize,
    pub selected: bool, pub object_name: Option<String> }
pub fn selected_objects(rows: &[OutlinerRow]) -> Vec<&str> {
    rows.iter().filter(|r| r.selected)
        .filter_map(|r| r.object_name.as_deref()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_outliner_collections_editor_poll").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}

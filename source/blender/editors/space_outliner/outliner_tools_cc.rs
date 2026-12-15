//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/outliner_tools.cc`.
//!
//! Outliner context-menu operators: definition table, enum items, poll rules and operation dispatch over selected elements.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_tools.cc";
pub const ORIGINAL_LINES: u32 = 4109;
pub const STATUS: &str = "written-partial: operator exec bodies modelled over stand-in selection/ID records; no DNA/RNA/depsgraph/menu UI";
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;
/// DNA tree-store element type `TSE_ID_BASE`.
pub const TSE_ID_BASE: i16 = 36;
/// DNA tree-store element type `TSE_CONSTRAINT`.
pub const TSE_CONSTRAINT: i16 = 8;
/// DNA tree-store element type `TSE_MODIFIER`.
pub const TSE_MODIFIER: i16 = 10;
/// DNA tree-store element type `TSE_ANIM_DATA`.
pub const TSE_ANIM_DATA: i16 = 15;

/// Stand-in for a legacy outliner tree element: display name, tree-store
/// type, optional icon name, open/selected state and owned children.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub name: String,
    pub element_type: i16,
    pub icon: Option<&'static str>,
    pub closed: bool,
    pub selected: bool,
    pub index: i64,
    pub children: Vec<TreeNode>,
}
impl TreeNode {
    pub fn new(name: impl Into<String>, element_type: i16) -> Self {
        Self { name: name.into(), element_type, icon: None, closed: false, selected: false, index: 0, children: Vec::new() }
    }
    pub fn with_icon(mut self, icon: &'static str) -> Self { self.icon = Some(icon); self }
    pub fn with_index(mut self, index: i64) -> Self { self.index = index; self }
    pub fn add(&mut self, child: TreeNode) { self.children.push(child); }
    /// Total nodes in this subtree, including self.
    pub fn count_recursive(&self) -> usize {
        1 + self.children.iter().map(|c| c.count_recursive()).sum::<usize>()
    }
    pub fn find_child(&self, name: &str) -> Option<&TreeNode> {
        self.children.iter().find(|c| c.name == name)
    }
    /// Slash-joined path of names from this node down to `target`, if present.
    pub fn path_to(&self, target: &str) -> Option<String> {
        if self.name == target { return Some(self.name.clone()); }
        for c in &self.children {
            if let Some(p) = c.path_to(target) { return Some(format!("{}/{}", self.name, p)); }
        }
        None
    }
}
/// Tree-store flag: element is collapsed.
pub const TSE_CLOSED: i16 = 1 << 0;
/// Tree-store flag: element is selected.
pub const TSE_SELECTED: i16 = 1 << 1;
/// Whether a tree-store type carries a real ID pointer (DNA rule).
pub fn tse_is_real_id(element_type: i16) -> bool {
    !matches!(element_type, 1 | 33 | 16 | 26 | 27 | 28 | 30 | 31 | 32 | 36 | 37 | 47)
}

/// One enum property item: identifier, icon name and label.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem { pub identifier: &'static str, pub icon: &'static str, pub label: &'static str }
/// One operator property.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorProperty { pub kind: &'static str, pub identifier: &'static str }
/// Operator definition mirroring the registered type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub register_undo: bool,
    pub invoke: &'static str,
    pub properties: &'static [OperatorProperty],
}
pub const PROP_LIB_OP_SELECTION_SET: &[EnumItem] = &[
    EnumItem { identifier: "SELECTED", icon: "0", label: "Selected" },
    EnumItem { identifier: "CONTENT", icon: "0", label: "Content" },
    EnumItem { identifier: "SELECTED_AND_CONTENT", icon: "0", label: "Selected & Content" },
];
pub const PROP_SCENE_OP_TYPES: &[EnumItem] = &[
    EnumItem { identifier: "DELETE", icon: "ICON_X", label: "Delete" },
];
pub const PROP_LIBOVERRIDE_OP_TYPES: &[EnumItem] = &[
    EnumItem { identifier: "OVERRIDE_LIBRARY_CREATE_HIERARCHY", icon: "0", label: "Make" },
    EnumItem { identifier: "OVERRIDE_LIBRARY_RESET", icon: "0", label: "Reset" },
    EnumItem { identifier: "OVERRIDE_LIBRARY_CLEAR_SINGLE", icon: "0", label: "Clear" },
];
pub const PROP_LIBOVERRIDE_TROUBLESHOOT_OP_TYPES: &[EnumItem] = &[
    EnumItem { identifier: "OVERRIDE_LIBRARY_RESYNC_HIERARCHY", icon: "0", label: "Resync" },
    EnumItem { identifier: "OVERRIDE_LIBRARY_RESYNC_HIERARCHY_ENFORCE", icon: "0", label: "Resync Enforce" },
    EnumItem { identifier: "OVERRIDE_LIBRARY_DELETE_HIERARCHY", icon: "0", label: "Delete" },
];
pub const PROP_OBJECT_OP_TYPES: &[EnumItem] = &[
    EnumItem { identifier: "SELECT", icon: "ICON_RESTRICT_SELECT_OFF", label: "Select" },
    EnumItem { identifier: "DESELECT", icon: "0", label: "Deselect" },
    EnumItem { identifier: "SELECT_HIERARCHY", icon: "0", label: "Select Hierarchy" },
    EnumItem { identifier: "REMAP", icon: "0", label: "Remap Users" },
    EnumItem { identifier: "RENAME", icon: "0", label: "Rename" },
];
pub const PROP_ID_OP_TYPES: &[EnumItem] = &[
    EnumItem { identifier: "UNLINK", icon: "0", label: "Unlink" },
    EnumItem { identifier: "LOCAL", icon: "0", label: "Make Local" },
    EnumItem { identifier: "SINGLE", icon: "0", label: "Make Single User" },
    EnumItem { identifier: "DELETE", icon: "ICON_X", label: "Delete" },
    EnumItem { identifier: "REMAP", icon: "0", label: "Remap Users" },
    EnumItem { identifier: "COPY", icon: "ICON_COPYDOWN", label: "Copy" },
    EnumItem { identifier: "PASTE", icon: "ICON_PASTEDOWN", label: "Paste" },
    EnumItem { identifier: "ADD_FAKE", icon: "0", label: "Add Fake User" },
    EnumItem { identifier: "CLEAR_FAKE", icon: "0", label: "Clear Fake User" },
    EnumItem { identifier: "RENAME", icon: "0", label: "Rename" },
    EnumItem { identifier: "SELECT_LINKED", icon: "0", label: "Select Linked" },
    EnumItem { identifier: "PACK", icon: "ICON_PACKAGE", label: "Pack" },
];
pub const OUTLINER_LIB_OP_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { identifier: "DELETE", icon: "ICON_X", label: "Delete" },
    EnumItem { identifier: "RELOCATE", icon: "0", label: "Relocate" },
    EnumItem { identifier: "RELOAD", icon: "ICON_FILE_REFRESH", label: "Reload" },
];
pub const PROP_ANIMDATA_OP_TYPES: &[EnumItem] = &[
    EnumItem { identifier: "CLEAR_ANIMDATA", icon: "0", label: "Clear Animation Data" },
    EnumItem { identifier: "SET_ACT", icon: "0", label: "Set Action" },
    EnumItem { identifier: "CLEAR_ACT", icon: "0", label: "Unlink Action" },
    EnumItem { identifier: "REFRESH_DRIVERS", icon: "0", label: "Refresh Drivers" },
    EnumItem { identifier: "CLEAR_DRIVERS", icon: "0", label: "Clear Drivers" },
];
pub const PROP_CONSTRAINT_OP_TYPES: &[EnumItem] = &[
    EnumItem { identifier: "ENABLE", icon: "ICON_HIDE_OFF", label: "Enable" },
    EnumItem { identifier: "DISABLE", icon: "ICON_HIDE_ON", label: "Disable" },
    EnumItem { identifier: "DELETE", icon: "ICON_X", label: "Delete" },
];
pub const PROP_MODIFIER_OP_TYPES: &[EnumItem] = &[
    EnumItem { identifier: "APPLY", icon: "ICON_CHECKMARK", label: "Apply" },
    EnumItem { identifier: "DELETE", icon: "ICON_X", label: "Delete" },
    EnumItem { identifier: "TOGVIS", icon: "ICON_RESTRICT_VIEW_OFF", label: "Toggle Viewport Use" },
    EnumItem { identifier: "TOGREN", icon: "ICON_RESTRICT_RENDER_OFF", label: "Toggle Render Use" },
];
pub const OPTYPE_SEL_AND_HIDE: &[EnumItem] = &[
    EnumItem { identifier: "SELECT", icon: "0", label: "Select" },
    EnumItem { identifier: "DESELECT", icon: "0", label: "Deselect" },
    EnumItem { identifier: "HIDE", icon: "0", label: "Hide" },
    EnumItem { identifier: "UNHIDE", icon: "0", label: "Unhide" },
    EnumItem { identifier: "SELECT_LINKED", icon: "0", label: "Select Linked" },
];
pub const OPTYPE_SEL_LINKED: &[EnumItem] = &[
    EnumItem { identifier: "SELECT_LINKED", icon: "0", label: "Select Linked" },
];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OUTLINER_OT_scene_operation", name: "Outliner Scene Operation", description: "Context menu for scene operations", poll: "ED_operator_outliner_active", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }] },
    OperatorDef { idname: "OUTLINER_OT_liboverride_operation", name: "Outliner Library Override Operation", description: "Create, reset or clear library override hierarchies", poll: "outliner_liboverride_operation_poll", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }, OperatorProperty { kind: "enum", identifier: "selection_set" }] },
    OperatorDef { idname: "OUTLINER_OT_liboverride_troubleshoot_operation", name: "Outliner Library Override Troubleshoot Operation", description: "Advanced operations over library override to help fix broken hierarchies", poll: "outliner_liboverride_operation_poll", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }, OperatorProperty { kind: "enum", identifier: "selection_set" }] },
    OperatorDef { idname: "OUTLINER_OT_liboverride_property_remove", name: "Outliner Library Override Property Remove", description: "Remove the selected library override properties, and reset the relevant data to the linked ", poll: "outliner_liboverride_property_remove_poll", register_undo: true, invoke: "none", properties: &[] },
    OperatorDef { idname: "OUTLINER_OT_object_operation", name: "Outliner Object Operation", description: "", poll: "ED_operator_outliner_active", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }] },
    OperatorDef { idname: "OUTLINER_OT_delete", name: "Delete", description: "Delete selected objects and collections", poll: "ED_operator_outliner_active", register_undo: true, invoke: "none", properties: &[OperatorProperty { kind: "bool", identifier: "hierarchy" }] },
    OperatorDef { idname: "OUTLINER_OT_pack_data", name: "Pack ID Data", description: "Embed selected data-blocks into the .blend file", poll: "ED_operator_outliner_active", register_undo: true, invoke: "none", properties: &[] },
    OperatorDef { idname: "OUTLINER_OT_id_operation", name: "Outliner ID Data Operation", description: "General data-block management operations", poll: "outliner_operation_tree_element_poll", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }] },
    OperatorDef { idname: "OUTLINER_OT_lib_operation", name: "Outliner Library Operation", description: "", poll: "outliner_operation_tree_element_poll", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }] },
    OperatorDef { idname: "OUTLINER_OT_action_set", name: "Outliner Set Action", description: "Change the active action used", poll: "outliner_operation_tree_element_poll", register_undo: true, invoke: "enum_search", properties: &[OperatorProperty { kind: "enum", identifier: "action" }] },
    OperatorDef { idname: "OUTLINER_OT_animdata_operation", name: "Outliner Animation Data Operation", description: "", poll: "outliner_operation_tree_element_poll", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }] },
    OperatorDef { idname: "OUTLINER_OT_constraint_operation", name: "Outliner Constraint Operation", description: "", poll: "ED_operator_outliner_active", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }] },
    OperatorDef { idname: "OUTLINER_OT_modifier_operation", name: "Outliner Modifier Operation", description: "", poll: "ED_operator_outliner_active", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }] },
    OperatorDef { idname: "OUTLINER_OT_data_operation", name: "Outliner Data Operation", description: "", poll: "outliner_data_operation_poll", register_undo: false, invoke: "menu", properties: &[OperatorProperty { kind: "enum", identifier: "type" }] },
    OperatorDef { idname: "OUTLINER_OT_operation", name: "Context Menu", description: "Context menu for item operations", poll: "ED_operator_region_outliner_active", register_undo: false, invoke: "custom", properties: &[] },
];

pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}
/// Element categories the context menu dispatches on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementCategory {
    Scene, Library, IdData, AnimData, Constraint, Modifier, Object, Data, Other,
}
/// Which operator the generic context menu forwards to per category.
pub fn operation_operator_for(category: ElementCategory) -> &'static str {
    match category {
        ElementCategory::Scene => "OUTLINER_OT_scene_operation",
        ElementCategory::Library => "OUTLINER_OT_lib_operation",
        ElementCategory::IdData => "OUTLINER_OT_id_operation",
        ElementCategory::AnimData => "OUTLINER_OT_animdata_operation",
        ElementCategory::Constraint => "OUTLINER_OT_constraint_operation",
        ElementCategory::Modifier => "OUTLINER_OT_modifier_operation",
        ElementCategory::Object => "OUTLINER_OT_object_operation",
        ElementCategory::Data | ElementCategory::Other => "OUTLINER_OT_data_operation",
    }
}
/// Stand-in selected element / data-block record.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectedItem {
    pub name: String,
    pub category: ElementCategory,
    pub users: i32,
    pub has_fake_user: bool,
    pub is_linked: bool,
    pub is_packed: bool,
    pub enabled: bool,
    pub visible: bool,
}
impl SelectedItem {
    pub fn new(name: impl Into<String>, category: ElementCategory) -> Self {
        Self { name: name.into(), category, users: 1, has_fake_user: false,
               is_linked: false, is_packed: false, enabled: true, visible: true }
    }
}
/// Outcome of applying an operation to the selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperationReport {
    pub affected: Vec<String>,
    pub removed: Vec<String>,
    pub cancelled: bool,
}
/// Poll: tree-element operators need an active outliner element;
/// region operators need an active outliner region.
pub fn poll_passes(poll: &str, has_active_element: bool, has_active_region: bool) -> bool {
    match poll {
        "ED_operator_outliner_active" | "outliner_operation_tree_element_poll"
        | "outliner_liboverride_operation_poll" | "outliner_liboverride_property_remove_poll"
        | "outliner_data_operation_poll" => has_active_element,
        "ED_operator_region_outliner_active" => has_active_region,
        _ => has_active_region,
    }
}
/// Apply an ID operation identifier to selected items in place.
pub fn apply_id_operation(items: &mut Vec<SelectedItem>, operation: &str) -> OperationReport {
    let mut report = OperationReport::default();
    match operation {
        "DELETE" | "UNLINK" => {
            report.removed = items.iter().map(|i| i.name.clone()).collect();
            items.clear();
        }
        "ADD_FAKE" => for i in items.iter_mut() { i.has_fake_user = true; report.affected.push(i.name.clone()); },
        "CLEAR_FAKE" => for i in items.iter_mut() { i.has_fake_user = false; report.affected.push(i.name.clone()); },
        "LOCAL" => for i in items.iter_mut() { if i.is_linked { i.is_linked = false; report.affected.push(i.name.clone()); } },
        "PACK" => for i in items.iter_mut() { i.is_packed = true; report.affected.push(i.name.clone()); },
        "SINGLE" => for i in items.iter_mut() { if i.users > 1 { i.users = 1; report.affected.push(i.name.clone()); } },
        _ => report.cancelled = true,
    }
    report
}
/// Apply object/data selection operations.
pub fn apply_selection_operation(items: &mut [SelectedItem], operation: &str) -> OperationReport {
    let mut report = OperationReport::default();
    match operation {
        "SELECT" => for i in items.iter_mut() { i.enabled = true; report.affected.push(i.name.clone()); },
        "DESELECT" => for i in items.iter_mut() { i.enabled = false; report.affected.push(i.name.clone()); },
        "HIDE" => for i in items.iter_mut() { i.visible = false; report.affected.push(i.name.clone()); },
        "UNHIDE" => for i in items.iter_mut() { i.visible = true; report.affected.push(i.name.clone()); },
        _ => report.cancelled = true,
    }
    report
}
/// Delete removes selected objects/collections; with hierarchy set,
/// children (names prefixed by a selected parent path) go too.
pub fn apply_delete(items: &mut Vec<SelectedItem>, hierarchy: bool) -> OperationReport {
    let mut report = OperationReport::default();
    let selected: Vec<String> = items.iter().filter(|i| i.enabled).map(|i| i.name.clone()).collect();
    items.retain(|i| {
        let child_of_selected = hierarchy && selected.iter().any(|s| i.name.starts_with(&format!("{}/", s)));
        let remove = i.enabled || child_of_selected;
        if remove { report.removed.push(i.name.clone()); }
        !remove
    });
    report
}
/// Constraint/modifier enable-disable style toggles.
pub fn apply_toggle_operation(items: &mut [SelectedItem], operation: &str) -> OperationReport {
    let mut report = OperationReport::default();
    match operation {
        "ENABLE" => for i in items.iter_mut() { i.enabled = true; report.affected.push(i.name.clone()); },
        "DISABLE" => for i in items.iter_mut() { i.enabled = false; report.affected.push(i.name.clone()); },
        "TOGVIS" | "TOGREN" => for i in items.iter_mut() { i.visible = !i.visible; report.affected.push(i.name.clone()); },
        _ => report.cancelled = true,
    }
    report
}
/// Enum identifiers offered for an operator's `type` property, where the
/// items are static (dynamic item functions return an empty slice).
pub fn static_type_items(idname: &str) -> &'static [EnumItem] {
    match idname {
        "OUTLINER_OT_scene_operation" => PROP_SCENE_OP_TYPES,
        "OUTLINER_OT_object_operation" => PROP_OBJECT_OP_TYPES,
        "OUTLINER_OT_lib_operation" => OUTLINER_LIB_OP_TYPE_ITEMS,
        "OUTLINER_OT_animdata_operation" => PROP_ANIMDATA_OP_TYPES,
        "OUTLINER_OT_constraint_operation" => PROP_CONSTRAINT_OP_TYPES,
        "OUTLINER_OT_modifier_operation" => PROP_MODIFIER_OP_TYPES,
        _ => &[],
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operator_table_complete() {
        assert_eq!(OPERATORS.len(), 15);
        let del = operator_by_idname("OUTLINER_OT_delete").unwrap();
        assert!(del.register_undo);
        assert_eq!(del.properties[0].identifier, "hierarchy");
        assert!(operator_by_idname("OUTLINER_OT_operation").is_some());
    }
    #[test]
    fn enum_items_present() {
        assert!(PROP_ID_OP_TYPES.iter().any(|i| i.identifier == "ADD_FAKE"));
        assert_eq!(static_type_items("OUTLINER_OT_scene_operation")[0].identifier, "DELETE");
    }
    #[test]
    fn id_operations() {
        let mut items = vec![SelectedItem::new("Cube", ElementCategory::IdData)];
        let r = apply_id_operation(&mut items, "ADD_FAKE");
        assert!(items[0].has_fake_user && r.affected.len() == 1);
        let r = apply_id_operation(&mut items, "DELETE");
        assert!(items.is_empty() && r.removed.len() == 1);
    }
    #[test]
    fn dispatch_and_poll() {
        assert_eq!(operation_operator_for(ElementCategory::Scene), "OUTLINER_OT_scene_operation");
        assert!(poll_passes("ED_operator_outliner_active", true, false));
        assert!(!poll_passes("ED_operator_outliner_active", false, true));
    }
}

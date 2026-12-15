//! Rust equivalent of Blender's outliner operator registration.
//!
//! The upstream unit only registers operator types defined in sibling
//! outliner modules and ensures the "Outliner" keymap exists. This
//! self-contained version models that registry explicitly: registration
//! order is preserved, duplicate registration is rejected, and the keymap
//! identity (space type / region type) is recorded as data.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_ops.cc";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written";

/// Space type value for the outliner (`SPACE_OUTLINER` in DNA screen types).
pub const SPACE_OUTLINER: i32 = 3;
/// Region type value for a main window region (`RGN_TYPE_WINDOW`).
pub const RGN_TYPE_WINDOW: i32 = 0;
/// Keymap name ensured by registration.
pub const OUTLINER_KEYMAP_NAME: &str = "Outliner";

/// Which sibling module defines an operator. Grouping mirrors the blocks
/// in the upstream registration sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperatorGroup {
    Core,
    View,
    SelectionAndFilter,
    Animation,
    Orphans,
    DragDrop,
    Collections,
}

/// One registered operator type: its RNA idname plus defining group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OperatorTypeDef {
    pub idname: &'static str,
    pub group: OperatorGroup,
}

const fn def(idname: &'static str, group: OperatorGroup) -> OperatorTypeDef {
    OperatorTypeDef { idname, group }
}

use OperatorGroup as G;

/// Every operator type registered by the outliner, in upstream order.
/// Idnames were verified against the `ot->idname` assignments in the
/// defining modules (edit, select, tools, drag-drop, collections).
pub const OPERATOR_TYPES: &[OperatorTypeDef] = &[
    def("OUTLINER_OT_highlight_update", G::Core),
    def("OUTLINER_OT_item_activate", G::Core),
    def("OUTLINER_OT_select_box", G::Core),
    def("OUTLINER_OT_select_walk", G::Core),
    def("OUTLINER_OT_item_openclose", G::Core),
    def("OUTLINER_OT_item_rename", G::Core),
    def("OUTLINER_OT_item_drag_drop", G::Core),
    def("OUTLINER_OT_operation", G::Core),
    def("OUTLINER_OT_scene_operation", G::Core),
    def("OUTLINER_OT_object_operation", G::Core),
    def("OUTLINER_OT_lib_operation", G::Core),
    def("OUTLINER_OT_lib_relocate", G::Core),
    def("OUTLINER_OT_liboverride_operation", G::Core),
    def("OUTLINER_OT_liboverride_troubleshoot_operation", G::Core),
    def("OUTLINER_OT_liboverride_property_remove", G::Core),
    def("OUTLINER_OT_id_operation", G::Core),
    def("OUTLINER_OT_id_delete", G::Core),
    def("OUTLINER_OT_pack_data", G::Core),
    def("OUTLINER_OT_id_remap", G::Core),
    def("OUTLINER_OT_id_linked_relocate", G::Core),
    def("OUTLINER_OT_id_copy", G::Core),
    def("OUTLINER_OT_id_paste", G::Core),
    def("OUTLINER_OT_data_operation", G::Core),
    def("OUTLINER_OT_animdata_operation", G::Core),
    def("OUTLINER_OT_action_set", G::Core),
    def("OUTLINER_OT_constraint_operation", G::Core),
    def("OUTLINER_OT_modifier_operation", G::Core),
    def("OUTLINER_OT_delete", G::Core),
    def("OUTLINER_OT_show_one_level", G::View),
    def("OUTLINER_OT_show_active", G::View),
    def("OUTLINER_OT_show_hierarchy", G::View),
    def("OUTLINER_OT_scroll_page", G::View),
    def("OUTLINER_OT_select_all", G::SelectionAndFilter),
    def("OUTLINER_OT_expanded_toggle", G::SelectionAndFilter),
    def("OUTLINER_OT_start_filter", G::SelectionAndFilter),
    def("OUTLINER_OT_clear_filter", G::SelectionAndFilter),
    def("OUTLINER_OT_keyingset_add_selected", G::Animation),
    def("OUTLINER_OT_keyingset_remove_selected", G::Animation),
    def("OUTLINER_OT_drivers_add_selected", G::Animation),
    def("OUTLINER_OT_drivers_delete_selected", G::Animation),
    def("OUTLINER_OT_orphans_purge", G::Orphans),
    def("OUTLINER_OT_orphans_manage", G::Orphans),
    def("OUTLINER_OT_parent_drop", G::DragDrop),
    def("OUTLINER_OT_parent_clear", G::DragDrop),
    def("OUTLINER_OT_scene_drop", G::DragDrop),
    def("OUTLINER_OT_material_drop", G::DragDrop),
    def("OUTLINER_OT_datastack_drop", G::DragDrop),
    def("OUTLINER_OT_collection_drop", G::DragDrop),
    def("OUTLINER_OT_collection_new", G::Collections),
    def("OUTLINER_OT_collection_duplicate_linked", G::Collections),
    def("OUTLINER_OT_collection_duplicate", G::Collections),
    def("OUTLINER_OT_collection_hierarchy_delete", G::Collections),
    def("OUTLINER_OT_collection_objects_select", G::Collections),
    def("OUTLINER_OT_collection_objects_deselect", G::Collections),
    def("OUTLINER_OT_collection_link", G::Collections),
    def("OUTLINER_OT_collection_instance", G::Collections),
    def("OUTLINER_OT_collection_exclude_set", G::Collections),
    def("OUTLINER_OT_collection_exclude_clear", G::Collections),
    def("OUTLINER_OT_collection_holdout_set", G::Collections),
    def("OUTLINER_OT_collection_holdout_clear", G::Collections),
    def("OUTLINER_OT_collection_indirect_only_set", G::Collections),
    def("OUTLINER_OT_collection_indirect_only_clear", G::Collections),
    def("OUTLINER_OT_collection_isolate", G::Collections),
    def("OUTLINER_OT_collection_disable", G::Collections),
    def("OUTLINER_OT_collection_enable", G::Collections),
    def("OUTLINER_OT_collection_hide", G::Collections),
    def("OUTLINER_OT_collection_show", G::Collections),
    def("OUTLINER_OT_collection_disable_render", G::Collections),
    def("OUTLINER_OT_collection_enable_render", G::Collections),
    def("OUTLINER_OT_collection_hide_inside", G::Collections),
    def("OUTLINER_OT_collection_show_inside", G::Collections),
    def("OUTLINER_OT_hide", G::Collections),
    def("OUTLINER_OT_unhide_all", G::Collections),
    def("OUTLINER_OT_collection_color_tag_set", G::Collections),
];

/// Stand-in for the window-manager operator registry.
#[derive(Clone, Debug, Default)]
pub struct OperatorRegistry {
    registered: Vec<OperatorTypeDef>,
}

impl OperatorRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append one operator type. Returns false (and changes nothing) if
    /// the idname is already registered, matching the expectation that
    /// each type is appended exactly once during startup.
    pub fn append(&mut self, def: OperatorTypeDef) -> bool {
        if self.find(def.idname).is_some() {
            return false;
        }
        self.registered.push(def);
        true
    }

    pub fn find(&self, idname: &str) -> Option<&OperatorTypeDef> {
        self.registered.iter().find(|d| d.idname == idname)
    }

    pub fn len(&self) -> usize {
        self.registered.len()
    }

    pub fn is_empty(&self) -> bool {
        self.registered.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &OperatorTypeDef> {
        self.registered.iter()
    }

    pub fn count_in_group(&self, group: OperatorGroup) -> usize {
        self.registered.iter().filter(|d| d.group == group).count()
    }
}

/// Register all outliner operator types, in order.
/// Returns how many were newly added (74 on a fresh registry).
pub fn outliner_operatortypes(registry: &mut OperatorRegistry) -> usize {
    OPERATOR_TYPES.iter().filter(|d| registry.append(**d)).count()
}

/// Stand-in for a key configuration: the set of ensured keymaps.
#[derive(Clone, Debug, Default)]
pub struct KeyConfig {
    keymaps: Vec<KeymapDef>,
}

/// Identity of an ensured keymap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeymapDef {
    pub name: &'static str,
    pub space_type: i32,
    pub region_type: i32,
}

impl KeyConfig {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ensure a keymap exists, creating it on first request.
    /// Returns true when a new keymap was created.
    pub fn ensure(&mut self, name: &'static str, space_type: i32, region_type: i32) -> bool {
        let def = KeymapDef { name, space_type, region_type };
        if self.keymaps.contains(&def) {
            return false;
        }
        self.keymaps.push(def);
        true
    }

    pub fn keymaps(&self) -> &[KeymapDef] {
        &self.keymaps
    }
}

/// Ensure the outliner keymap in the given key configuration.
/// The keymap itself carries no bindings here; bindings come from the
/// keyconfig presets, exactly as upstream only ensures its existence.
pub fn outliner_keymap(keyconf: &mut KeyConfig) -> bool {
    keyconf.ensure(OUTLINER_KEYMAP_NAME, SPACE_OUTLINER, RGN_TYPE_WINDOW)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_all_operators_once() {
        let mut reg = OperatorRegistry::new();
        assert_eq!(outliner_operatortypes(&mut reg), 74);
        assert_eq!(reg.len(), 74);
        // Second registration is a no-op rather than a duplicate.
        assert_eq!(outliner_operatortypes(&mut reg), 0);
        assert_eq!(reg.len(), 74);
    }

    #[test]
    fn order_and_groups_are_preserved() {
        let mut reg = OperatorRegistry::new();
        outliner_operatortypes(&mut reg);
        let names: Vec<_> = reg.iter().map(|d| d.idname).collect();
        assert_eq!(names.first(), Some(&"OUTLINER_OT_highlight_update"));
        assert_eq!(names.last(), Some(&"OUTLINER_OT_collection_color_tag_set"));
        assert_eq!(reg.count_in_group(OperatorGroup::Collections), 26);
        assert_eq!(reg.count_in_group(OperatorGroup::DragDrop), 6);
        assert!(reg.find("OUTLINER_OT_select_walk").is_some());
        assert!(reg.find("OUTLINER_OT_nope").is_none());
    }

    #[test]
    fn idnames_are_unique_and_prefixed() {
        for (i, a) in OPERATOR_TYPES.iter().enumerate() {
            assert!(a.idname.starts_with("OUTLINER_OT_"), "{}", a.idname);
            assert!(OPERATOR_TYPES[..i].iter().all(|b| b.idname != a.idname));
        }
    }

    #[test]
    fn keymap_is_ensured_once() {
        let mut kc = KeyConfig::new();
        assert!(outliner_keymap(&mut kc));
        assert!(!outliner_keymap(&mut kc));
        assert_eq!(kc.keymaps().len(), 1);
        assert_eq!(kc.keymaps()[0].name, "Outliner");
        assert_eq!(kc.keymaps()[0].region_type, RGN_TYPE_WINDOW);
    }
}

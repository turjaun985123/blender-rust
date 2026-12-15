//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Node Wrangler operator registration.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy class registration omitted (operator module and class registration tables modelled as data)";

/// Operator modules imported (star imports) in original order.
pub const OPERATOR_MODULES: &[&str] = &[
    "add_image_sequence", "add_principled_setup", "add_reroutes",
    "add_texture_setup", "align_selected", "batch_change",
    "center_selected", "change_factor", "copy_label", "copy_settings",
    "delete_unused", "detach_outputs", "labels_clear", "labels_modify",
    "lazy_connect", "lazy_mix", "link_active_to_selected",
    "link_to_output", "merge_selected", "reload_images",
    "reset_backdrop", "reset_selected", "save_viewer_image",
    "select_hierarchy", "swap_links",
];

/// Classes registered, in order; unregistration is the reverse.
pub const CLASSES: &[&str] = &[
    "NODE_OT_add_image_sequence",
    "NODE_OT_add_principled_setup",
    "NODE_OT_add_reroutes",
    "NODE_OT_add_texture_setup",
    "NODE_OT_align_selected",
    "NODE_OT_batch_change",
    "NODE_OT_center_selected",
    "NODE_OT_change_factor",
    "NODE_OT_copy_label",
    "NODE_OT_copy_settings",
    "NODE_OT_delete_unused",
    "NODE_OT_detach_outputs",
    "NODE_OT_labels_clear",
    "NODE_OT_labels_modify",
    "NODE_OT_lazy_connect",
    "NODE_OT_lazy_mix",
    "NODE_OT_link_active_to_selected",
    "NODE_OT_link_to_output",
    "NODE_OT_merge_selected",
    "NODE_OT_reload_images",
    "NODE_OT_reset_backdrop",
    "NODE_OT_reset_selected",
    "NODE_OT_save_viewer_image",
    "NODE_OT_select_hierarchy",
    "NODE_OT_swap_links",
    "NODE_OT_lazy_connect_call_inputs_menu",
    "NODE_OT_lazy_connect_make_link",
    "NODE_MT_lazy_connect_outputs",
    "NODE_MT_lazy_connect_inputs",
];

pub fn unregister_order() -> Vec<&'static str> {
    CLASSES.iter().rev().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn class_table() {
        assert_eq!(CLASSES.len(), 29);
        assert_eq!(OPERATOR_MODULES.len(), 25);
        assert_eq!(unregister_order()[0], "NODE_MT_lazy_connect_inputs");
    }
}

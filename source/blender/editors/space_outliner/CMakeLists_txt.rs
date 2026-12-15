// Rust conversion of Blender `space_outliner/CMakeLists.txt`: build
// manifest for the `bf_editor_space_outliner` library (include dirs,
// sources, link libraries, RNA dependency). Data only; no build logic.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "bf_editor_space_outliner";
pub const DEPENDENCIES: &[&str] = &["bf_rna"];
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../blenfont",
    "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SOURCES: &[&str] = &[
    "outliner_collections.cc",
    "outliner_context.cc",
    "outliner_dragdrop.cc",
    "outliner_draw.cc",
    "outliner_edit.cc",
    "outliner_ops.cc",
    "outliner_query.cc",
    "outliner_select.cc",
    "outliner_sync.cc",
    "outliner_tools.cc",
    "outliner_tree.cc",
    "outliner_utils.cc",
    "space_outliner.cc",
    "tree/common.cc",
    "tree/tree_display.cc",
    "tree/tree_display_data.cc",
    "tree/tree_display_libraries.cc",
    "tree/tree_display_orphaned.cc",
    "tree/tree_display_override_library_hierarchies.cc",
    "tree/tree_display_override_library_properties.cc",
    "tree/tree_display_scenes.cc",
    "tree/tree_display_sequencer.cc",
    "tree/tree_display_view_layer.cc",
    "tree/tree_element.cc",
    "tree/tree_element_action_slot.cc",
    "tree/tree_element_anim_data.cc",
    "tree/tree_element_bone.cc",
    "tree/tree_element_bone_collection.cc",
    "tree/tree_element_collection.cc",
    "tree/tree_element_constraint.cc",
    "tree/tree_element_defgroup.cc",
    "tree/tree_element_driver.cc",
    "tree/tree_element_edit_bone.cc",
    "tree/tree_element_gpencil_effect.cc",
    "tree/tree_element_gpencil_layer.cc",
    "tree/tree_element_grease_pencil_node.cc",
    "tree/tree_element_id.cc",
    "tree/tree_element_id_action.cc",
    "tree/tree_element_id_armature.cc",
    "tree/tree_element_id_base.cc",
    "tree/tree_element_id_collection.cc",
    "tree/tree_element_id_curve.cc",
    "tree/tree_element_id_gpencil_legacy.cc",
    "tree/tree_element_id_grease_pencil.cc",
    "tree/tree_element_id_library.cc",
    "tree/tree_element_id_linestyle.cc",
    "tree/tree_element_id_mesh.cc",
    "tree/tree_element_id_metaball.cc",
    "tree/tree_element_id_object.cc",
    "tree/tree_element_id_scene.cc",
    "tree/tree_element_id_texture.cc",
    "tree/tree_element_label.cc",
    "tree/tree_element_layer_collection.cc",
    "tree/tree_element_linked_node_tree.cc",
    "tree/tree_element_linked_object.cc",
    "tree/tree_element_modifier.cc",
    "tree/tree_element_nla.cc",
    "tree/tree_element_overrides.cc",
    "tree/tree_element_particle_system.cc",
    "tree/tree_element_pose.cc",
    "tree/tree_element_rna.cc",
    "tree/tree_element_scene_objects.cc",
    "tree/tree_element_seq.cc",
    "tree/tree_element_shapekey.cc",
    "tree/tree_element_view_collection.cc",
    "tree/tree_element_view_layer.cc",
    "tree/tree_iterator.cc",
    "outliner_intern.hh",
    "tree/common.hh",
    "tree/tree_display.hh",
    "tree/tree_element.hh",
    "tree/tree_element_action_slot.hh",
    "tree/tree_element_anim_data.hh",
    "tree/tree_element_bone.hh",
    "tree/tree_element_bone_collection.hh",
    "tree/tree_element_collection.hh",
    "tree/tree_element_constraint.hh",
    "tree/tree_element_defgroup.hh",
    "tree/tree_element_driver.hh",
    "tree/tree_element_edit_bone.hh",
    "tree/tree_element_gpencil_effect.hh",
    "tree/tree_element_gpencil_layer.hh",
    "tree/tree_element_grease_pencil_node.hh",
    "tree/tree_element_id.hh",
    "tree/tree_element_id_action.hh",
    "tree/tree_element_id_armature.hh",
    "tree/tree_element_id_base.hh",
    "tree/tree_element_id_collection.hh",
    "tree/tree_element_id_curve.hh",
    "tree/tree_element_id_gpencil_legacy.hh",
    "tree/tree_element_id_grease_pencil.hh",
    "tree/tree_element_id_library.hh",
    "tree/tree_element_id_linestyle.hh",
    "tree/tree_element_id_mesh.hh",
    "tree/tree_element_id_metaball.hh",
    "tree/tree_element_id_object.hh",
    "tree/tree_element_id_scene.hh",
    "tree/tree_element_id_texture.hh",
    "tree/tree_element_label.hh",
    "tree/tree_element_layer_collection.hh",
    "tree/tree_element_linked_node_tree.hh",
    "tree/tree_element_linked_object.hh",
    "tree/tree_element_modifier.hh",
    "tree/tree_element_nla.hh",
    "tree/tree_element_overrides.hh",
    "tree/tree_element_particle_system.hh",
    "tree/tree_element_pose.hh",
    "tree/tree_element_rna.hh",
    "tree/tree_element_scene_objects.hh",
    "tree/tree_element_seq.hh",
    "tree/tree_element_shapekey.hh",
    "tree/tree_element_view_collection.hh",
    "tree/tree_element_view_layer.hh",
    "tree/tree_iterator.hh",
];
pub const LINK_LIBRARIES: &[&str] = &[
    "PRIVATE bf::animrig",
    "PRIVATE bf::blenkernel",
    "PRIVATE bf::blenlib",
    "PRIVATE bf::blenloader",
    "PRIVATE bf::blentranslation",
    "PRIVATE bf::depsgraph",
    "PRIVATE bf::dna",
    "bf_editor_id_management",
    "bf_editor_undo",
    "PRIVATE bf::gpu",
    "PRIVATE bf::imbuf",
    "PRIVATE bf::intern::clog",
    "PRIVATE bf::intern::guardedalloc",
    "PRIVATE bf::nodes",
    "PRIVATE bf::sequencer",
    "PRIVATE bf::windowmanager",
];

pub fn source_count() -> usize { SOURCES.len() }
pub fn has_source(name: &str) -> bool { SOURCES.contains(&name) }
pub fn is_header(name: &str) -> bool { name.ends_with(".hh") || name.ends_with(".h") }
pub fn translation_units() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".cc"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn manifest_shape() {
        assert_eq!(LIBRARY_NAME, "bf_editor_space_outliner");
        assert!(has_source("space_outliner.cc"));
        assert!(has_source("tree/tree_element.cc"));
        assert!(INCLUDE_DIRS.contains(&"../include"));
        assert!(LINK_LIBRARIES.iter().any(|l| l.contains("bf::blenkernel")));
        assert_eq!(DEPENDENCIES, &["bf_rna"]);
        assert!(translation_units().count() > 50);
        assert!(SOURCES.iter().all(|s| s.ends_with(".cc") || is_header(s)));
    }
}

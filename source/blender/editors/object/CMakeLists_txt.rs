//! Build definition of the object editor library (bf_editor_object).
pub const ORIGINAL_PATH: &str = "source/blender/editors/object/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

pub const LIBRARY: &str = "bf_editor_object";
pub const INCLUDE_DIRS: &[&str] = &[
    "../include", "../../ikplugin", "../../makesrna", "../../modifiers",
    "../../nodes", "../../python", "../../shader_fx",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const INCLUDE_SYS_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "add_modifier_assets.cc", "interface_template_shape_key_tree.cc",
    "object_add.cc", "object_bake.cc", "object_bake_api.cc",
    "object_bake_simulation.cc", "object_camera.cc", "object_collection.cc",
    "object_constraint.cc", "object_data_transfer.cc", "object_data_transform.cc",
    "object_edit.cc", "object_hook.cc", "object_light_linking_ops.cc",
    "object_modes.cc", "object_modifier.cc", "object_multires_modifier.cc",
    "object_ops.cc", "object_random.cc", "object_relations.cc",
    "object_remesh.cc", "object_select.cc", "object_shader_fx.cc",
    "object_shapekey.cc", "object_transform.cc", "object_utils.cc",
    "object_vgroup.cc", "object_visual_geometry_to_objects.cc",
    "object_volume.cc", "object_warp.cc", "object_intern.hh",
];
/// (library, private) pairs in link order.
pub const LIBRARIES: &[(&str, bool)] = &[
    ("bf::animrig", true), ("bf::asset_system", true), ("bf::blenfont", true),
    ("bf::blenkernel", true), ("bf::blenlib", true), ("bf::blenloader", true),
    ("bf::blentranslation", true), ("bf::bmesh", true), ("bf::depsgraph", true),
    ("bf::dna", true), ("bf_editor_mesh", false), ("bf_editor_metaball", false),
    ("bf_editor_grease_pencil", false), ("bf::functions", true),
    ("bf::geometry", true), ("bf::gpu", true), ("bf::imbuf", true),
    ("bf::intern::clog", true), ("bf::intern::guardedalloc", true),
    ("bf::render", true), ("bf::windowmanager", true),
];
/// Conditional compile definitions: (cmake option, definition).
pub const CONDITIONAL_DEFINITIONS: &[(&str, &str)] = &[
    ("WITH_PYTHON", "WITH_PYTHON"),
    ("WITH_EXPERIMENTAL_FEATURES", "WITH_SIMULATION_DATABLOCK"),
];
/// add_dependencies(bf_editor_object bf_rna) for RNA_prototypes.hh.
pub const DEPENDENCIES: &[&str] = &["bf_rna"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn build_def() {
        assert_eq!(SOURCES.len(), 31);
        assert!(SOURCES.contains(&"add_modifier_assets.cc"));
        assert_eq!(LIBRARIES.iter().filter(|(_, p)| !p).count(), 3);
        assert_eq!(DEPENDENCIES, ["bf_rna"]);
    }
}

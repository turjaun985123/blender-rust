//! Build manifest for the action editor library `bf_editor_space_action`.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";
pub const LIBRARY: &str = "bf_editor_space_action";
pub const INCLUDE_DIRS: &[&str] = &[
    "../include", "../../makesrna", "../../modifiers", "../../nodes",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "action_buttons.cc", "action_data.cc", "action_draw.cc", "action_edit.cc",
    "action_ops.cc", "action_query.cc", "action_select.cc", "space_action.cc",
    "action_intern.hh",
];
/// Upstream lists `bf::animrig` twice; preserved as data.
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::animrig", "bf::blenlib", "bf::blenloader",
    "bf::blentranslation", "bf::depsgraph", "bf::dna", "bf::gpu",
    "bf::intern::clog", "bf::intern::guardedalloc", "bf::intern::profile",
    "bf::animrig", "bf::windowmanager",
];
pub const DEPENDENCIES: &[&str] = &["bf_rna"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn manifest() {
        assert_eq!(SOURCES.len(), 9); assert_eq!(LIBRARIES.len(), 13);
        assert_eq!(LIBRARIES.iter().filter(|l| **l == "bf::animrig").count(), 2);
    }
}

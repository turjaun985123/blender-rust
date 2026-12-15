//! Build definition for bf_editor_geometry.
pub const ORIGINAL_PATH: &str = "source/blender/editors/geometry/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

pub const LIBRARY: &str = "bf_editor_geometry";
pub const INCLUDE_DIRS: [&str; 3] = [
    "../include", "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SOURCES: [&str; 5] = [
    "geometry_attributes.cc", "geometry_ops.cc",
    "geometry_randomization.cc", "node_group_operator.cc",
    "geometry_intern.hh",
];
/// (library, is_private); bf_editor_object is the one public link.
pub const LINK_LIBRARIES: [(&str, bool); 13] = [
    ("bf::asset_system", true), ("bf::blenkernel", true),
    ("bf::blenlib", true), ("bf::blentranslation", true),
    ("bf::bmesh", true), ("bf::depsgraph", true), ("bf::dna", true),
    ("bf_editor_object", false), ("bf::functions", true),
    ("bf::intern::guardedalloc", true), ("bf::nodes", true),
    ("bf::windowmanager", true), ("bf::extern::xxhash", true),
];
pub const DEPENDENCIES: [&str; 1] = ["bf_rna"];
pub fn public_links() -> Vec<&'static str> {
    LINK_LIBRARIES.iter().filter(|(_, p)| !p).map(|(n, _)| *n).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_object_editor_is_public() {
        assert_eq!(public_links(), vec!["bf_editor_object"]);
        assert_eq!(SOURCES.len(), 5);
    }
}

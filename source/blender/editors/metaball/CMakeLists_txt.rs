//! Build definition of the metaball editor library (bf_editor_metaball).
pub const ORIGINAL_PATH: &str = "source/blender/editors/metaball/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

pub const LIBRARY: &str = "bf_editor_metaball";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna"];
pub const INCLUDE_SYS_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["editmball_undo.cc", "mball_edit.cc", "mball_ops.cc", "mball_intern.hh"];
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::blentranslation", "bf::depsgraph",
    "bf::dna", "bf::gpu", "bf::intern::clog", "bf::intern::guardedalloc",
    "bf::render", "bf::windowmanager",
];
/// All listed libraries are PRIVATE in the original.
pub const LIBRARIES_PRIVATE: bool = true;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn build_def() {
        assert_eq!(SOURCES.len(), 4);
        assert!(LIBRARIES.contains(&"bf::windowmanager"));
        assert!(INCLUDE_SYS_DIRS.is_empty());
    }
}

//! Rust equivalent of `source/blender/editors/space_nla/CMakeLists.txt` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/CMakeLists.txt";

pub const ORIGINAL_LINES: u32 = 44;

pub const STATUS: &str = "written";

pub const LIBRARY: &str = "bf_editor_space_nla";

pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];

pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

pub const SOURCES: &[&str] = &["nla_buttons.cc", "nla_draw.cc", "nla_edit.cc", "nla_ops.cc", "nla_select.cc", "nla_tracks.cc", "space_nla.cc", "nla_intern.hh"];

pub const LIBRARIES: &[&str] = &["bf::blenkernel", "bf::animrig", "bf::blenlib", "bf::blenloader", "bf::blentranslation", "bf::depsgraph", "bf::dna", "bf::gpu", "bf::intern::guardedalloc", "bf::windowmanager"];

pub const DEPENDENCIES: &[&str] = &["bf_rna"];

pub fn is_source(name: &str) -> bool {
SOURCES.contains(&name)
}

pub fn links(lib: &str) -> bool {
LIBRARIES.contains(&lib)
}

#[cfg(test)] mod tests {
use super::*;
#[test] fn manifest() {
assert!(!SOURCES.is_empty());
assert!(links("bf::dna"));
assert_eq!(DEPENDENCIES,&["bf_rna"]);

}

}

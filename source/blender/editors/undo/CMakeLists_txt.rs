//! Rust equivalent of upstream `source/blender/editors/undo/CMakeLists.txt` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/undo/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME:&str="bf_editor_undo";
pub const INCLUDE_DIRS:&[&str]=&["../include","../../makesrna","${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SYSTEM_INCLUDE_DIRS:&[&str]=&[];
pub const SOURCES:&[&str]=&["ed_undo.cc","memfile_undo.cc","undo_system_types.cc","undo_intern.hh"];
pub const LIBRARIES:&[&str]=&["bf::asset_system","bf::blenkernel","bf::blenlib","bf::blenloader",
 "bf::blentranslation","bf::bmesh","bf::dna","bf::intern::clog","bf::intern::guardedalloc","bf::windowmanager"];
pub fn source_count()->usize{SOURCES.len()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn sources_listed(){assert!(SOURCES.contains(&"ed_undo.cc"));assert_eq!(LIBRARY_NAME,"bf_editor_undo");}}

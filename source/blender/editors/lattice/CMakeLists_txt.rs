//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/lattice/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

pub const LIBRARY:&str="bf_editor_lattice";
pub const INCLUDE_DIRS:&[&str]=&["../include","../../makesrna"];
pub const INCLUDE_SYS_DIRS:&[&str]=&[];
pub const SOURCES:&[&str]=&["editlattice_select.cc","editlattice_tools.cc","editlattice_undo.cc","lattice_ops.cc","lattice_intern.hh"];
pub const LINK_LIBRARIES:&[&str]=&["bf::blenkernel","bf::blenlib","bf::depsgraph","bf::dna","bf::intern::clog","bf::intern::guardedalloc","bf::render","bf::windowmanager"];
pub fn source_count()->usize{SOURCES.len()}
pub fn has_source(name:&str)->bool{SOURCES.contains(&name)}
pub fn links(name:&str)->bool{LINK_LIBRARIES.contains(&name)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn table(){assert!(source_count()>0);assert!(links(LINK_LIBRARIES[0]));}}

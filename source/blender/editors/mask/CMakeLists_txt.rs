//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

pub const LIBRARY:&str="bf_editor_mask";
pub const INCLUDE_DIRS:&[&str]=&["../include","../../makesrna"];
pub const INCLUDE_SYS_DIRS:&[&str]=&[];
pub const SOURCES:&[&str]=&["mask_add.cc","mask_draw.cc","mask_edit.cc","mask_editaction.cc","mask_ops.cc","mask_query.cc","mask_relationships.cc","mask_select.cc","mask_shapekey.cc","mask_intern.hh"];
pub const LINK_LIBRARIES:&[&str]=&["bf::blenkernel","bf::blenlib","bf::blentranslation","bf::depsgraph","bf::dna","bf::gpu","bf::intern::guardedalloc","bf::animrig","bf::windowmanager"];
pub fn source_count()->usize{SOURCES.len()}
pub fn has_source(name:&str)->bool{SOURCES.contains(&name)}
pub fn links(name:&str)->bool{LINK_LIBRARIES.contains(&name)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn table(){assert!(source_count()>0);assert!(links(LINK_LIBRARIES[0]));}}

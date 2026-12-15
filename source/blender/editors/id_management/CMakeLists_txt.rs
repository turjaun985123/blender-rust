//! Rust conversion of `source/blender/editors/id_management/CMakeLists.txt` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/id_management/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME:&str="bf_editor_id_management";
pub const INC:&[&str]=&["../include","../../makesrna"];
pub const INC_SYS:&[&str]=&[];
pub const SRC:&[&str]=&["ed_id_management.cc","ed_dynamic_override.cc"];
pub const LIB:&[&str]=&["bf::blenkernel","bf::windowmanager","bf::blenlib","bf::depsgraph","bf::dna","bf::intern::clog","bf::intern::guardedalloc"];
pub fn blender_add_lib_args()->(&'static str,&'static[&'static str],&'static[&'static str],&'static[&'static str],&'static[&'static str]){
 (LIBRARY_NAME,SRC,INC,INC_SYS,LIB)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn manifest(){assert_eq!(SRC.len(),2);assert!(LIB.contains(&"bf::depsgraph"));assert!(INC_SYS.is_empty());}}

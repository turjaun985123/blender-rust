//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/lattice/lattice_intern.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

pub const OPERATOR_DECLARATIONS:&[(&str,&str)]=&[
 ("LATTICE_OT_select_all","editlattice_select.cc"),
 ("LATTICE_OT_select_more","editlattice_select.cc"),
 ("LATTICE_OT_select_less","editlattice_select.cc"),
 ("LATTICE_OT_select_ungrouped","editlattice_select.cc"),
 ("LATTICE_OT_select_random","editlattice_select.cc"),
 ("LATTICE_OT_select_mirror","editlattice_select.cc"),
 ("LATTICE_OT_make_regular","editlattice_tools.cc"),
 ("LATTICE_OT_flip","editlattice_tools.cc"),
];
pub fn operators_from(file:&str)->Vec<&'static str>{
 OPERATOR_DECLARATIONS.iter().filter(|(_,f)|*f==file).map(|(o,_)|*o).collect()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn decls(){assert_eq!(operators_from("editlattice_select.cc").len(),6);
  assert_eq!(OPERATOR_DECLARATIONS.len(),8);}}

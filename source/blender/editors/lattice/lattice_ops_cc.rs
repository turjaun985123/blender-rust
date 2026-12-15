//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/lattice/lattice_ops.cc";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

pub const OPERATORS:&[&str]=&["LATTICE_OT_select_all","LATTICE_OT_select_more",
 "LATTICE_OT_select_less","LATTICE_OT_select_ungrouped","LATTICE_OT_select_random",
 "LATTICE_OT_select_mirror","LATTICE_OT_make_regular","LATTICE_OT_flip"];
pub fn ed_operatortypes_lattice()->&'static [&'static str]{OPERATORS}
#[derive(Clone,Copy,Debug)]
pub struct KeymapDef{pub name:&'static str,pub space:&'static str,pub region:&'static str,
 pub poll:&'static str}
pub const KEYMAP:KeymapDef=KeymapDef{name:"Lattice",space:"SPACE_EMPTY",
 region:"RGN_TYPE_WINDOW",poll:"ED_operator_editlattice"};
pub fn ed_keymap_lattice()->KeymapDef{KEYMAP}
/// ED_lattice_get_edit_shape_key: shapenr is 1-based; 0/absent yields None.
pub fn ed_lattice_get_edit_shape_key<'a>(key_blocks:&'a [&str],shapenr:i32)->Option<&'a str>{
 if shapenr<1{return None;}
 key_blocks.get((shapenr-1) as usize).copied()}
/// ED_operator_editlattice poll stand-in.
pub fn ed_operator_editlattice(active_is_lattice:bool,in_editmode:bool)->bool{
 active_is_lattice&&in_editmode}
#[cfg(test)] mod tests{use super::*;
 #[test] fn reg(){assert_eq!(ed_operatortypes_lattice().len(),8);
  assert_eq!(ed_lattice_get_edit_shape_key(&["Basis","Key1"],2),Some("Key1"));
  assert_eq!(ed_lattice_get_edit_shape_key(&["Basis"],0),None);}}

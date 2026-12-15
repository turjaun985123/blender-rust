//! Rust equivalent of upstream `source/blender/editors/undo/undo_intern.hh` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/undo/undo_intern.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written-partial: UndoType callbacks as function pointers over stand-ins";

#[derive(Clone,Debug,Default)] pub struct Context{pub screen_active:bool,pub undo_init:bool}
#[derive(Clone,Debug,Default)] pub struct UndoStep{pub name:String,pub data:Vec<u8>,pub type_id:String}
#[derive(Clone,Debug,Default)] pub struct Main{pub id_names:Vec<String>}
pub type PollFn=fn(&Context)->bool;
pub type EncodeFn=fn(&Context,&Main,&mut UndoStep)->bool;
pub type DecodeFn=fn(&Context,&mut Main,&UndoStep,i32);
pub type FreeFn=fn(&mut UndoStep);
#[derive(Clone,Debug)] pub struct UndoType{pub identifier:&'static str,pub poll:Option<PollFn>,
 pub step_encode:Option<EncodeFn>,pub step_decode:Option<DecodeFn>,pub step_free:Option<FreeFn>,
 pub flags:u32,pub step_size:usize}
impl Default for UndoType{fn default()->Self{Self{identifier:"",poll:None,step_encode:None,step_decode:None,
 step_free:None,flags:0,step_size:0}}}
pub fn ed_memfile_undosys_type(ut:&mut UndoType){ut.identifier="GLOBAL_UNDO";ut.flags=0;}
#[cfg(test)] mod tests{use super::*;
 #[test] fn memfile_identifier(){let mut ut=UndoType::default();ed_memfile_undosys_type(&mut ut);
  assert_eq!(ut.identifier,"GLOBAL_UNDO");}}

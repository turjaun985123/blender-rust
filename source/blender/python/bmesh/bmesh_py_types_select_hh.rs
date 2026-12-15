//! Bridge port of `source/blender/python/bmesh/bmesh_py_types_select.hh`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_types_select.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


pub const TYPE_NAMES:[&str;2]=["BMEditSelSeq","BMEditSelIter"];
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum SelKind{Vert,Edge,Face}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct EditSelection{pub kind:SelKind,pub ele:u64}
#[derive(Clone,Debug,PartialEq)] pub struct BPyBmEditSelSeq{pub bm:Option<u64>,pub history:Vec<EditSelection>}
#[derive(Clone,Debug,PartialEq)] pub struct BPyBmEditSelIter{pub bm:Option<u64>,pub items:Vec<EditSelection>,pub pos:usize}
impl Iterator for BPyBmEditSelIter{type Item=EditSelection;fn next(&mut self)->Option<EditSelection>{let v=self.items.get(self.pos).copied();if v.is_some(){self.pos+=1;}v}}
pub fn create_edit_sel(bm:u64,history:Vec<EditSelection>)->BPyBmEditSelSeq{BPyBmEditSelSeq{bm:Some(bm),history}}
pub fn create_edit_sel_iter(seq:&BPyBmEditSelSeq)->BPyBmEditSelIter{BPyBmEditSelIter{bm:seq.bm,items:seq.history.clone(),pos:0}}
/// Assignment replaces history wholesale; selection itself is not checked.
pub fn assign_edit_sel(seq:&mut BPyBmEditSelSeq,value:Vec<EditSelection>)->Result<(),String>{if seq.bm.is_none(){Err("BMesh is invalid".into())}else{seq.history=value;Ok(())}}
pub fn bpy_bm_init_types_select()->Vec<&'static str>{TYPE_NAMES.to_vec()}
#[cfg(test)] mod tests{use super::*;#[test]fn iter(){let s=create_edit_sel(1,vec![EditSelection{kind:SelKind::Vert,ele:3}]);assert_eq!(create_edit_sel_iter(&s).count(),1);}}

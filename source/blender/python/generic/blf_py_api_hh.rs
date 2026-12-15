//! Bridge port of `source/blender/python/generic/blf_py_api.hh`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/blf_py_api.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


pub const MODULE_NAME:&str="blf";
pub const FUNCTIONS:[&str;16]=["aspect","clipping","word_wrap","disable","dimensions","draw","draw_buffer","enable","position","rotation","shadow","shadow_offset","size","color","load","unload"];
pub const TYPES:[&str;1]=["BLFImBufContext"];
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ModuleDef{pub name:&'static str,pub functions:&'static [&'static str],pub types:&'static [&'static str]}
pub fn bpy_init_blf()->ModuleDef{ModuleDef{name:MODULE_NAME,functions:&FUNCTIONS,types:&TYPES}}
#[cfg(test)] mod tests{use super::*;#[test]fn def(){assert_eq!(bpy_init_blf().functions.len(),16);}}

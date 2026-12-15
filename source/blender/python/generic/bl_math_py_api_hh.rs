//! Bridge port of `source/blender/python/generic/bl_math_py_api.hh`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/bl_math_py_api.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


pub const MODULE_NAME:&str="bl_math";
pub const FUNCTIONS:[&str;3]=["clamp","lerp","smoothstep"];
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ModuleDef{pub name:&'static str,pub functions:&'static [&'static str]}
pub fn bpy_init_bl_math()->ModuleDef{ModuleDef{name:MODULE_NAME,functions:&FUNCTIONS}}
#[cfg(test)] mod tests{use super::*;#[test]fn def(){assert_eq!(bpy_init_bl_math().name,"bl_math");}}

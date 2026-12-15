//! Bridge port of `source/blender/python/bmesh/bmesh_py_utils.hh`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_utils.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


pub const MODULE_NAME:&str="bmesh.utils";
pub const FUNCTIONS:[&str;14]=["vert_collapse_edge","vert_collapse_faces","vert_dissolve","vert_splice","vert_separate","edge_split","edge_rotate","face_split","face_split_edgenet","face_join","face_vert_separate","face_flip","loop_separate","uv_select_check"];
/// Module-init descriptor returned in place of a CPython module object.
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ModuleDef{pub name:&'static str,pub functions:&'static [&'static str]}
pub fn bpy_init_bmesh_utils()->ModuleDef{ModuleDef{name:MODULE_NAME,functions:&FUNCTIONS}}
#[cfg(test)] mod tests{use super::*;#[test]fn def(){assert_eq!(bpy_init_bmesh_utils().functions.len(),14);}}

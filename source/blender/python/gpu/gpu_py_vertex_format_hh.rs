//! Declarations for `source/blender/python/gpu/gpu_py_vertex_format.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_vertex_format.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUVertFormat";
pub const TYPE_SYMBOL: &str = "BPyGPUVertFormat_Type";
/// `BPyGPUVertFormat { GPUVertFormat fmt; }` — stored by value, unlike the
/// handle wrappers. The format record itself lives in the `.cc` unit;
/// here only its identity (attribute count) is declared.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BPyGpuVertFormat { pub attr_count: usize }
impl BPyGpuVertFormat {
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
}
pub fn create_py_object(attr_count: usize) -> BPyGpuVertFormat {
    BPyGpuVertFormat { attr_count }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn decl() { assert_eq!(create_py_object(2).attr_count, 2); } }

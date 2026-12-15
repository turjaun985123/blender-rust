//! Declarations for `source/blender/python/gpu/gpu_py_storagebuffer.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_storagebuffer.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUStorageBuf";
pub const TYPE_SYMBOL: &str = "BPyGPUStorageBuf_Type";
/// `BPyGPUStorageBuf { gpu::StorageBuf *ssbo; }`; `None` after `free()`.
#[derive(Debug, Clone, PartialEq)]
pub struct BPyGpuStorageBuf { pub ssbo: Option<u64> }
impl BPyGpuStorageBuf {
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
    pub fn is_valid(&self) -> bool { self.ssbo.is_some() }
}
/// `BPyGPUStorageBuf_CreatePyObject(ssbo)` (non-null argument).
pub fn create_py_object(ssbo: u64) -> BPyGpuStorageBuf {
    BPyGpuStorageBuf { ssbo: Some(ssbo) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn valid() { assert!(create_py_object(3).is_valid()); } }

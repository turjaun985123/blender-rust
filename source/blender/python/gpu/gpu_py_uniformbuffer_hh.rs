//! Declarations for `source/blender/python/gpu/gpu_py_uniformbuffer.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_uniformbuffer.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUUniformBuf";
pub const TYPE_SYMBOL: &str = "BPyGPUUniformBuf_Type";
/// `BPyGPUUniformBuf { gpu::UniformBuf *ubo; }`; `None` after `free()`.
#[derive(Debug, Clone, PartialEq)]
pub struct BPyGpuUniformBuf { pub ubo: Option<u64> }
impl BPyGpuUniformBuf {
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
    pub fn is_valid(&self) -> bool { self.ubo.is_some() }
}
pub fn create_py_object(ubo: u64) -> BPyGpuUniformBuf {
    BPyGpuUniformBuf { ubo: Some(ubo) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn valid() { assert!(create_py_object(1).is_valid()); } }

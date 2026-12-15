//! Declarations for `source/blender/python/gpu/gpu_py_vertex_buffer.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_vertex_buffer.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUVertBuf";
pub const TYPE_SYMBOL: &str = "BPyGPUVertBuf_Type";
/// `BPyGPUVertBuf { gpu::VertBuf *buf; }` — the buffer is owned.
#[derive(Debug, Clone, PartialEq)]
pub struct BPyGpuVertBuf { pub buf: Option<u64> }
impl BPyGpuVertBuf {
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
    pub fn is_valid(&self) -> bool { self.buf.is_some() }
}
pub fn create_py_object(buf: u64) -> BPyGpuVertBuf { BPyGpuVertBuf { buf: Some(buf) } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn valid() { assert!(create_py_object(2).is_valid()); } }

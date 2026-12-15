//! `GPUIndexBuf` wrapper declaration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_element.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUIndexBuf";

/// Stand-in index buffer owned by the wrapper.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BPyGpuIndexBuf { pub prim_type: i32, pub indices: Vec<u32> }
impl BPyGpuIndexBuf {
    pub fn create(prim_type: i32, indices: Vec<u32>) -> Self {
        Self { prim_type, indices }
    }
    /// `BPyGPUIndexBuf_Check`: exact type identity upstream.
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
    pub fn index_len(&self) -> usize { self.indices.len() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn elem() {
        let e = BPyGpuIndexBuf::create(2, vec![0, 1, 2]);
        assert_eq!(e.index_len(), 3);
        assert!(BPyGpuIndexBuf::check("GPUIndexBuf"));
    }
}

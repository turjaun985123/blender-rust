//! `GPUBatch` wrapper declaration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_batch.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUBatch";
/// References to buffers/shader are kept to prevent freeing in use.
pub const USE_GPU_PY_REFERENCES: bool = true;

/// Stand-in batch: primitive kind plus held reference names. The batch
/// is owned; thin wrapped batches are not supported upstream.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BPyGpuBatch {
    pub prim_type: i32,
    pub vertbuf_count: usize,
    pub has_elem: bool,
    pub has_shader: bool,
    pub references: Vec<String>,
}
impl BPyGpuBatch {
    pub fn create(prim_type: i32) -> Self {
        Self { prim_type, ..Self::default() }
    }
    /// `BPyGPUBatch_Check`: exact type identity upstream.
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn batch() {
        let b = BPyGpuBatch::create(2);
        assert_eq!(b.prim_type, 2);
        assert!(BPyGpuBatch::check("GPUBatch"));
        assert!(!BPyGpuBatch::check("GPUVertBuf"));
    }
}

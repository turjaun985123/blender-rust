//! `Buffer` wrapper declaration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_buffer.hh";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "Buffer";

/// Element sizes for the data formats (verified against the GPU format
/// table): everything is 4 bytes except `UBYTE`.
pub fn dataformat_size(format: i32) -> Option<usize> {
    // FLOAT=0, HALF_FLOAT=1, INT=2, UINT=3, UBYTE=4, UINT_24_8=5,
    // 10_11_11_REV=6, 2_10_10_10_REV=7.
    match format { 0 | 2 | 3 | 5 | 6 | 7 => Some(4), 1 => Some(2),
                   4 => Some(1), _ => None }
}

/// Stand-in buffer: parent kept alive, format, shape and byte storage.
/// For Python access to GPU functions requiring a pointer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BPyGpuBuffer {
    pub parent: Option<String>,
    pub format: i32,
    pub shape: Vec<isize>,
    pub bytes: Vec<u8>,
}
impl BPyGpuBuffer {
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
    /// `bpygpu_Buffer_size`: total elements times element size.
    pub fn size(&self) -> usize {
        let elems: isize = self.shape.iter().product();
        (elems.max(0) as usize) * dataformat_size(self.format).unwrap_or(0)
    }
    /// `BPyGPU_Buffer_CreatePyObject`: zero-filled when no data given.
    pub fn create(format: i32, shape: &[isize], data: Option<Vec<u8>>) -> Self {
        let mut buf = Self { parent: None, format, shape: shape.to_vec(),
                             bytes: Vec::new() };
        buf.bytes = data.unwrap_or_else(|| vec![0; buf.size()]);
        buf
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn buffer() {
        let b = BPyGpuBuffer::create(0, &[2, 3], None);
        assert_eq!(b.size(), 24);
        assert_eq!(b.bytes.len(), 24);
        assert_eq!(dataformat_size(4), Some(1));
        assert_eq!(dataformat_size(99), None);
    }
}

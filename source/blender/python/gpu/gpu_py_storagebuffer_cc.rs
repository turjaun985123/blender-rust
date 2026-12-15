//! `GPUStorageBuf` type.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_storagebuffer.cc";
pub const ORIGINAL_LINES: u32 = 345;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_storagebuf allocation/readback)";

pub const TYPE_NAME: &str = "GPUStorageBuf";
pub const METHODS: &[&str] = &["update", "clear_to_zero", "read", "free"];
pub const KEYWORDS: &[&str] = &["data"];
/// Buffers are padded to a multiple of a vec4 (16 bytes).
pub const PADDING: usize = 16;
pub fn padded_size(len: usize) -> usize { len.div_ceil(PADDING) * PADDING }
pub fn pad_data(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    out.resize(padded_size(data.len()), 0);
    out
}

#[derive(Debug, Clone, PartialEq)]
pub enum StorageBufError { Freed, NoContext, UpdateSizeMismatch { expected: usize, got: usize } }
impl StorageBufError {
    pub fn message(&self) -> String {
        match self {
            Self::Freed => "GPU storage buffer was freed, no further access is valid".into(),
            Self::NoContext =>
                "GPUStorageBuf.__new__(...) failed with 'No active GPU context found'".into(),
            Self::UpdateSizeMismatch { expected, got } => format!(
                "GPUStorageBuf.update(): expected a buffer of size {expected} \
                 (once padded to a multiple of 16 bytes), got {got}"),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct GpuStorageBuf { data: Vec<u8>, freed: bool }
impl GpuStorageBuf {
    /// `GPUStorageBuf(data)`; short data is zero-padded to vec4 size.
    pub fn new(data: &[u8], has_context: bool) -> Result<Self, StorageBufError> {
        if !has_context { return Err(StorageBufError::NoContext); }
        Ok(Self { data: pad_data(data), freed: false })
    }
    fn valid(&self) -> Result<(), StorageBufError> {
        if self.freed { Err(StorageBufError::Freed) } else { Ok(()) }
    }
    pub fn usage_size(&self) -> usize { self.data.len() }
    pub fn update(&mut self, data: &[u8]) -> Result<(), StorageBufError> {
        self.valid()?;
        if padded_size(data.len()) != self.data.len() {
            return Err(StorageBufError::UpdateSizeMismatch {
                expected: self.data.len(), got: data.len(),
            });
        }
        self.data = pad_data(data);
        Ok(())
    }
    pub fn clear_to_zero(&mut self) -> Result<(), StorageBufError> {
        self.valid()?;
        for b in &mut self.data { *b = 0; }
        Ok(())
    }
    pub fn read(&self) -> Result<Vec<u8>, StorageBufError> {
        self.valid()?; Ok(self.data.clone())
    }
    pub fn free(&mut self) -> Result<(), StorageBufError> {
        self.valid()?; self.freed = true; Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn padding_and_update() {
        assert_eq!(padded_size(17), 32);
        let mut b = GpuStorageBuf::new(&[1, 2, 3], true).unwrap();
        assert_eq!(b.usage_size(), 16);
        assert!(b.update(&[0; 20]).is_err());
        b.update(&[9; 16]).unwrap();
        b.clear_to_zero().unwrap();
        assert!(b.read().unwrap().iter().all(|v| *v == 0));
        b.free().unwrap();
        assert!(b.read().is_err());
    }
}

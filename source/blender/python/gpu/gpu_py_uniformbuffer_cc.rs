//! `GPUUniformBuf` type.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_uniformbuffer.cc";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_uniformbuf allocation)";

pub const TYPE_NAME: &str = "GPUUniformBuf";
pub const METHODS: &[&str] = &["update", "free"];
pub const KEYWORDS: &[&str] = &["data"];
/// Unlike storage buffers, UBO data must already be vec4-padded:
/// `len % 16 != 0` is rejected, not padded.
pub const PADDING: usize = 16;

#[derive(Debug, Clone, PartialEq)]
pub enum UniformBufError { Freed, NoContext, NotPadded }
impl UniformBufError {
    pub fn message(&self) -> String {
        match self {
            Self::Freed => "GPU uniform buffer was freed, no further access is valid".into(),
            Self::NoContext =>
                "GPUUniformBuf.__new__(...) failed with 'No active GPU context found'".into(),
            Self::NotPadded =>
                "GPUUniformBuf.__new__(...) failed with 'UBO is not padded to size of vec4'".into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct GpuUniformBuf { data: Vec<u8>, freed: bool }
impl GpuUniformBuf {
    pub fn new(data: &[u8], has_context: bool) -> Result<Self, UniformBufError> {
        if !has_context { return Err(UniformBufError::NoContext); }
        if data.len() % PADDING != 0 { return Err(UniformBufError::NotPadded); }
        Ok(Self { data: data.to_vec(), freed: false })
    }
    fn valid(&self) -> Result<(), UniformBufError> {
        if self.freed { Err(UniformBufError::Freed) } else { Ok(()) }
    }
    pub fn update(&mut self, data: &[u8]) -> Result<(), UniformBufError> {
        self.valid()?;
        let n = self.data.len().min(data.len());
        self.data[..n].copy_from_slice(&data[..n]);
        Ok(())
    }
    pub fn data(&self) -> Result<&[u8], UniformBufError> {
        self.valid()?; Ok(&self.data)
    }
    pub fn free(&mut self) -> Result<(), UniformBufError> {
        self.valid()?; self.freed = true; Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn padding_rule() {
        assert_eq!(GpuUniformBuf::new(&[0; 15], true), Err(UniformBufError::NotPadded));
        let mut b = GpuUniformBuf::new(&[0; 16], true).unwrap();
        b.update(&[7; 16]).unwrap();
        assert_eq!(b.data().unwrap()[0], 7);
        b.free().unwrap();
        assert!(b.data().is_err());
    }
}

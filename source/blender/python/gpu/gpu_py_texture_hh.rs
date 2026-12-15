//! Declarations for `source/blender/python/gpu/gpu_py_texture.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_texture.hh";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUTexture";
pub const TYPE_SYMBOL: &str = "BPyGPUTexture_Type";
pub const INIT_SYMBOL: &str = "bpygpu_texture_init";
/// Deprecated in Blender 5.0; converted to the 32F variants. Sentinel
/// values used in `pygpu_textureformat_items`.
pub const GPU_DEPTH24_STENCIL8_DEPRECATED: i32 = -1;
pub const GPU_DEPTH_COMPONENT24_DEPRECATED: i32 = -2;
/// `BPyGPUTexture { gpu::Texture *tex; }`; `None` after `free()`.
#[derive(Debug, Clone, PartialEq)]
pub struct BPyGpuTexture { pub tex: Option<u64> }
impl BPyGpuTexture {
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
    pub fn is_valid(&self) -> bool { self.tex.is_some() }
}
/// `BPyGPUTexture_CreatePyObject(tex, shared_reference)` (non-null tex).
#[derive(Debug, Clone, PartialEq)]
pub struct CreatedTexture { pub object: BPyGpuTexture, pub shared_reference: bool }
pub fn create_py_object(tex: u64, shared_reference: bool) -> CreatedTexture {
    CreatedTexture { object: BPyGpuTexture { tex: Some(tex) }, shared_reference }
}
/// `bpygpu_ParseTexture(o, p)` converter: accepts a GPUTexture or None.
pub fn parse_texture(value: Option<&BPyGpuTexture>) -> Result<Option<u64>, &'static str> {
    match value {
        None => Ok(None),
        Some(t) => t.tex.map(Some).ok_or("expected a texture or None object"),
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn deprecated_sentinels() {
        assert_eq!(GPU_DEPTH24_STENCIL8_DEPRECATED, -1);
        assert_eq!(GPU_DEPTH_COMPONENT24_DEPRECATED, -2);
        assert_eq!(parse_texture(None), Ok(None));
    } }

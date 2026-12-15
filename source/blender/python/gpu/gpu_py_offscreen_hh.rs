//! Declarations for `source/blender/python/gpu/gpu_py_offscreen.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_offscreen.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUOffScreen";
pub const TYPE_SYMBOL: &str = "BPyGPUOffScreen_Type";
pub const CONTEXT_TYPE_NAME: &str = "OffScreenStackContext";
pub const CONTEXT_TYPE_SYMBOL: &str = "PyGPUOffscreenStackContext_Type";
/// Stand-in for `BPyGPUOffScreen { GPUOffScreen *ofs; GPUViewport *viewport; }`.
/// Handles are opaque ids; `None` is the freed/null state checked by
/// `pygpu_offscreen_valid_check`.
#[derive(Debug, Clone, PartialEq)]
pub struct BPyGpuOffScreen { pub ofs: Option<u64>, pub viewport: Option<u64> }
impl BPyGpuOffScreen {
    pub fn new(ofs: u64) -> Self { Self { ofs: Some(ofs), viewport: None } }
    /// `BPyGPUOffScreen_Check(v)`: exact type identity.
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
    pub fn is_valid(&self) -> bool { self.ofs.is_some() }
}
/// `BPyGPUOffScreen_CreatePyObject(ofs)` (non-null argument).
pub fn create_py_object(ofs: u64) -> BPyGpuOffScreen { BPyGpuOffScreen::new(ofs) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn check_and_valid() {
        assert!(BPyGpuOffScreen::check("GPUOffScreen"));
        assert!(create_py_object(7).is_valid());
    } }

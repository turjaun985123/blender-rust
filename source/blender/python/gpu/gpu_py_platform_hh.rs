//! Declarations for `source/blender/python/gpu/gpu_py_platform.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_platform.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "gpu.platform.GPUDevice";
pub const TYPE_SYMBOL: &str = "BPyGPU_DeviceType";
pub const INIT_SYMBOL: &str = "bpygpu_platform_init";
pub const MODULE_NAME: &str = "gpu.platform";
/// Stand-in for `BPyGPUDevice { int index; const char *identifier; *name; }`.
#[derive(Debug, Clone, PartialEq)]
pub struct BPyGpuDevice { pub index: i32, pub identifier: String, pub name: String }
impl BPyGpuDevice {
    pub fn new(index: i32, identifier: impl Into<String>, name: impl Into<String>) -> Self {
        Self { index, identifier: identifier.into(), name: name.into() }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn device() { assert_eq!(BPyGpuDevice::new(0, "id", "GPU").index, 0); } }

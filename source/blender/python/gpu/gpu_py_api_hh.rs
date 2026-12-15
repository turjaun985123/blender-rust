//! `gpu` module entry point declaration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_api.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const MODULE_NAME: &str = "gpu";
/// Upstream note: each type could free its GPU resources via a method,
/// but that is currently of little use, so the define stays disabled.
pub const USE_GPUOBJ_FREE_METHOD: bool = false;
/// Submodules registered by `BPyInit_gpu()`, in registration order.
pub const SUBMODULES: &[&str] = &[
    "types", "capabilities", "matrix", "platform", "select", "shader",
    "state", "texture", "compute",
];
pub fn init_gpu() -> [&'static str; 9] {
    let mut out = [""; 9];
    out.copy_from_slice(SUBMODULES);
    out
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn submodules() {
        assert_eq!(init_gpu()[0], "types");
        assert_eq!(init_gpu()[8], "compute");
        assert!(!USE_GPUOBJ_FREE_METHOD);
    }
}

//! The `gpu` module: `init()` plus submodule registration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and live GPU/window-manager backend are named omissions in
//! `STATUS`; no upstream C++ is copied. Experimental API upstream,
//! formerly `_gpu`.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_api.cc";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (WM_init_gpu_backend, WM_init_gpu_offscreen, GPU_backend_supported)";

pub const MODULE_NAME: &str = "gpu";
pub const MODULE_SIZE: i32 = 0;
pub const METHODS: &[&str] = &["init"];
/// Registered on the module and in `sys.modules`, in this order.
pub const SUBMODULES: &[&str] = &[
    "types", "capabilities", "matrix", "platform", "select", "shader",
    "state", "texture", "compute",
];
pub const ERR_BACKEND_NOT_SUPPORTED: &str =
    "Failed to initialize GPU. GPU backend not supported";
pub const ERR_UNEXPECTED: &str = "Failed to initialize GPU. Unexpected Error";

/// Outcome of `gpu.init()` for background use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitOutcome { AlreadyInitialized, Initialized }
/// `pygpu_init`: no-op unless background and not yet initialized; then
/// pick a backend, check support, create the offscreen context and
/// verify. Both failures raise `SystemError` upstream.
pub fn init(background: bool, gpu_is_init: bool, backend_supported: bool,
            init_succeeds: bool) -> Result<InitOutcome, &'static str> {
    if !background || gpu_is_init {
        return Ok(InitOutcome::AlreadyInitialized);
    }
    if !backend_supported { return Err(ERR_BACKEND_NOT_SUPPORTED); }
    if !init_succeeds { return Err(ERR_UNEXPECTED); }
    Ok(InitOutcome::Initialized)
}
/// `BPyInit_gpu()`: module dict entries after registration.
pub fn module_entries() -> Vec<String> {
    let mut v = vec![MODULE_NAME.to_string()];
    v.extend(SUBMODULES.iter().map(|s| format!("gpu.{s}")));
    v
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn init_paths() {
        assert_eq!(init(false, false, false, false),
                   Ok(InitOutcome::AlreadyInitialized));
        assert_eq!(init(true, true, false, false),
                   Ok(InitOutcome::AlreadyInitialized));
        assert_eq!(init(true, false, false, true), Err(ERR_BACKEND_NOT_SUPPORTED));
        assert_eq!(init(true, false, true, false), Err(ERR_UNEXPECTED));
        assert_eq!(init(true, false, true, true), Ok(InitOutcome::Initialized));
        assert_eq!(module_entries().len(), 10);
        assert_eq!(module_entries()[9], "gpu.compute");
    }
}

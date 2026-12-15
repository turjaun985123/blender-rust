//! `gpu.compute` submodule declaration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_compute.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const MODULE_NAME: &str = "gpu.compute";
pub const METHODS: &[&str] = &["dispatch"];
/// `bpygpu_compute_init()` creates the submodule.
pub fn init() -> &'static str { MODULE_NAME }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn module() { assert_eq!(init(), "gpu.compute"); assert_eq!(METHODS, ["dispatch"]); }
}

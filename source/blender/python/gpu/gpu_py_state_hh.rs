//! Declarations for `source/blender/python/gpu/gpu_py_state.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_state.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const INIT_SYMBOL: &str = "bpygpu_state_init";
pub const MODULE_NAME: &str = "gpu.state";
#[derive(Debug, Clone, PartialEq)]
pub struct StateModuleDecl { pub name: &'static str }
pub fn bpygpu_state_init() -> StateModuleDecl { StateModuleDecl { name: MODULE_NAME } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn decl() { assert_eq!(bpygpu_state_init().name, "gpu.state"); } }

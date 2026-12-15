//! Declarations for `source/blender/python/gpu/gpu_py_matrix.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_matrix.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

/// Declared `PyTypeObject PyGPUMatrixStackContext_Type`.
pub const TYPE_NAME: &str = "MatrixStackContext";
pub const TYPE_SYMBOL: &str = "PyGPUMatrixStackContext_Type";
/// `bpygpu_matrix_init()` creates the `gpu.matrix` submodule.
pub const INIT_SYMBOL: &str = "bpygpu_matrix_init";
pub const MODULE_NAME: &str = "gpu.matrix";
#[derive(Debug, Clone, PartialEq)]
pub struct MatrixStackContextDecl { pub type_name: &'static str, pub module: &'static str }
pub fn bpygpu_matrix_init() -> MatrixStackContextDecl {
    MatrixStackContextDecl { type_name: TYPE_NAME, module: MODULE_NAME }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn decl() { assert_eq!(bpygpu_matrix_init().module, "gpu.matrix"); } }

//! Declarations for `source/blender/python/gpu/gpu_py_types.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_types.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const INIT_SYMBOL: &str = "bpygpu_types_init";
pub const MODULE_NAME: &str = "gpu.types";
/// Headers re-exported by this header (IWYU export pragmas), in order.
pub const REEXPORTED_HEADERS: &[&str] = &[
    "gpu_py_buffer.hh", "gpu_py_batch.hh", "gpu_py_compute.hh",
    "gpu_py_element.hh", "gpu_py_framebuffer.hh", "gpu_py_offscreen.hh",
    "gpu_py_platform.hh", "gpu_py_shader.hh", "gpu_py_storagebuffer.hh",
    "gpu_py_texture.hh", "gpu_py_uniformbuffer.hh",
    "gpu_py_vertex_buffer.hh", "gpu_py_vertex_format.hh",
];
#[derive(Debug, Clone, PartialEq)]
pub struct TypesModuleDecl { pub name: &'static str, pub headers: &'static [&'static str] }
pub fn bpygpu_types_init() -> TypesModuleDecl {
    TypesModuleDecl { name: MODULE_NAME, headers: REEXPORTED_HEADERS }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn headers() { assert_eq!(REEXPORTED_HEADERS.len(), 13); } }

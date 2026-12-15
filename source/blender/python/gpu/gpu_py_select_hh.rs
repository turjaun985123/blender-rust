//! Declarations for `source/blender/python/gpu/gpu_py_select.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_select.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const INIT_SYMBOL: &str = "bpygpu_select_init";
pub const MODULE_NAME: &str = "gpu.select";
pub const MODULE_DOC: &str = "This module provides access to selection.";
#[derive(Debug, Clone, PartialEq)]
pub struct SelectModuleDecl { pub name: &'static str, pub methods: &'static [&'static str] }
pub fn bpygpu_select_init() -> SelectModuleDecl {
    SelectModuleDecl { name: MODULE_NAME, methods: &["load_id"] }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn decl() { assert_eq!(bpygpu_select_init().methods, &["load_id"]); } }

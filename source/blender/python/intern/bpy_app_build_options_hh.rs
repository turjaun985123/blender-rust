//! Declarations for `source/blender/python/intern/bpy_app_build_options.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_build_options.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const STRUCT_SYMBOL: &str = "BPY_app_build_options_struct";
/// The struct-sequence object is built by the matching `.cc` unit.
#[derive(Debug, Clone, PartialEq)]
pub struct StructDecl { pub symbol: &'static str }
pub fn struct_decl() -> StructDecl { StructDecl { symbol: STRUCT_SYMBOL } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn decl() { assert_eq!(struct_decl().symbol, "BPY_app_build_options_struct"); } }

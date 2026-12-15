//! Conversion of upstream Blender file `source/blender/python/intern/bpy_app_opensubdiv.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_opensubdiv.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declaration only, as in the header)";

/// Declaration mirroring the header.
pub const DECLARATION: &str = "BPY_app_opensubdiv_struct() -> PyObject* (nodiscard)";
pub trait Api { fn declaration(&self) -> &'static str { DECLARATION } }

#[cfg(test)]
mod tests { #[test] fn decl() { assert!(!super::DECLARATION.is_empty()); } }

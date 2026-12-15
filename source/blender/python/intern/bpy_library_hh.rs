//! Conversion of upstream Blender file `source/blender/python/intern/bpy_library.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_library.hh";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub flags: &'static str }
pub const LOAD_DEF: MethodDef = MethodDef { name: "load", flags: "METH_VARARGS | METH_KEYWORDS" };
pub const WRITE_DEF: MethodDef = MethodDef { name: "write", flags: "METH_VARARGS | METH_KEYWORDS" };
pub const DECLARATION: &str = "BPY_library_load_type_ready() -> int";
#[cfg(test)]
mod tests { #[test] fn defs() { assert_eq!(super::WRITE_DEF.name, "write"); } }

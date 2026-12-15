//! Conversion of upstream Blender file `source/blender/python/intern/bpy_cli_command.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_cli_command.hh";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

/// Extern `PyMethodDef`s declared by the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub flags: &'static str }
pub const REGISTER_DEF: MethodDef = MethodDef {
    name: "register_cli_command", flags: "METH_STATIC | METH_VARARGS | METH_KEYWORDS" };
pub const UNREGISTER_DEF: MethodDef = MethodDef {
    name: "unregister_cli_command", flags: "METH_STATIC | METH_O" };
#[cfg(test)]
mod tests { #[test] fn defs() { assert_eq!(super::REGISTER_DEF.name, "register_cli_command"); } }

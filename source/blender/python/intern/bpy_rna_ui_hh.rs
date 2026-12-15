//! Rust port of `source/blender/python/intern/bpy_rna_ui.hh`.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_ui.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial";
// Omitted: live CPython PyMethodDef storage (C-API runtime).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub flags: &'static str }

pub const BPY_RNA_UILAYOUT_INTROSPECT_METHOD_DEF: MethodDef =
    MethodDef { name: "introspect", flags: "METH_NOARGS" };
#[cfg(test)]
mod tests { use super::*;
    #[test] fn d() { assert_eq!(BPY_RNA_UILAYOUT_INTROSPECT_METHOD_DEF.flags, "METH_NOARGS"); } }

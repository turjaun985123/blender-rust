//! Rust port of `source/blender/python/intern/bpy_rna_text.hh`.
//! Exports Text.region_as_string / region_from_string (optional range kw).
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_text.hh";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial";
// Omitted: live CPython PyMethodDef storage (C-API runtime).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub flags: &'static str }

pub const BPY_RNA_REGION_AS_STRING_METHOD_DEF: MethodDef =
    MethodDef { name: "region_as_string", flags: "METH_VARARGS|METH_KEYWORDS" };
pub const BPY_RNA_REGION_FROM_STRING_METHOD_DEF: MethodDef =
    MethodDef { name: "region_from_string", flags: "METH_VARARGS|METH_KEYWORDS" };
pub const REGION_RANGE_KEYWORD: &str = "range";
#[cfg(test)]
mod tests { use super::*;
    #[test] fn d() { assert_eq!(BPY_RNA_REGION_FROM_STRING_METHOD_DEF.name, "region_from_string"); } }

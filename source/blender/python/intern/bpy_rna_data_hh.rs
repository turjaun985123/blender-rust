//! Rust port of `source/blender/python/intern/bpy_rna_data.hh`.
//! Declares `BlendData.temp_data` and its context type-ready hook.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_data.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial";
// Omitted: live CPython PyMethodDef/PyTypeObject storage (C-API runtime).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub flags: &'static str }

pub const BPY_RNA_DATA_CONTEXT_METHOD_DEF: MethodDef =
    MethodDef { name: "temp_data", flags: "METH_VARARGS|METH_KEYWORDS|METH_STATIC" };
pub const DATA_CONTEXT_TYPE_NAME: &str = "bpy_rna_data_context";
/// Stand-in for `BPY_rna_data_context_type_ready` (0 = success, idempotent).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DataContextTypeState { pub ready: bool }
impl DataContextTypeState { pub fn type_ready(&mut self) -> i32 { self.ready = true; 0 } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn ready() { let mut s = DataContextTypeState::default();
        assert_eq!(s.type_ready(), 0); assert_eq!(s.type_ready(), 0); assert!(s.ready); } }

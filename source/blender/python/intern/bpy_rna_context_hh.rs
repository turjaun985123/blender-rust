//! Rust port of `source/blender/python/intern/bpy_rna_context.hh`.
//! Declares `Context.temp_override` and the hook registering the
//! context-override type into `bpy.types`.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_context.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial";
// Omitted: live CPython PyMethodDef/PyTypeObject storage (C-API runtime).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub flags: &'static str }

pub const BPY_RNA_CONTEXT_TEMP_OVERRIDE_METHOD_DEF: MethodDef =
    MethodDef { name: "temp_override", flags: "METH_VARARGS|METH_KEYWORDS" };
pub const CONTEXT_TEMP_OVERRIDE_TYPE_NAME: &str = "ContextTempOverride";
/// `bpy_rna_context_types_init`: insert the type once into `bpy.types`.
pub fn bpy_rna_context_types_init(types: &mut Vec<&'static str>) -> &'static str {
    if !types.contains(&CONTEXT_TEMP_OVERRIDE_TYPE_NAME) { types.push(CONTEXT_TEMP_OVERRIDE_TYPE_NAME); }
    CONTEXT_TEMP_OVERRIDE_TYPE_NAME
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn registration_is_idempotent() {
        let mut t = Vec::new(); bpy_rna_context_types_init(&mut t); bpy_rna_context_types_init(&mut t);
        assert_eq!(t, vec!["ContextTempOverride"]);
        assert_eq!(BPY_RNA_CONTEXT_TEMP_OVERRIDE_METHOD_DEF.name, "temp_override");
    } }

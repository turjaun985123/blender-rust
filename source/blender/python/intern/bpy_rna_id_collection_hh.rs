//! Rust port of `source/blender/python/intern/bpy_rna_id_collection.hh`.
//! Exports the BlendData helpers and the BlendDataPathMeta type initializer.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_id_collection.hh";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written-partial";
// Omitted: live CPython PyMethodDef/PyTypeObject storage (C-API runtime).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub flags: &'static str }

pub const ID_COLLECTION_METHOD_DEFS: [MethodDef; 5] = [
    MethodDef { name: "user_map", flags: "METH_VARARGS|METH_KEYWORDS" },
    MethodDef { name: "file_path_map", flags: "METH_VARARGS|METH_KEYWORDS" },
    MethodDef { name: "file_path_foreach", flags: "METH_VARARGS|METH_KEYWORDS" },
    MethodDef { name: "batch_remove", flags: "METH_VARARGS|METH_KEYWORDS" },
    MethodDef { name: "orphans_purge", flags: "METH_VARARGS|METH_KEYWORDS" },
];
/// tp_name; direct instantiation is prevented upstream (tp_new null).
pub const BLEND_DATA_PATH_META_TYPE_NAME: &str = "BlendDataPathMeta";
pub const BLEND_DATA_PATH_META_ATTRS: [&str; 3] = ["is_expanded", "is_cache", "is_readonly"];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn tables() { assert_eq!(ID_COLLECTION_METHOD_DEFS.len(), 5);
        assert_eq!(BLEND_DATA_PATH_META_ATTRS[1], "is_cache"); } }

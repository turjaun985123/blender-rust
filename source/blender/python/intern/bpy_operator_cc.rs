//! Conversion of upstream Blender file `source/blender/python/intern/bpy_operator.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_operator.cc";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); WM operator registry/context execution";

/// Stand-in for a registered `wmOperatorType` (only the id-name is read here).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType { pub idname: String }
impl OperatorType { pub fn new(idname: &str) -> Self { Self { idname: idname.to_owned() } } }

/// Calling convention of a module method, mirroring the METH_* flags used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MethodKind { NoArgs, OneArg, VarArgs }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub kind: MethodKind }

/// `_bpy.ops` method table, in upstream order.
pub const BPY_OPS_METHODS: &[MethodDef] = &[
    MethodDef { name: "dir", kind: MethodKind::NoArgs },
    MethodDef { name: "get_rna_type", kind: MethodKind::OneArg },
    MethodDef { name: "create_function", kind: MethodKind::VarArgs },
    MethodDef { name: "macro_define", kind: MethodKind::VarArgs },
];
pub const MODULE_NAME: &str = "_bpy.ops";
/// `m_size = -1`: re-initialisation just copies the module dict.
pub const MODULE_SIZE: i32 = -1;

/// `pyop_dir`: id-names of every registered operator, registry order kept.
pub fn pyop_dir(types: &[OperatorType]) -> Vec<String> {
    types.iter().map(|t| t.idname.clone()).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorModule { pub name: &'static str, pub size: i32, pub methods: &'static [MethodDef] }

/// `BPY_operator_module`: the callable-operator type must initialise first;
/// a failure there (negative return upstream) yields no module at all.
pub fn bpy_operator_module(init_types: impl FnOnce() -> i32) -> Option<OperatorModule> {
    if init_types() < 0 { return None; }
    Some(OperatorModule { name: MODULE_NAME, size: MODULE_SIZE, methods: BPY_OPS_METHODS })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dir_lists_idnames_in_order() {
        let types = vec![OperatorType::new("OBJECT_OT_select_all"), OperatorType::new("MESH_OT_delete")];
        assert_eq!(pyop_dir(&types), vec!["OBJECT_OT_select_all", "MESH_OT_delete"]);
        assert!(pyop_dir(&[]).is_empty());
    }
    #[test] fn module_requires_type_init() {
        assert!(bpy_operator_module(|| -1).is_none());
        let m = bpy_operator_module(|| 0).unwrap();
        assert_eq!(m.name, "_bpy.ops"); assert_eq!(m.size, -1);
        assert_eq!(m.methods.len(), 4); assert_eq!(m.methods[0].name, "dir");
    }
}

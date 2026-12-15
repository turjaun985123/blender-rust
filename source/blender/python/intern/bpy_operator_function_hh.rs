//! Conversion of upstream Blender file `source/blender/python/intern/bpy_operator_function.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_operator_function.hh";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

//! Declarations mirroring the header: create-function, get-rna-type and
//! type initialisation for the callable-operator type. Implementations
//! live in the `bpy_operator_function_cc` conversion.
pub trait OperatorFunctionApi {
    /// Create a callable operator from (module, function) name strings.
    fn pyop_create_function(&self, module: &str, operator: &str) -> Result<String, String>;
    /// RNA type identifier for an operator id-name.
    fn pyop_getrna_type(&self, idname: &str) -> Result<String, String>;
    /// Initialise the type before any use: 0 success, -1 failure.
    fn init_types(&self) -> i32;
}
#[cfg(test)]
mod tests {
    struct Api;
    impl super::OperatorFunctionApi for Api {
        fn pyop_create_function(&self, m: &str, o: &str) -> Result<String, String> {
            Ok(format!("{}_OT_{}", m.to_ascii_uppercase(), o)) }
        fn pyop_getrna_type(&self, id: &str) -> Result<String, String> { Ok(id.into()) }
        fn init_types(&self) -> i32 { 0 }
    }
    #[test] fn declarations_usable() {
        use super::OperatorFunctionApi;
        assert_eq!(Api.pyop_create_function("mesh", "delete").unwrap(), "MESH_OT_delete");
        assert_eq!(Api.init_types(), 0);
    }
}

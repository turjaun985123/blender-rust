//! Conversion of upstream Blender file `source/blender/python/intern/bpy_operator_wrap.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_operator_wrap.hh";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

//! Declarations mirroring the header: macro definition entry point and
//! the two generic wrappers passed to operator registration.
pub trait OperatorWrapApi {
    /// `PYOP_wrap_macro_define`, reached via `bpy.types.Macro.define`.
    fn wrap_macro_define(&self, macro_idname: &str, idname: &str) -> Result<String, String>;
    /// Generic wrapper for Python-defined operators.
    fn rna_operator_wrapper(&self, idname: &str);
    /// Generic wrapper for Python-defined macro operators.
    fn rna_operator_macro_wrapper(&self, idname: &str);
}
#[cfg(test)]
mod tests {
    #[test] fn trait_is_object_safe_enough() {
        fn check<T: super::OperatorWrapApi>(_: &T) {}
        struct A;
        impl super::OperatorWrapApi for A {
            fn wrap_macro_define(&self, _m: &str, i: &str) -> Result<String, String> { Ok(i.into()) }
            fn rna_operator_wrapper(&self, _i: &str) {}
            fn rna_operator_macro_wrapper(&self, _i: &str) {}
        }
        check(&A);
    }
}

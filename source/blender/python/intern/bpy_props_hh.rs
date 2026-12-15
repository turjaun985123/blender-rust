//! Conversion of upstream Blender file `source/blender/python/intern/bpy_props.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_props.hh";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

//! Declarations mirroring the header: module creation, exit clearing,
//! pointer/collection property entry points, deferred-property record.
#[derive(Clone, Debug, PartialEq)]
pub struct PropDeferredRecord { pub function: String, pub keywords: Vec<String> }
pub trait PropsApi {
    fn rna_props_module(&self) -> &'static str;
    /// Clear all callback users and disable the RNA callback on exit.
    fn rna_props_clear_all(&self);
    fn pointer_property(&self, type_name: &str) -> Result<String, String>;
    fn collection_property(&self, type_name: &str) -> Result<String, String>;
    /// Resolve a Python value to its RNA struct identifier.
    fn pointer_type_from_py(&self, value: &str) -> Result<String, String>;
}
#[cfg(test)]
mod tests {
    #[test] fn record() {
        let r = super::PropDeferredRecord { function: "IntProperty".into(), keywords: vec![] };
        assert_eq!(r.function, "IntProperty");
    }
}

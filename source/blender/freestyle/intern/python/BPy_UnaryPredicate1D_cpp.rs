//! Python binding for UnaryPredicate1D: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_UnaryPredicate1D.cpp";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Method { pub name: &'static str, pub flags: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSet { pub name: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub hierarchy: &'static str,
    pub basetype: bool, pub methods: &'static [Method], pub getsets: &'static [GetSet],
    pub type_constants: &'static [(&'static str, i64)], pub registered_types: &'static [&'static str] }
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "UnaryPredicate1D", base: "object", hierarchy: "", basetype: true,
    methods: &[], getsets: &[GetSet { name: "name", writable: false }],
    type_constants: &[], registered_types: &["UnaryPredicate1D", "ContourUP1D", "DensityLowerThanUP1D", "EqualToTimeStampUP1D", "ExternalContourUP1D", "FalseUP1D", "ShapeUP1D", "TrueUP1D"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Base functor/predicate: holds the wrapped callable name; calling the base
/// without an override fails with the upstream message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnaryPredicate1D { pub name: String, pub overridden: bool }
impl UnaryPredicate1D {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), overridden: false } }
    pub fn subclass(name: &str) -> Self { Self { name: name.to_string(), overridden: true } }
    pub fn call<F: Fn(&u64) -> bool>(&self, arg: &u64, f: F) -> Result<bool, String> {
        if !self.overridden { return Err("__call__ method not properly overridden".to_string()); }
        Ok(f(arg)) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn base_call_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "UnaryPredicate1D");
        let base = UnaryPredicate1D::new("UnaryPredicate1D");
        assert_eq!(base.call(&Default::default(), |_| true).unwrap_err(), "__call__ method not properly overridden");
        let sub = UnaryPredicate1D::subclass("Sub");
        assert!(sub.call(&Default::default(), |_| true).unwrap());
    }
}

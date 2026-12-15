//! Python binding for UnaryFunction0D: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_UnaryFunction0D.cpp";
pub const ORIGINAL_LINES: u32 = 150;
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
    name: "UnaryFunction0D", base: "object", hierarchy: "", basetype: true,
    methods: &[], getsets: &[GetSet { name: "name", writable: false }],
    type_constants: &[], registered_types: &["UnaryFunction0D"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Typed result kinds whose Init functions this file calls.
pub const RESULT_KINDS: &[&str] = &["UnaryFunction0DDouble", "UnaryFunction0DEdgeNature", "UnaryFunction0DFloat", "UnaryFunction0DId", "UnaryFunction0DMaterial", "UnaryFunction0DUnsigned", "UnaryFunction0DVec2f", "UnaryFunction0DVec3f", "UnaryFunction0DVectorViewShape", "UnaryFunction0DViewShape"];
/// Base functor: name getset only; concrete kinds carry a typed result.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnaryFunction0D { pub name: String, pub kind: String, pub result: f64 }
impl UnaryFunction0D {
    pub fn new(kind: &str) -> Result<Self, String> {
        if !RESULT_KINDS.contains(&kind) {
            return Err(format!("unsupported function type: {kind}")); }
        Ok(Self { name: kind.to_string(), kind: kind.to_string(), result: 0.0 }) }
    pub fn call<F: Fn(u64) -> f64>(&mut self, arg: u64, f: F) -> f64 {
        self.result = f(arg); self.result }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn function0d_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "UnaryFunction0D");
        let mut f = UnaryFunction0D::new(RESULT_KINDS[0]).unwrap();
        assert_eq!(f.call(3, |x| x as f64 * 2.0), 6.0);
        assert!(UnaryFunction0D::new("Nope").is_err());
    }
}

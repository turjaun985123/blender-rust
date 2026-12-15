//! Python binding for ViewMapGradientNormBP1D: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BinaryPredicate1D/BPy_ViewMapGradientNormBP1D.cpp";
pub const ORIGINAL_LINES: u32 = 127;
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
    name: "ViewMapGradientNormBP1D", base: "BinaryPredicate1D", hierarchy: ":class:`freestyle.types.BinaryPredicate1D` >", basetype: true,
    methods: &[], getsets: &[],
    type_constants: &[], registered_types: &[] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Stand-in Interface1D summary with its view-map gradient norm.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Interface1DRec { pub length_2d: f64, pub shape_id: (i32, i32), pub gradient_norm: f64 }
/// `__init__(level, integration_type=MEAN, sampling=2.0)`; compares gradient norms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewMapGradientNormBP1D { pub level: i32, pub integration_type: i64, pub sampling: f64 }
impl Default for ViewMapGradientNormBP1D {
    fn default() -> Self { Self { level: 0, integration_type: 0, sampling: 2.0 } } }
impl ViewMapGradientNormBP1D {
    pub fn new(level: i32, integration_type: i64, sampling: f64) -> Self {
        Self { level, integration_type, sampling } }
    pub fn call(&self, a: &Interface1DRec, b: &Interface1DRec) -> bool {
        a.gradient_norm < b.gradient_norm }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn gradient_predicate_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "ViewMapGradientNormBP1D");
        let p = ViewMapGradientNormBP1D::new(1, 0, 2.0);
        let a = Interface1DRec { gradient_norm: 0.5, ..Default::default() };
        let b = Interface1DRec { gradient_norm: 1.5, ..Default::default() };
        assert!(p.call(&a, &b)); assert!(!p.call(&b, &a));
        assert_eq!(ViewMapGradientNormBP1D::default().sampling, 2.0);
    }
}

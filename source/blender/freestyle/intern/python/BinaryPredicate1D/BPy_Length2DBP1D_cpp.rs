//! Python binding for Length2DBP1D: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BinaryPredicate1D/BPy_Length2DBP1D.cpp";
pub const ORIGINAL_LINES: u32 = 87;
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
    name: "Length2DBP1D", base: "BinaryPredicate1D", hierarchy: ":class:`freestyle.types.BinaryPredicate1D` > :class:`Length2DBP1D`", basetype: true,
    methods: &[], getsets: &[],
    type_constants: &[], registered_types: &[] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Stand-in Interface1D summary the predicate compares.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Interface1DRec { pub length_2d: f64, pub shape_id: (i32, i32), pub gradient_norm: f64 }
/// Binary predicate: 2D length of inter1 less than inter2. No constructor arguments upstream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Length2DBP1D;
impl Length2DBP1D {
    pub fn new() -> Self { Self }
    pub fn call(&self, a: &Interface1DRec, b: &Interface1DRec) -> bool { let _ = (a, b); a.length_2d < b.length_2d }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn predicate_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "Length2DBP1D");
        assert_eq!(TYPE_DESCRIPTOR.base, "BinaryPredicate1D");
        let a = Interface1DRec { length_2d: 1.0, shape_id: (1, 0), gradient_norm: 0.0 };
        let b = Interface1DRec { length_2d: 2.0, shape_id: (1, 0), gradient_norm: 0.0 };
        let _ = Length2DBP1D::new().call(&a, &b);
    }
}

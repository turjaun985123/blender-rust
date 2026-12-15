//! Python binding for NonTVertex: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/ViewVertex/BPy_NonTVertex.cpp";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSet { pub name: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub doc: &'static str,
    pub flags: u32, pub init_overloads: &'static [&'static str], pub methods: &'static [&'static str],
    pub getsets: &'static [GetSet], pub registered_types: &'static [&'static str] }
/// Py_TPFLAGS_BASETYPE (Py_TPFLAGS_DEFAULT is 0); every type here sets both.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;

pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "NonTVertex", base: "ViewVertex", doc: "Interface0D > ViewVertex > NonTVertex",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(svertex)"],
    methods: &["__init__"], getsets: &[GetSet { name: "svertex", writable: true }], registered_types: &["NonTVertex"] };

/// EdgeNature bit flags (Nature namespace upstream).
pub mod nature { pub const NO_FEATURE: u16 = 0; pub const SILHOUETTE: u16 = 1 << 0;
    pub const BORDER: u16 = 1 << 1; pub const CREASE: u16 = 1 << 2; pub const RIDGE: u16 = 1 << 3;
    pub const VALLEY: u16 = 1 << 4; pub const SUGGESTIVE_CONTOUR: u16 = 1 << 5;
    pub const MATERIAL_BOUNDARY: u16 = 1 << 6; pub const EDGE_MARK: u16 = 1 << 7; }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Id { pub first: u32, pub second: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SVertex { pub id: Id, pub point: [f64; 3], pub nature: u16 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewShape { pub id: Id, pub name: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrsMaterial { pub name: String, pub diffuse: [f32; 3] }
/// Setter type check mirroring upstream `value must be a ...` errors.
pub fn check_type(value_type: &str, expected: &str) -> Result<(), String> {
    if value_type == expected { Ok(()) }
    else { Err(format!("value must be a {expected}")) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NonTVertex { pub svertex: Option<SVertex>, pub nature: u16 }
impl NonTVertex {
    pub fn init(svertex: Option<SVertex>) -> Self {
        Self { nature: svertex.as_ref().map(|s| s.nature).unwrap_or(0), svertex }
    }
    pub fn set_svertex(&mut self, value_type: &str, v: SVertex) -> Result<(), String> {
        if value_type != "SVertex" { return Err("value must be an SVertex".to_string()); }
        self.nature = v.nature;
        self.svertex = Some(v); Ok(())
    }
    pub fn point(&self) -> [f64; 3] {
        self.svertex.as_ref().map(|s| s.point).unwrap_or([0.0; 3])
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn svertex_roundtrip() {
        assert_eq!(TYPE_DESCRIPTOR.base, "ViewVertex");
        let sv = SVertex { point: [1.0, 2.0, 3.0], nature: nature::BORDER, ..Default::default() };
        let mut v = NonTVertex::init(Some(sv));
        assert_eq!(v.point(), [1.0, 2.0, 3.0]);
        assert_eq!(v.nature, nature::BORDER);
        assert!(v.set_svertex("int", SVertex::default()).is_err());
        assert!(NonTVertex::init(None).svertex.is_none());
    }
}

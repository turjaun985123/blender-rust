//! Python binding for Curve: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface1D/BPy_FrsCurve.cpp";
pub const ORIGINAL_LINES: u32 = 269;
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
    name: "Curve", base: "Interface1D", doc: "Interface1D > Curve",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)", "__init__(id)"],
    methods: &["push_vertex_back", "push_vertex_front", "__init__"], getsets: &[GetSet { name: "is_empty", writable: false }, GetSet { name: "segments_size", writable: false }], registered_types: &["Curve"] };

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
pub struct CurvePoint { pub point: [f64; 3], pub parameter: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve { pub vertices: Vec<CurvePoint>, pub id: Id }
impl Curve {
    pub fn init() -> Self { Self::default() }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init_id(id: Id) -> Self { Self { id, ..Self::default() } }
    /// `push_vertex_back(vertex)`: vertex must be a CurvePoint.
    pub fn push_vertex_back(&mut self, t: &str, v: CurvePoint) -> Result<(), String> {
        if t != "CurvePoint" { return Err("invalid argument".to_string()); }
        self.vertices.push(v); Ok(())
    }
    pub fn push_vertex_front(&mut self, t: &str, v: CurvePoint) -> Result<(), String> {
        if t != "CurvePoint" { return Err("invalid argument".to_string()); }
        self.vertices.insert(0, v); Ok(())
    }
    pub fn is_empty(&self) -> bool { self.vertices.is_empty() }
    /// Read-only `segments_size`: vertices - 1, floored at 0.
    pub fn segments_size(&self) -> usize { self.vertices.len().saturating_sub(1) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn push_and_sizes() {
        assert_eq!(TYPE_DESCRIPTOR.name, "Curve");
        let mut c = Curve::init_id(Id { first: 1, second: 0 });
        assert!(c.is_empty());
        c.push_vertex_back("CurvePoint", CurvePoint::default()).unwrap();
        c.push_vertex_front("CurvePoint", CurvePoint::default()).unwrap();
        assert_eq!(c.segments_size(), 1);
        assert!(c.push_vertex_back("int", CurvePoint::default()).is_err());
    }
}

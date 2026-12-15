//! Python binding for ViewVertex: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/BPy_ViewVertex.cpp";
pub const ORIGINAL_LINES: u32 = 220;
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
    name: "ViewVertex", base: "Interface0D", doc: "Interface0D > ViewVertex; abstract base class.",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["(abstract: cannot instantiate)"],
    methods: &["edges_begin", "edges_end", "edges_iterator", "__init__"], getsets: &[GetSet { name: "nature", writable: true }], registered_types: &["ViewVertex"] };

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
pub struct OrientedEdge { pub view_edge_id: u64, pub incoming: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewVertex { pub id: Id, pub point: [f64; 3], pub nature: u16,
    pub edges: Vec<OrientedEdge> }
impl ViewVertex {
    /// Upstream `__init__` always fails: abstract class.
    pub fn init() -> Result<Self, String> {
        Err("cannot instantiate abstract class".to_string())
    }
    /// Stand-in constructor used by the TVertex/NonTVertex ports.
    pub fn from_parts(id: Id, point: [f64; 3]) -> Self {
        Self { id, point, nature: nature::NO_FEATURE, edges: Vec::new() }
    }
    /// `edges_begin()`: CCW iterator position 0 over incident edges.
    pub fn edges_begin(&self) -> usize { 0 }
    /// `edges_end()` is disabled upstream (`#if 0` body).
    pub fn edges_end(&self) -> Result<usize, String> {
        Err("edges_end method currently disabled".to_string())
    }
    /// `edges_iterator(edge)`: position of the given ViewEdge, if incident.
    pub fn edges_iterator(&self, view_edge_id: u64) -> Result<usize, String> {
        self.edges.iter().position(|e| e.view_edge_id == view_edge_id)
            .ok_or_else(|| "invalid argument(s)".to_string())
    }
    pub fn nature(&self) -> u16 { self.nature }
    pub fn set_nature(&mut self, value_type: &str, value: u16) -> Result<(), String> {
        check_type(value_type, "Nature")?;
        self.nature = value; Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn abstract_and_edges() {
        assert_eq!(TYPE_DESCRIPTOR.name, "ViewVertex");
        assert_eq!(TYPE_DESCRIPTOR.base, "Interface0D");
        assert!(ViewVertex::init().is_err());
        let mut v = ViewVertex::from_parts(Id::default(), [0.0; 3]);
        v.edges.push(OrientedEdge { view_edge_id: 7, incoming: true });
        assert_eq!(v.edges_begin(), 0);
        assert!(v.edges_end().is_err());
        assert_eq!(v.edges_iterator(7).unwrap(), 0);
        assert!(v.edges_iterator(9).is_err());
        v.set_nature("Nature", nature::CREASE).unwrap();
        assert_eq!(v.nature(), nature::CREASE);
        assert!(v.set_nature("int", 0).is_err());
    }
}

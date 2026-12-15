//! Python binding for TVertex: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/ViewVertex/BPy_TVertex.cpp";
pub const ORIGINAL_LINES: u32 = 284;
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
    name: "TVertex", base: "ViewVertex", doc: "Interface0D > ViewVertex > TVertex",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()"],
    methods: &["get_svertex", "get_mate", "__init__"], getsets: &[GetSet { name: "front_svertex", writable: true }, GetSet { name: "back_svertex", writable: true }, GetSet { name: "id", writable: true }], registered_types: &["TVertex"] };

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
pub struct TVertex { pub front_svertex: Option<SVertex>,
    pub back_svertex: Option<SVertex>, pub id: Id, pub nature: u16,
    /// (fedge_id, svertex) pairs for `get_svertex(fedge)`.
    pub fedge_svertices: Vec<(u64, SVertex)>,
    /// (viewedge_id, mate id) pairs for `get_mate(viewedge)`.
    pub mates: Vec<(u64, Id)> }
impl TVertex {
    pub fn init() -> Self { Self::default() }
    pub fn get_svertex(&self, fedge_id: u64) -> Option<&SVertex> {
        self.fedge_svertices.iter().find(|(id, _)| *id == fedge_id).map(|(_, s)| s)
    }
    pub fn get_mate(&self, viewedge_id: u64) -> Option<Id> {
        self.mates.iter().find(|(id, _)| *id == viewedge_id).map(|(_, m)| *m)
    }
    pub fn set_front_svertex(&mut self, value_type: &str, v: SVertex) -> Result<(), String> {
        if value_type != "SVertex" { return Err("value must be an SVertex".to_string()); }
        self.front_svertex = Some(v); Ok(())
    }
    pub fn set_back_svertex(&mut self, value_type: &str, v: SVertex) -> Result<(), String> {
        if value_type != "SVertex" { return Err("value must be an SVertex".to_string()); }
        self.back_svertex = Some(v); Ok(())
    }
    pub fn set_id(&mut self, value_type: &str, v: Id) -> Result<(), String> {
        if value_type != "Id" { return Err("value must be an Id".to_string()); }
        self.id = v; Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn mate_and_svertex_lookup() {
        assert_eq!(TYPE_DESCRIPTOR.base, "ViewVertex");
        let mut v = TVertex::init();
        v.mates.push((3, Id { first: 1, second: 2 }));
        assert_eq!(v.get_mate(3), Some(Id { first: 1, second: 2 }));
        assert_eq!(v.get_mate(4), None);
        assert!(v.set_id("int", Id::default()).is_err());
        v.set_front_svertex("SVertex", SVertex::default()).unwrap();
        assert!(v.front_svertex.is_some());
    }
}

//! Python binding for FEdge: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface1D/BPy_FEdge.cpp";
pub const ORIGINAL_LINES: u32 = 407;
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
    name: "FEdge", base: "Interface1D", doc: "Interface1D > FEdge",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)", "__init__(first_vertex, second_vertex)"],
    methods: &["__init__"], getsets: &[GetSet { name: "first_svertex", writable: true }, GetSet { name: "second_svertex", writable: true }, GetSet { name: "next_fedge", writable: true }, GetSet { name: "previous_fedge", writable: true }, GetSet { name: "viewedge", writable: true }, GetSet { name: "is_smooth", writable: true }, GetSet { name: "id", writable: true }, GetSet { name: "nature", writable: true }], registered_types: &["FEdge"] };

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
pub struct FEdge { pub first_svertex: Option<SVertex>, pub second_svertex: Option<SVertex>,
    pub next_fedge_id: Option<u64>, pub previous_fedge_id: Option<u64>,
    pub viewedge_id: Option<u64>, pub is_smooth: bool, pub id: Id, pub nature: u16 }
impl FEdge {
    pub fn init() -> Self { Self::default() }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init_pair(first: SVertex, second: SVertex) -> Self {
        Self { nature: first.nature | second.nature,
               first_svertex: Some(first), second_svertex: Some(second), ..Self::default() }
    }
    /// Sequence protocol: len is 2, index 0/1 (negative wraps), else IndexError.
    pub fn sq_length(&self) -> usize { 2 }
    pub fn sq_item(&self, key: isize) -> Result<Option<&SVertex>, String> {
        let key = if key < 0 { key + 2 } else { key };
        match key {
            0 => Ok(self.first_svertex.as_ref()),
            1 => Ok(self.second_svertex.as_ref()),
            _ => Err(format!("FEdge[index]: index {key} out of range")),
        }
    }
    pub fn set_first_svertex(&mut self, t: &str, v: SVertex) -> Result<(), String> {
        if t != "SVertex" { return Err("value must be an SVertex".to_string()); }
        self.first_svertex = Some(v); Ok(())
    }
    pub fn set_second_svertex(&mut self, t: &str, v: SVertex) -> Result<(), String> {
        if t != "SVertex" { return Err("value must be an SVertex".to_string()); }
        self.second_svertex = Some(v); Ok(())
    }
    pub fn set_next_fedge(&mut self, t: &str, v: Option<u64>) -> Result<(), String> {
        if t != "FEdge" && t != "NoneType" { return Err("value must be an FEdge".to_string()); }
        self.next_fedge_id = v; Ok(())
    }
    pub fn set_previous_fedge(&mut self, t: &str, v: Option<u64>) -> Result<(), String> {
        if t != "FEdge" && t != "NoneType" { return Err("value must be an FEdge".to_string()); }
        self.previous_fedge_id = v; Ok(())
    }
    pub fn set_viewedge(&mut self, t: &str, v: Option<u64>) -> Result<(), String> {
        if t != "ViewEdge" && t != "NoneType" {
            return Err("value must be an ViewEdge".to_string());
        }
        self.viewedge_id = v; Ok(())
    }
    pub fn set_is_smooth(&mut self, t: &str, v: bool) -> Result<(), String> {
        if t != "bool" { return Err("value must be boolean".to_string()); }
        self.is_smooth = v; Ok(())
    }
    pub fn set_id(&mut self, t: &str, v: Id) -> Result<(), String> {
        if t != "Id" { return Err("value must be an Id".to_string()); }
        self.id = v; Ok(())
    }
    pub fn set_nature(&mut self, t: &str, v: u16) -> Result<(), String> {
        check_type(t, "Nature")?; self.nature = v; Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn sequence_and_setters() {
        assert_eq!(TYPE_DESCRIPTOR.base, "Interface1D");
        let a = SVertex { point: [1.0, 0.0, 0.0], ..Default::default() };
        let e = FEdge::init_pair(a, SVertex::default());
        assert_eq!(e.sq_length(), 2);
        assert_eq!(e.sq_item(0).unwrap().unwrap().point[0], 1.0);
        assert!(e.sq_item(-1).is_ok());
        assert!(e.sq_item(2).is_err());
        let mut e = e;
        assert!(e.set_is_smooth("int", true).is_err());
        e.set_is_smooth("bool", true).unwrap();
        assert!(e.is_smooth);
    }
}

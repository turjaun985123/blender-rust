//! Python binding for ViewEdge: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface1D/BPy_ViewEdge.cpp";
pub const ORIGINAL_LINES: u32 = 451;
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
    name: "ViewEdge", base: "Interface1D", doc: "Interface1D > ViewEdge",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)"],
    methods: &["update_fedges", "__init__"], getsets: &[GetSet { name: "first_viewvertex", writable: true }, GetSet { name: "last_viewvertex", writable: true }, GetSet { name: "first_fedge", writable: true }, GetSet { name: "last_fedge", writable: true }, GetSet { name: "viewshape", writable: true }, GetSet { name: "occludee", writable: true }, GetSet { name: "is_closed", writable: false }, GetSet { name: "id", writable: true }, GetSet { name: "nature", writable: true }, GetSet { name: "qi", writable: true }, GetSet { name: "chaining_time_stamp", writable: true }], registered_types: &["ViewEdge"] };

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
pub struct ViewEdge { pub first_viewvertex_id: Option<u64>, pub last_viewvertex_id: Option<u64>,
    pub fedge_ids: Vec<u64>, pub viewshape: Option<ViewShape>, pub occludee: Option<ViewShape>,
    pub is_closed: bool, pub id: Id, pub nature: u16, pub qi: u32,
    pub chaining_time_stamp: u32 }
impl ViewEdge {
    pub fn init() -> Self { Self::default() }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn first_fedge(&self) -> Option<u64> { self.fedge_ids.first().copied() }
    pub fn last_fedge(&self) -> Option<u64> { self.fedge_ids.last().copied() }
    pub fn set_first_fedge(&mut self, v: Option<u64>) {
        match (v, self.fedge_ids.first_mut()) {
            (Some(id), Some(slot)) => *slot = id,
            (Some(id), None) => self.fedge_ids.push(id),
            (None, _) => { if !self.fedge_ids.is_empty() { self.fedge_ids.remove(0); } }
        }
    }
    pub fn set_last_fedge(&mut self, v: Option<u64>) {
        match (v, self.fedge_ids.last_mut()) {
            (Some(id), Some(slot)) => *slot = id,
            (Some(id), None) => self.fedge_ids.push(id),
            (None, _) => { self.fedge_ids.pop(); }
        }
    }
    /// `update_fedges()`: refresh nature/qi summary from member FEdges
    /// (stand-in: closed when first and last view vertices coincide).
    pub fn update_fedges(&mut self) {
        self.is_closed = self.first_viewvertex_id.is_some()
            && self.first_viewvertex_id == self.last_viewvertex_id;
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
    #[test] fn fedges_and_closed() {
        assert_eq!(TYPE_DESCRIPTOR.getsets.len(), 11);
        let mut e = ViewEdge::init();
        e.fedge_ids = vec![1, 2, 3];
        assert_eq!(e.first_fedge(), Some(1));
        assert_eq!(e.last_fedge(), Some(3));
        e.first_viewvertex_id = Some(9);
        e.last_viewvertex_id = Some(9);
        e.update_fedges();
        assert!(e.is_closed);
        assert!(e.set_nature("int", 0).is_err());
    }
}

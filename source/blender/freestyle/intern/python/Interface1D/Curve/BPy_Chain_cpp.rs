//! Python binding for Chain: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface1D/Curve/BPy_Chain.cpp";
pub const ORIGINAL_LINES: u32 = 232;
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
    name: "Chain", base: "Curve", doc: "Interface1D > Curve > Chain",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)", "__init__(id)"],
    methods: &["push_viewedge_back", "push_viewedge_front", "__init__"], getsets: &[], registered_types: &["Chain"] };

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
pub struct OrientedViewEdge { pub viewedge_id: u64, pub orientation: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chain { pub viewedges: Vec<OrientedViewEdge>, pub id: Id }
impl Chain {
    pub fn init() -> Self { Self::default() }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init_id(id: Id) -> Self { Self { id, ..Self::default() } }
    pub fn push_viewedge_back(&mut self, t: &str, viewedge_id: u64, orientation: bool)
        -> Result<(), String> {
        if t != "ViewEdge" { return Err("invalid argument(s)".to_string()); }
        self.viewedges.push(OrientedViewEdge { viewedge_id, orientation }); Ok(())
    }
    pub fn push_viewedge_front(&mut self, t: &str, viewedge_id: u64, orientation: bool)
        -> Result<(), String> {
        if t != "ViewEdge" { return Err("invalid argument(s)".to_string()); }
        self.viewedges.insert(0, OrientedViewEdge { viewedge_id, orientation }); Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn push_order() {
        assert_eq!(TYPE_DESCRIPTOR.base, "Curve");
        let mut c = Chain::init();
        c.push_viewedge_back("ViewEdge", 2, true).unwrap();
        c.push_viewedge_front("ViewEdge", 1, false).unwrap();
        assert_eq!(c.viewedges[0].viewedge_id, 1);
        assert!(c.push_viewedge_back("int", 3, true).is_err());
    }
}

//! Python binding for FEdgeSharp: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface1D/FEdge/BPy_FEdgeSharp.cpp";
pub const ORIGINAL_LINES: u32 = 465;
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
    name: "FEdgeSharp", base: "FEdge", doc: "Interface1D > FEdge > FEdgeSharp",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)", "__init__(first_vertex, second_vertex)"],
    methods: &["__init__"], getsets: &[GetSet { name: "normal_right", writable: true }, GetSet { name: "normal_left", writable: true }, GetSet { name: "material_index_right", writable: true }, GetSet { name: "material_index_left", writable: true }, GetSet { name: "material_right", writable: false }, GetSet { name: "material_left", writable: false }, GetSet { name: "face_mark_right", writable: true }, GetSet { name: "face_mark_left", writable: true }], registered_types: &["FEdgeSharp"] };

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
pub struct FEdgeSharp { pub first_svertex: Option<SVertex>, pub second_svertex: Option<SVertex>,
    pub normal_right: [f64; 3], pub normal_left: [f64; 3],
    pub material_index_right: u32, pub material_index_left: u32,
    pub material_right: Option<FrsMaterial>, pub material_left: Option<FrsMaterial>,
    pub face_mark_right: bool, pub face_mark_left: bool }
impl FEdgeSharp {
    pub fn init() -> Self { Self::default() }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init_pair(first: SVertex, second: SVertex) -> Self {
        Self { first_svertex: Some(first), second_svertex: Some(second), ..Self::default() }
    }
    /// mathutils callback exposes normal_right as a Vector (index access).
    pub fn mathutils_get_index(&self, index: usize) -> Result<f64, String> {
        self.normal_right.get(index).copied()
            .ok_or_else(|| "index out of range".to_string())
    }
    pub fn mathutils_set_index(&mut self, index: usize, v: f64) -> Result<(), String> {
        match self.normal_right.get_mut(index) { Some(s) => { *s = v; Ok(()) }
            None => Err("index out of range".to_string()) }
    }
    pub fn set_material_index_right(&mut self, v: i64) -> Result<(), String> {
        if v < 0 { return Err("value must be an unsigned int".to_string()); }
        self.material_index_right = v as u32; Ok(())
    }
    pub fn set_material_index_left(&mut self, v: i64) -> Result<(), String> {
        if v < 0 { return Err("value must be an unsigned int".to_string()); }
        self.material_index_left = v as u32; Ok(())
    }
    pub fn set_face_mark_right(&mut self, t: &str, v: bool) -> Result<(), String> {
        if t != "bool" { return Err("value must be boolean".to_string()); }
        self.face_mark_right = v; Ok(())
    }
    pub fn set_face_mark_left(&mut self, t: &str, v: bool) -> Result<(), String> {
        if t != "bool" { return Err("value must be boolean".to_string()); }
        self.face_mark_left = v; Ok(())
    }
    // material_right / material_left are read-only upstream (getter only).
}
pub fn fedge_sharp_mathutils_register_callback() -> &'static str {
    "FEdgeSharp_mathutils_register_callback"
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn normals_and_indices() {
        assert_eq!(TYPE_DESCRIPTOR.base, "FEdge");
        assert_eq!(TYPE_DESCRIPTOR.getsets.len(), 8);
        let mut e = FEdgeSharp::init();
        e.mathutils_set_index(1, 0.5).unwrap();
        assert_eq!(e.mathutils_get_index(1).unwrap(), 0.5);
        assert!(e.set_material_index_right(-1).is_err());
        assert!(e.set_face_mark_left("int", true).is_err());
    }
}

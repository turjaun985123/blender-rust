//! Python binding for Interface0D: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Interface0D.cpp";
pub const ORIGINAL_LINES: u32 = 365;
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
    name: "Interface0D", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "get_fedge", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[GetSet { name: "name", writable: false }, GetSet { name: "point_3d", writable: false }, GetSet { name: "projected_x", writable: false }, GetSet { name: "projected_y", writable: false }, GetSet { name: "projected_z", writable: false }, GetSet { name: "point_2d", writable: false }, GetSet { name: "id", writable: false }, GetSet { name: "nature", writable: false }],
    type_constants: &[], registered_types: &["Interface0D", "CurvePoint", "SVertex", "ViewVertex", "StrokeVertex", "NonTVertex", "TVertex"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stand-in 0D element: name, 3D point, projected point, id, nature, incident FEdges.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interface0D { pub name: String, pub point_3d: [f64; 3], pub projected: [f64; 3],
    pub id_first: i32, pub id_second: i32, pub nature: u16, pub fedge_ids: Vec<u64>, pub borrowed: bool }
impl Interface0D {
    pub fn new() -> Self { Self::default() }
    pub fn point_2d(&self) -> [f64; 2] { [self.projected[0], self.projected[1]] }
    pub fn projected_x(&self) -> f64 { self.projected[0] }
    pub fn projected_y(&self) -> f64 { self.projected[1] }
    pub fn projected_z(&self) -> f64 { self.projected[2] }
    /// `get_fedge(inter)`: incident edge shared with the other 0D element, if any.
    pub fn get_fedge(&self, inter: &Interface0D) -> Option<u64> {
        self.fedge_ids.iter().copied().find(|e| inter.fedge_ids.contains(e)) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn interface0d_logic() {
        assert_eq!(TYPE_DESCRIPTOR.registered_types.len(), 7);
        let mut a = Interface0D::new(); a.projected = [1.0, 2.0, 3.0]; a.fedge_ids = vec![5, 6];
        let mut b = Interface0D::new(); b.fedge_ids = vec![6, 7];
        assert_eq!(a.point_2d(), [1.0, 2.0]);
        assert_eq!(a.get_fedge(&b), Some(6));
        assert_eq!(a.get_fedge(&Interface0D::new()), None);
    }
}

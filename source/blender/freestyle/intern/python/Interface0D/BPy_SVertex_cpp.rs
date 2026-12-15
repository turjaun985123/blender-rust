//! Python binding for SVertex: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/BPy_SVertex.cpp";
pub const ORIGINAL_LINES: u32 = 551;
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
    name: "SVertex", base: "Interface0D", hierarchy: ":class:`Interface0D` > :class:`SVertex`", basetype: true,
    methods: &[Method { name: "add_normal", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "add_fedge", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[GetSet { name: "point_3d", writable: true }, GetSet { name: "point_2d", writable: true }, GetSet { name: "id", writable: true }, GetSet { name: "normals", writable: false }, GetSet { name: "normals_size", writable: false }, GetSet { name: "viewvertex", writable: false }, GetSet { name: "curvatures", writable: false }],
    type_constants: &[], registered_types: &[] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Stand-in SVertex: 3D/2D point, id, normals, incident FEdges, curvatures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SVertex { pub point_3d: [f64; 3], pub point_2d: [f64; 2], pub id: (i32, i32),
    pub normals: Vec<[f64; 3]>, pub fedges: Vec<u64>, pub viewvertex: u64,
    pub curvatures: [f64; 2] }
impl SVertex {
    pub fn from_brother(brother: SVertex) -> Self { brother }
    pub fn new(point_3d: [f64; 3], id: (i32, i32)) -> Self {
        Self { point_3d, point_2d: [point_3d[0], point_3d[1]], id, ..Self::default() } }
    pub fn add_normal(&mut self, normal: [f64; 3]) { self.normals.push(normal); }
    pub fn add_fedge(&mut self, fedge_id: u64) { self.fedges.push(fedge_id); }
    pub fn normals_size(&self) -> usize { self.normals.len() }
    pub fn normal(&self) -> [f64; 3] {
        let mut s = [0.0; 3];
        for n in &self.normals { for i in 0..3 { s[i] += n[i]; } }
        let len = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
        if len == 0.0 { s } else { [s[0] / len, s[1] / len, s[2] / len] } }
    pub fn set_point_3d(&mut self, v: [f64; 3]) { self.point_3d = v; self.point_2d = [v[0], v[1]]; }
    pub fn set_id(&mut self, v: (i32, i32)) { self.id = v; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn svertex_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "SVertex");
        let mut sv = SVertex::new([1.0, 2.0, 3.0], (4, 5));
        assert_eq!(sv.point_2d, [1.0, 2.0]);
        sv.add_normal([0.0, 0.0, 2.0]); sv.add_fedge(9);
        assert_eq!(sv.normals_size(), 1);
        assert_eq!(sv.normal(), [0.0, 0.0, 1.0]);
    }
}

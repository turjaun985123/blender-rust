//! Python binding for SShape: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_SShape.cpp";
pub const ORIGINAL_LINES: u32 = 360;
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
    name: "SShape", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "add_edge", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "add_vertex", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "compute_bbox", flags: "METH_NOARGS" }], getsets: &[GetSet { name: "id", writable: true }, GetSet { name: "name", writable: true }, GetSet { name: "bbox", writable: true }, GetSet { name: "edges", writable: false }, GetSet { name: "vertices", writable: false }],
    type_constants: &[], registered_types: &["SShape"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Axis-aligned bounding box stand-in (BBox getset type).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox { pub min: [f64; 3], pub max: [f64; 3] }
/// Stand-in SShape: id, name, bbox, edge/vertex id lists.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SShape { pub id: (i32, i32), pub name: String, pub bbox: BBox,
    pub edges: Vec<u64>, pub vertices: Vec<[f64; 3]> }
impl SShape {
    pub fn from_brother(brother: SShape) -> Self { brother }
    pub fn add_edge(&mut self, edge_id: u64) { self.edges.push(edge_id); }
    /// `add_vertex(edge)` upstream takes the edge whose vertex is added; stand-in stores its point.
    pub fn add_vertex(&mut self, point: [f64; 3]) { self.vertices.push(point); }
    pub fn compute_bbox(&mut self) -> BBox {
        if let Some(first) = self.vertices.first() {
            self.bbox = BBox { min: *first, max: *first };
            for v in &self.vertices[1..] { for i in 0..3 {
                self.bbox.min[i] = self.bbox.min[i].min(v[i]);
                self.bbox.max[i] = self.bbox.max[i].max(v[i]); } }
        }
        self.bbox }
    pub fn set_name(&mut self, v: &str) -> Result<(), String> { self.name = v.to_string(); Ok(()) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn sshape_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "SShape");
        let mut s = SShape::default();
        s.add_edge(1); s.add_vertex([0.0, 0.0, 0.0]); s.add_vertex([2.0, 3.0, 4.0]);
        assert_eq!(s.compute_bbox().max, [2.0, 3.0, 4.0]);
        assert_eq!(SShape::from_brother(s.clone()), s);
    }
}

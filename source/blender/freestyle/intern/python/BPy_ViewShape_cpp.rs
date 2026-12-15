//! Python binding for ViewShape: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_ViewShape.cpp";
pub const ORIGINAL_LINES: u32 = 441;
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
    name: "ViewShape", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "add_edge", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "add_vertex", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[GetSet { name: "sshape", writable: true }, GetSet { name: "vertices", writable: true }, GetSet { name: "edges", writable: true }, GetSet { name: "name", writable: false }, GetSet { name: "library_path", writable: false }, GetSet { name: "id", writable: false }],
    type_constants: &[], registered_types: &["ViewShape"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stand-in ViewShape over its SShape id/name, vertex ids and edge ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewShape { pub sshape_id: (i32, i32), pub name: String, pub library_path: String,
    pub vertices: Vec<u64>, pub edges: Vec<u64> }
impl ViewShape {
    pub fn from_brother(brother: ViewShape) -> Self { brother }
    pub fn from_sshape(sshape_id: (i32, i32), name: &str) -> Self {
        Self { sshape_id, name: name.to_string(), ..Self::default() } }
    pub fn add_edge(&mut self, edge_id: u64) { self.edges.push(edge_id); }
    pub fn add_vertex(&mut self, vertex_id: u64) { self.vertices.push(vertex_id); }
    pub fn set_vertices(&mut self, v: Vec<u64>) { self.vertices = v; }
    pub fn set_edges(&mut self, v: Vec<u64>) { self.edges = v; }
    pub fn id(&self) -> (i32, i32) { self.sshape_id }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn viewshape_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "ViewShape");
        let mut vs = ViewShape::from_sshape((1, 2), "Cube");
        vs.add_vertex(10); vs.add_edge(20);
        assert_eq!(vs.id(), (1, 2));
        assert_eq!(ViewShape::from_brother(vs.clone()), vs);
    }
}

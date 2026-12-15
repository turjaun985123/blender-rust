//! Python binding for ViewMap: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_ViewMap.cpp";
pub const ORIGINAL_LINES: u32 = 246;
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
    name: "ViewMap", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "get_closest_viewedge", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "get_closest_fedge", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[GetSet { name: "scene_bbox", writable: true }],
    type_constants: &[], registered_types: &["ViewMap"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stand-in ViewMap: scene bbox plus edge segments for closest queries.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox { pub min: [f64; 3], pub max: [f64; 3] }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeSeg { pub id: u64, pub a: [f64; 2], pub b: [f64; 2] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewMap { pub scene_bbox: BBox, pub view_edges: Vec<EdgeSeg>, pub fedges: Vec<EdgeSeg> }
fn seg_dist(p: [f64; 2], s: &EdgeSeg) -> f64 {
    let (vx, vy) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
    let len2 = vx * vx + vy * vy;
    let t = if len2 == 0.0 { 0.0 } else { (((p[0] - s.a[0]) * vx + (p[1] - s.a[1]) * vy) / len2).clamp(0.0, 1.0) };
    let (dx, dy) = (p[0] - (s.a[0] + t * vx), p[1] - (s.a[1] + t * vy));
    (dx * dx + dy * dy).sqrt() }
impl ViewMap {
    pub fn new() -> Self { Self::default() }
    pub fn get_closest_viewedge(&self, x: f64, y: f64) -> Option<u64> {
        self.view_edges.iter().min_by(|a, b| seg_dist([x, y], a)
            .partial_cmp(&seg_dist([x, y], b)).unwrap_or(std::cmp::Ordering::Equal)).map(|e| e.id) }
    pub fn get_closest_fedge(&self, x: f64, y: f64) -> Option<u64> {
        self.fedges.iter().min_by(|a, b| seg_dist([x, y], a)
            .partial_cmp(&seg_dist([x, y], b)).unwrap_or(std::cmp::Ordering::Equal)).map(|e| e.id) }
    pub fn set_scene_bbox(&mut self, v: BBox) { self.scene_bbox = v; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn viewmap_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "ViewMap");
        let mut vm = ViewMap::new();
        vm.view_edges = vec![EdgeSeg { id: 1, a: [0.0, 0.0], b: [1.0, 0.0] },
                             EdgeSeg { id: 2, a: [0.0, 5.0], b: [1.0, 5.0] }];
        assert_eq!(vm.get_closest_viewedge(0.5, 0.4), Some(1));
        assert_eq!(vm.get_closest_fedge(0.0, 0.0), None);
    }
}

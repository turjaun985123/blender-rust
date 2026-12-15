//! Python binding for Interface1D: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Interface1D.cpp";
pub const ORIGINAL_LINES: u32 = 401;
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
    name: "Interface1D", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "vertices_begin", flags: "METH_NOARGS" }, Method { name: "vertices_end", flags: "METH_NOARGS" }, Method { name: "points_begin", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "points_end", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[GetSet { name: "name", writable: false }, GetSet { name: "id", writable: false }, GetSet { name: "nature", writable: false }, GetSet { name: "length_2d", writable: false }, GetSet { name: "time_stamp", writable: true }],
    type_constants: &[("DRY_MEDIUM", 0), ("HUMID_MEDIUM", 1), ("OPAQUE_MEDIUM", 2)], registered_types: &["Interface1D", "Curve", "Chain", "FEdge", "FEdgeSharp", "FEdgeSmooth", "Stroke", "ViewEdge"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stand-in 1D element over its 0D points; medium constants are added to this type upstream.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interface1D { pub name: String, pub id_first: i32, pub id_second: i32, pub nature: u16,
    pub points_2d: Vec<[f64; 2]>, pub time_stamp: u32, pub borrowed: bool }
impl Interface1D {
    pub fn new() -> Self { Self::default() }
    pub fn length_2d(&self) -> f64 {
        self.points_2d.windows(2).map(|w| {
            let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]); (dx * dx + dy * dy).sqrt() }).sum() }
    /// Vertex iterator positions: begin is 0, end is the point count.
    pub fn vertices_begin(&self) -> usize { 0 }
    pub fn vertices_end(&self) -> usize { self.points_2d.len() }
    /// `points_begin(t)`/`points_end(t)` step by the sampling parameter upstream;
    /// over the stand-in they clamp `t` to the available range.
    pub fn points_begin(&self, t: f32) -> usize { if t <= 0.0 { 0 } else { self.points_2d.len().min(1) } }
    pub fn points_end(&self, _t: f32) -> usize { self.points_2d.len() }
    pub fn set_time_stamp(&mut self, v: f64) -> Result<(), String> {
        if !v.is_finite() || v < 0.0 { return Err("value must be a number".to_string()); }
        self.time_stamp = v as u32; Ok(()) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn interface1d_logic() {
        assert_eq!(TYPE_DESCRIPTOR.type_constants, &[("DRY_MEDIUM", 0), ("HUMID_MEDIUM", 1), ("OPAQUE_MEDIUM", 2)][..]);
        let mut e = Interface1D::new(); e.points_2d = vec![[0.0, 0.0], [3.0, 4.0]];
        assert_eq!(e.length_2d(), 5.0);
        assert_eq!(e.vertices_end(), 2);
        e.set_time_stamp(9.0).unwrap(); assert_eq!(e.time_stamp, 9);
        assert!(e.set_time_stamp(-1.0).is_err());
    }
}

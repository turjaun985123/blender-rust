//! Python binding for CurvePoint: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/BPy_CurvePoint.cpp";
pub const ORIGINAL_LINES: u32 = 289;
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
    name: "CurvePoint", base: "Interface0D", hierarchy: ":class:`Interface0D` > :class:`CurvePoint`", basetype: true,
    methods: &[], getsets: &[GetSet { name: "first_svertex", writable: true }, GetSet { name: "second_svertex", writable: true }, GetSet { name: "t2d", writable: true }],
    type_constants: &[], registered_types: &[] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Stand-in CurvePoint between two SVertices on an FEdge, parameter t2d in [0, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurvePoint { pub first_svertex: u64, pub second_svertex: u64, pub fedge: u64,
    pub t2d: f32, pub first_point: [f64; 2], pub second_point: [f64; 2] }
impl CurvePoint {
    pub fn from_brother(brother: CurvePoint) -> Self { brother }
    pub fn from_vertices(first: u64, second: u64, t2d: f32) -> Self {
        Self { first_svertex: first, second_svertex: second, t2d, ..Self::default() } }
    pub fn from_points(first: [f64; 2], second: [f64; 2], t2d: f32) -> Self {
        Self { first_point: first, second_point: second, t2d, ..Self::default() } }
    /// Interpolated 2D point at t2d.
    pub fn point_2d(&self) -> [f64; 2] { let t = self.t2d as f64;
        [self.first_point[0] + (self.second_point[0] - self.first_point[0]) * t,
         self.first_point[1] + (self.second_point[1] - self.first_point[1]) * t] }
    pub fn set_t2d(&mut self, v: f64) -> Result<(), String> {
        if !v.is_finite() { return Err("value must be a number".to_string()); }
        self.t2d = v as f32; Ok(()) }
    pub fn set_first_svertex(&mut self, v: u64) { self.first_svertex = v; }
    pub fn set_second_svertex(&mut self, v: u64) { self.second_svertex = v; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn curvepoint_logic() {
        assert_eq!(TYPE_DESCRIPTOR.base, "Interface0D");
        let mut cp = CurvePoint::from_points([0.0, 0.0], [2.0, 4.0], 0.5);
        assert_eq!(cp.point_2d(), [1.0, 2.0]);
        cp.set_t2d(0.25).unwrap(); assert_eq!(cp.point_2d(), [0.5, 1.0]);
        assert!(cp.set_t2d(f64::NAN).is_err());
    }
}

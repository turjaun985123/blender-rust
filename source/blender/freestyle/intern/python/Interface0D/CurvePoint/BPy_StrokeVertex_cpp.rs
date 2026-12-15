//! Python binding for StrokeVertex: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/CurvePoint/BPy_StrokeVertex.cpp";
pub const ORIGINAL_LINES: u32 = 420;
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
    name: "StrokeVertex", base: "CurvePoint", doc: "Interface0D > CurvePoint > StrokeVertex",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)", "__init__(first_vertex, second_vertex, t3d)", "__init__(point)", "__init__(svertex, attribute=None)"],
    methods: &["__init__"], getsets: &[GetSet { name: "attribute", writable: true }, GetSet { name: "curvilinear_abscissa", writable: true }, GetSet { name: "point", writable: true }, GetSet { name: "stroke_length", writable: true }, GetSet { name: "u", writable: false }], registered_types: &["StrokeVertex"] };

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
pub struct StrokeAttribute { pub color: [f32; 4], pub alpha: f32,
    pub thickness: [f32; 2], pub visible: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvePoint { pub point: [f64; 3], pub parameter: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeVertex { pub point: [f64; 3], pub attribute: StrokeAttribute,
    pub curvilinear_abscissa: f32, pub stroke_length: f32, pub u: f32 }
impl StrokeVertex {
    pub fn init() -> Self { Self::default() }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    /// Interpolated vertex between two StrokeVertex at parameter t3d.
    pub fn init_interpolated(first: &Self, second: &Self, t3d: f32) -> Self {
        let mut out = first.clone();
        for i in 0..3 {
            out.point[i] = first.point[i] + (second.point[i] - first.point[i]) * t3d as f64;
        }
        out.curvilinear_abscissa = first.curvilinear_abscissa
            + (second.curvilinear_abscissa - first.curvilinear_abscissa) * t3d;
        out.u = first.u + (second.u - first.u) * t3d;
        out
    }
    pub fn init_from_curve_point(point: &CurvePoint) -> Self {
        Self { point: point.point, u: point.parameter, ..Self::default() }
    }
    pub fn init_from_svertex(svertex: &SVertex, attribute: Option<StrokeAttribute>) -> Self {
        Self { point: svertex.point, attribute: attribute.unwrap_or_default(),
               ..Self::default() }
    }
    /// Overload dispatch by argument type names, as upstream tries each
    /// `PyArg_ParseTupleAndKeywords` form in order.
    pub fn init_overload(arg_types: &[&str]) -> Result<&'static str, String> {
        match arg_types {
            [] | ["StrokeVertex"] => Ok("brother"),
            ["StrokeVertex", "StrokeVertex", "float"] => Ok("interpolated"),
            ["CurvePoint"] => Ok("point"),
            ["SVertex"] | ["SVertex", "StrokeAttribute"] => Ok("svertex"),
            _ => Err("invalid argument(s)".to_string()),
        }
    }
    pub fn set_attribute(&mut self, value_type: &str, v: StrokeAttribute) -> Result<(), String> {
        if value_type != "StrokeAttribute" {
            return Err("value must be a StrokeAttribute object".to_string());
        }
        self.attribute = v; Ok(())
    }
    pub fn set_curvilinear_abscissa(&mut self, v: f32) { self.curvilinear_abscissa = v; }
    pub fn set_point(&mut self, v: [f64; 3]) { self.point = v; }
    pub fn set_stroke_length(&mut self, v: f32) { self.stroke_length = v; }
    /// `u` is read-only upstream (getter only): abscissa / stroke length.
    pub fn u(&self) -> f32 {
        if self.stroke_length > 0.0 { self.curvilinear_abscissa / self.stroke_length }
        else { self.u }
    }
    /// mathutils Vector callback: index access to the 3D point.
    pub fn mathutils_get_index(&self, index: usize) -> Result<f64, String> {
        self.point.get(index).copied()
            .ok_or_else(|| "index out of range".to_string())
    }
    pub fn mathutils_set_index(&mut self, index: usize, v: f64) -> Result<(), String> {
        match self.point.get_mut(index) { Some(slot) => { *slot = v; Ok(()) }
            None => Err("index out of range".to_string()) }
    }
}
pub fn stroke_vertex_mathutils_register_callback() -> &'static str {
    "StrokeVertex_mathutils_register_callback"
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn overloads_and_u() {
        assert_eq!(TYPE_DESCRIPTOR.name, "StrokeVertex");
        assert_eq!(TYPE_DESCRIPTOR.base, "CurvePoint");
        assert_eq!(StrokeVertex::init_overload(&[]).unwrap(), "brother");
        assert_eq!(StrokeVertex::init_overload(&["SVertex"]).unwrap(), "svertex");
        assert!(StrokeVertex::init_overload(&["int"]).is_err());
        let a = StrokeVertex { point: [0.0; 3], curvilinear_abscissa: 0.0,
            stroke_length: 10.0, ..Default::default() };
        let b = StrokeVertex { point: [10.0, 0.0, 0.0], curvilinear_abscissa: 10.0,
            stroke_length: 10.0, ..Default::default() };
        let mid = StrokeVertex::init_interpolated(&a, &b, 0.5);
        assert_eq!(mid.point[0], 5.0);
        assert_eq!(mid.u(), 0.5);
        assert!(mid.mathutils_get_index(3).is_err());
    }
}

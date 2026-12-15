//! Python binding for SmoothingShader (StrokeShader subclass): constructor parameters and shade() over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/StrokeShader/BPy_SmoothingShader.cpp";
pub const ORIGINAL_LINES: u32 = 146;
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
    name: "SmoothingShader", base: "StrokeShader", doc: "freestyle.types.StrokeShader > SmoothingShader",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(num_iterations=100, factor_point=0.1, factor_curvature=0.0, factor_curvature_difference=0.2, aniso_point=0.0, aniso_normal=0.0, aniso_curvature=0.0, carricature_factor=1.0)"],
    methods: &["__init__", "shade"], getsets: &[], registered_types: &["SmoothingShader"] };

#[derive(Clone, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), Bool(bool), Str(String), Vec2([f32; 2]) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool,
    pub default: Option<&'static str> }
pub const INIT_PARAMS: &[Param] = &[Param { name: "num_iterations", kind: "i32", required: false, default: Some("100") }, Param { name: "factor_point", kind: "f64", required: false, default: Some("0.1") }, Param { name: "factor_curvature", kind: "f64", required: false, default: Some("0.0") }, Param { name: "factor_curvature_difference", kind: "f64", required: false, default: Some("0.2") }, Param { name: "aniso_point", kind: "f64", required: false, default: Some("0.0") }, Param { name: "aniso_normal", kind: "f64", required: false, default: Some("0.0") }, Param { name: "aniso_curvature", kind: "f64", required: false, default: Some("0.0") }, Param { name: "carricature_factor", kind: "f64", required: false, default: Some("1.0") }];

/// Stand-in stroke vertex carrying the attributes shaders assign.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeVertex { pub point: [f64; 3], pub color: [f32; 4],
    pub thickness: [f32; 2], pub u: f32, pub curvilinear_abscissa: f32 }
/// Stand-in stroke passed to `shade(stroke)` (inherited StrokeShader method).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stroke { pub vertices: Vec<StrokeVertex>, pub sampling: f32,
    pub texture_step: f32, pub texture_kind: Option<String> }
fn arg_float(args: &[PyArg], i: usize, name: &str) -> Result<f64, String> {
    match args.get(i) { Some(PyArg::Float(v)) => Ok(*v), Some(PyArg::Int(v)) => Ok(*v as f64),
        Some(_) => Err(format!("{name}: expected float")),
        None => Err(format!("missing argument: {name}")) }
}
fn arg_int(args: &[PyArg], i: usize, name: &str) -> Result<i32, String> {
    match args.get(i) { Some(PyArg::Int(v)) => Ok(*v),
        Some(_) => Err(format!("{name}: expected int")),
        None => Err(format!("missing argument: {name}")) }
}
fn arg_bool(args: &[PyArg], i: usize, name: &str) -> Result<bool, String> {
    match args.get(i) { Some(PyArg::Bool(v)) => Ok(*v),
        Some(_) => Err(format!("{name}: expected bool")),
        None => Err(format!("missing argument: {name}")) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SmoothingShader { pub num_iterations: i32, pub factor_point: f64, pub factor_curvature: f64, pub factor_curvature_difference: f64, pub aniso_point: f64, pub aniso_normal: f64, pub aniso_curvature: f64, pub carricature_factor: f64 }
impl SmoothingShader {
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() < 0 || args.len() > 8 { return Err("invalid argument(s)".to_string()); }
        let num_iterations = if args.len() > 0 { arg_int(args, 0, "num_iterations")? } else { 100 };
        let factor_point = if args.len() > 1 { arg_float(args, 1, "factor_point")? } else { 0.1 };
        let factor_curvature = if args.len() > 2 { arg_float(args, 2, "factor_curvature")? } else { 0.0 };
        let factor_curvature_difference = if args.len() > 3 { arg_float(args, 3, "factor_curvature_difference")? } else { 0.2 };
        let aniso_point = if args.len() > 4 { arg_float(args, 4, "aniso_point")? } else { 0.0 };
        let aniso_normal = if args.len() > 5 { arg_float(args, 5, "aniso_normal")? } else { 0.0 };
        let aniso_curvature = if args.len() > 6 { arg_float(args, 6, "aniso_curvature")? } else { 0.0 };
        let carricature_factor = if args.len() > 7 { arg_float(args, 7, "carricature_factor")? } else { 1.0 };
        Ok(Self { num_iterations, factor_point, factor_curvature, factor_curvature_difference, aniso_point, aniso_normal, aniso_curvature, carricature_factor })
    }
    /// `shade(stroke)` stand-in: applies this shader's assignment rule
    /// to the stroke vertices (the core algorithm lives outside the binding).
    pub fn shade(&self, stroke: &mut Stroke) {
        for _ in 0..self.num_iterations.max(0) {
            if stroke.vertices.len() < 3 { break; }
            let src: Vec<[f64; 3]> = stroke.vertices.iter().map(|v| v.point).collect();
            for i in 1..src.len() - 1 {
                for k in 0..3 {
                    let mid = (src[i - 1][k] + src[i + 1][k]) / 2.0;
                    stroke.vertices[i].point[k] =
                        src[i][k] + (mid - src[i][k]) * self.factor_point;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "SmoothingShader");
        assert_eq!(TYPE_DESCRIPTOR.base, "StrokeShader");
        assert_eq!(TYPE_DESCRIPTOR.flags, 1 << 10);
        assert_eq!(INIT_PARAMS.len(), 8);
        assert!(SmoothingShader::init(&[]).is_ok());
        assert!(SmoothingShader::init(&[]).is_err() == false);
        assert!(SmoothingShader::init(&vec![PyArg::Float(0.0); 9]).is_err());
    }
    #[test] fn shade_runs() {
        let shader = SmoothingShader::init(&[]).unwrap();
        let mut stroke = Stroke { vertices: (0..5).map(|i| StrokeVertex {
            point: [i as f64, 0.0, 0.0], u: i as f32 / 4.0,
            curvilinear_abscissa: i as f32, ..Default::default() }).collect(),
            ..Default::default() };
        shader.shade(&mut stroke);
    }
}

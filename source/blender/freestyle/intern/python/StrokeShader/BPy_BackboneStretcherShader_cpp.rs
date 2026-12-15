//! Python binding for BackboneStretcherShader (StrokeShader subclass): constructor parameters and shade() over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/StrokeShader/BPy_BackboneStretcherShader.cpp";
pub const ORIGINAL_LINES: u32 = 104;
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
    name: "BackboneStretcherShader", base: "StrokeShader", doc: "freestyle.types.StrokeShader > BackboneStretcherShader",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(amount=2.0)"],
    methods: &["__init__", "shade"], getsets: &[], registered_types: &["BackboneStretcherShader"] };

#[derive(Clone, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), Bool(bool), Str(String), Vec2([f32; 2]) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool,
    pub default: Option<&'static str> }
pub const INIT_PARAMS: &[Param] = &[Param { name: "amount", kind: "f32", required: false, default: Some("2.0") }];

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
pub struct BackboneStretcherShader { pub amount: f32 }
impl BackboneStretcherShader {
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() < 0 || args.len() > 1 { return Err("invalid argument(s)".to_string()); }
        let amount = if args.len() > 0 { arg_float(args, 0, "amount")? as f32 } else { 2.0 };
        Ok(Self { amount })
    }
    /// `shade(stroke)` stand-in: applies this shader's assignment rule
    /// to the stroke vertices (the core algorithm lives outside the binding).
    pub fn shade(&self, stroke: &mut Stroke) {
        let origin = stroke.vertices.first().map(|v| v.point).unwrap_or([0.0; 3]);
        for v in &mut stroke.vertices {
            for i in 0..3 { v.point[i] = origin[i] + (v.point[i] - origin[i]) * self.amount; }
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "BackboneStretcherShader");
        assert_eq!(TYPE_DESCRIPTOR.base, "StrokeShader");
        assert_eq!(TYPE_DESCRIPTOR.flags, 1 << 10);
        assert_eq!(INIT_PARAMS.len(), 1);
        assert!(BackboneStretcherShader::init(&[]).is_ok());
        assert!(BackboneStretcherShader::init(&[]).is_err() == false);
        assert!(BackboneStretcherShader::init(&vec![PyArg::Float(0.0); 2]).is_err());
    }
    #[test] fn shade_runs() {
        let shader = BackboneStretcherShader::init(&[]).unwrap();
        let mut stroke = Stroke { vertices: (0..5).map(|i| StrokeVertex {
            point: [i as f64, 0.0, 0.0], u: i as f32 / 4.0,
            curvilinear_abscissa: i as f32, ..Default::default() }).collect(),
            ..Default::default() };
        shader.shade(&mut stroke);
    }
}

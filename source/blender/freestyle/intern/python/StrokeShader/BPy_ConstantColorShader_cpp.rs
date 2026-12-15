//! Python binding for ConstantColorShader (StrokeShader subclass): constructor parameters and shade() over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/StrokeShader/BPy_ConstantColorShader.cpp";
pub const ORIGINAL_LINES: u32 = 115;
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
    name: "ConstantColorShader", base: "StrokeShader", doc: "freestyle.types.StrokeShader > ConstantColorShader",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(red, green, blue, alpha=1.0)"],
    methods: &["__init__", "shade"], getsets: &[], registered_types: &["ConstantColorShader"] };

#[derive(Clone, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), Bool(bool), Str(String), Vec2([f32; 2]) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool,
    pub default: Option<&'static str> }
pub const INIT_PARAMS: &[Param] = &[Param { name: "red", kind: "f32", required: true, default: None }, Param { name: "green", kind: "f32", required: true, default: None }, Param { name: "blue", kind: "f32", required: true, default: None }, Param { name: "alpha", kind: "f32", required: false, default: Some("1.0") }];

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
pub struct ConstantColorShader { pub red: f32, pub green: f32, pub blue: f32, pub alpha: f32 }
impl ConstantColorShader {
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() < 3 || args.len() > 4 { return Err("invalid argument(s)".to_string()); }
        let red = arg_float(args, 0, "red")? as f32;
        let green = arg_float(args, 1, "green")? as f32;
        let blue = arg_float(args, 2, "blue")? as f32;
        let alpha = if args.len() > 3 { arg_float(args, 3, "alpha")? as f32 } else { 1.0 };
        Ok(Self { red, green, blue, alpha })
    }
    /// `shade(stroke)` stand-in: applies this shader's assignment rule
    /// to the stroke vertices (the core algorithm lives outside the binding).
    pub fn shade(&self, stroke: &mut Stroke) {
        for v in &mut stroke.vertices {
            v.color = [self.red, self.green, self.blue, self.alpha];
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "ConstantColorShader");
        assert_eq!(TYPE_DESCRIPTOR.base, "StrokeShader");
        assert_eq!(TYPE_DESCRIPTOR.flags, 1 << 10);
        assert_eq!(INIT_PARAMS.len(), 4);
        assert!(ConstantColorShader::init(&[PyArg::Float(0.5), PyArg::Float(0.5), PyArg::Float(0.5)]).is_ok());
        assert!(ConstantColorShader::init(&[]).is_err() == true);
        assert!(ConstantColorShader::init(&vec![PyArg::Float(0.0); 5]).is_err());
    }
    #[test] fn shade_runs() {
        let shader = ConstantColorShader::init(&[PyArg::Float(0.5), PyArg::Float(0.5), PyArg::Float(0.5)]).unwrap();
        let mut stroke = Stroke { vertices: (0..5).map(|i| StrokeVertex {
            point: [i as f64, 0.0, 0.0], u: i as f32 / 4.0,
            curvilinear_abscissa: i as f32, ..Default::default() }).collect(),
            ..Default::default() };
        shader.shade(&mut stroke);
    }
}

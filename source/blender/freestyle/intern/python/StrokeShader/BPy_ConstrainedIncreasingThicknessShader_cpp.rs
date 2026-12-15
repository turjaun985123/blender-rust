//! Python binding for ConstrainedIncreasingThicknessShader (StrokeShader subclass): constructor parameters and shade() over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/StrokeShader/BPy_ConstrainedIncreasingThicknessShader.cpp";
pub const ORIGINAL_LINES: u32 = 112;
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
    name: "ConstrainedIncreasingThicknessShader", base: "StrokeShader", doc: "freestyle.types.StrokeShader >",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(thickness_min, thickness_max, ratio)"],
    methods: &["__init__", "shade"], getsets: &[], registered_types: &["ConstrainedIncreasingThicknessShader"] };

#[derive(Clone, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), Bool(bool), Str(String), Vec2([f32; 2]) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool,
    pub default: Option<&'static str> }
pub const INIT_PARAMS: &[Param] = &[Param { name: "thickness_min", kind: "f32", required: true, default: None }, Param { name: "thickness_max", kind: "f32", required: true, default: None }, Param { name: "ratio", kind: "f32", required: true, default: None }];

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
pub struct ConstrainedIncreasingThicknessShader { pub thickness_min: f32, pub thickness_max: f32, pub ratio: f32 }
impl ConstrainedIncreasingThicknessShader {
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() < 3 || args.len() > 3 { return Err("invalid argument(s)".to_string()); }
        let thickness_min = arg_float(args, 0, "thickness_min")? as f32;
        let thickness_max = arg_float(args, 1, "thickness_max")? as f32;
        let ratio = arg_float(args, 2, "ratio")? as f32;
        Ok(Self { thickness_min, thickness_max, ratio })
    }
    /// `shade(stroke)` stand-in: applies this shader's assignment rule
    /// to the stroke vertices (the core algorithm lives outside the binding).
    pub fn shade(&self, stroke: &mut Stroke) {
        for v in &mut stroke.vertices {
            let t = (v.u * self.ratio).clamp(0.0, 1.0);
            let th = self.thickness_min + (self.thickness_max - self.thickness_min) * t;
            v.thickness = [th, th];
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "ConstrainedIncreasingThicknessShader");
        assert_eq!(TYPE_DESCRIPTOR.base, "StrokeShader");
        assert_eq!(TYPE_DESCRIPTOR.flags, 1 << 10);
        assert_eq!(INIT_PARAMS.len(), 3);
        assert!(ConstrainedIncreasingThicknessShader::init(&[PyArg::Float(0.5), PyArg::Float(0.5), PyArg::Float(0.5)]).is_ok());
        assert!(ConstrainedIncreasingThicknessShader::init(&[]).is_err() == true);
        assert!(ConstrainedIncreasingThicknessShader::init(&vec![PyArg::Float(0.0); 4]).is_err());
    }
    #[test] fn shade_runs() {
        let shader = ConstrainedIncreasingThicknessShader::init(&[PyArg::Float(0.5), PyArg::Float(0.5), PyArg::Float(0.5)]).unwrap();
        let mut stroke = Stroke { vertices: (0..5).map(|i| StrokeVertex {
            point: [i as f64, 0.0, 0.0], u: i as f32 / 4.0,
            curvilinear_abscissa: i as f32, ..Default::default() }).collect(),
            ..Default::default() };
        shader.shade(&mut stroke);
    }
}

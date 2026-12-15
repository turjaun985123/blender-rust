//! Python binding for CalligraphicShader (StrokeShader subclass): constructor parameters and shade() over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/StrokeShader/BPy_CalligraphicShader.cpp";
pub const ORIGINAL_LINES: u32 = 128;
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
    name: "CalligraphicShader", base: "StrokeShader", doc: "freestyle.types.StrokeShader > CalligraphicShader",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(thickness_min, thickness_max, orientation, clamp)"],
    methods: &["__init__", "shade"], getsets: &[], registered_types: &["CalligraphicShader"] };

#[derive(Clone, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), Bool(bool), Str(String), Vec2([f32; 2]) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool,
    pub default: Option<&'static str> }
pub const INIT_PARAMS: &[Param] = &[Param { name: "thickness_min", kind: "f64", required: true, default: None }, Param { name: "thickness_max", kind: "f64", required: true, default: None }, Param { name: "orientation", kind: "vec2", required: true, default: None }, Param { name: "clamp", kind: "bool", required: true, default: None }];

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
pub struct CalligraphicShader { pub thickness_min: f64, pub thickness_max: f64, pub orientation: [f32; 2], pub clamp: bool }
impl CalligraphicShader {
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() < 4 || args.len() > 4 { return Err("invalid argument(s)".to_string()); }
        let thickness_min = arg_float(args, 0, "thickness_min")?;
        let thickness_max = arg_float(args, 1, "thickness_max")?;
        let orientation = match args.get(2) {
            Some(PyArg::Vec2(v)) => *v,
            _ => return Err("orientation: expected 2D vector".to_string()),
        };
        let clamp = arg_bool(args, 3, "clamp")?;
        Ok(Self { thickness_min, thickness_max, orientation, clamp })
    }
    /// `shade(stroke)` stand-in: applies this shader's assignment rule
    /// to the stroke vertices (the core algorithm lives outside the binding).
    pub fn shade(&self, stroke: &mut Stroke) {
        let n = (self.orientation[0] * self.orientation[0]
            + self.orientation[1] * self.orientation[1]).sqrt().max(1e-9);
        let dir = [self.orientation[0] / n, self.orientation[1] / n];
        let pts: Vec<[f64; 3]> = stroke.vertices.iter().map(|v| v.point).collect();
        for i in 0..stroke.vertices.len() {
            let a = pts[i.saturating_sub(1)];
            let b = pts[(i + 1).min(pts.len().saturating_sub(1))];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = (dx * dx + dy * dy).sqrt().max(1e-9);
            let align = ((dx / len) * dir[0] + (dy / len) * dir[1]).abs();
            let mut t = self.thickness_min + (self.thickness_max - self.thickness_min) * (1.0 - align);
            if self.clamp { t = t.clamp(self.thickness_min.min(self.thickness_max),
                                         self.thickness_min.max(self.thickness_max)); }
            stroke.vertices[i].thickness = [t as f32, t as f32];
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "CalligraphicShader");
        assert_eq!(TYPE_DESCRIPTOR.base, "StrokeShader");
        assert_eq!(TYPE_DESCRIPTOR.flags, 1 << 10);
        assert_eq!(INIT_PARAMS.len(), 4);
        assert!(CalligraphicShader::init(&[PyArg::Float(0.5), PyArg::Float(0.5), PyArg::Vec2([1.0, 0.0]), PyArg::Bool(true)]).is_ok());
        assert!(CalligraphicShader::init(&[]).is_err() == true);
        assert!(CalligraphicShader::init(&vec![PyArg::Float(0.0); 5]).is_err());
    }
    #[test] fn shade_runs() {
        let shader = CalligraphicShader::init(&[PyArg::Float(0.5), PyArg::Float(0.5), PyArg::Vec2([1.0, 0.0]), PyArg::Bool(true)]).unwrap();
        let mut stroke = Stroke { vertices: (0..5).map(|i| StrokeVertex {
            point: [i as f64, 0.0, 0.0], u: i as f32 / 4.0,
            curvilinear_abscissa: i as f32, ..Default::default() }).collect(),
            ..Default::default() };
        shader.shade(&mut stroke);
    }
}

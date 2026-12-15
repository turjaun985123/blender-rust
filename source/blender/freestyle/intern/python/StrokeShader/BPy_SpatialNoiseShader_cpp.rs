//! Python binding for SpatialNoiseShader (StrokeShader subclass): constructor parameters and shade() over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/StrokeShader/BPy_SpatialNoiseShader.cpp";
pub const ORIGINAL_LINES: u32 = 126;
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
    name: "SpatialNoiseShader", base: "StrokeShader", doc: "freestyle.types.StrokeShader > SpatialNoiseShader",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(amount, scale, num_octaves, smooth, pure_random)"],
    methods: &["__init__", "shade"], getsets: &[], registered_types: &["SpatialNoiseShader"] };

#[derive(Clone, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), Bool(bool), Str(String), Vec2([f32; 2]) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool,
    pub default: Option<&'static str> }
pub const INIT_PARAMS: &[Param] = &[Param { name: "amount", kind: "f32", required: true, default: None }, Param { name: "scale", kind: "f32", required: true, default: None }, Param { name: "num_octaves", kind: "i32", required: true, default: None }, Param { name: "smooth", kind: "bool", required: true, default: None }, Param { name: "pure_random", kind: "bool", required: true, default: None }];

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
pub struct SpatialNoiseShader { pub amount: f32, pub scale: f32, pub num_octaves: i32, pub smooth: bool, pub pure_random: bool }
impl SpatialNoiseShader {
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() < 5 || args.len() > 5 { return Err("invalid argument(s)".to_string()); }
        let amount = arg_float(args, 0, "amount")? as f32;
        let scale = arg_float(args, 1, "scale")? as f32;
        let num_octaves = arg_int(args, 2, "num_octaves")?;
        let smooth = arg_bool(args, 3, "smooth")?;
        let pure_random = arg_bool(args, 4, "pure_random")?;
        Ok(Self { amount, scale, num_octaves, smooth, pure_random })
    }
    /// `shade(stroke)` stand-in: applies this shader's assignment rule
    /// to the stroke vertices (the core algorithm lives outside the binding).
    pub fn shade(&self, stroke: &mut Stroke) {
        for v in &mut stroke.vertices {
            let mut n = 0.0f32;
            for octave in 0..self.num_octaves.max(0) {
                let f = self.scale * (1 << octave.min(20)) as f32;
                n += (v.point[0] as f32 * f).sin() * (v.point[1] as f32 * f).cos()
                    / (octave + 1) as f32;
            }
            let d = n * self.amount;
            v.point[0] += d as f64;
            if !self.smooth { v.point[1] += d as f64; }
            let _ = self.pure_random;
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "SpatialNoiseShader");
        assert_eq!(TYPE_DESCRIPTOR.base, "StrokeShader");
        assert_eq!(TYPE_DESCRIPTOR.flags, 1 << 10);
        assert_eq!(INIT_PARAMS.len(), 5);
        assert!(SpatialNoiseShader::init(&[PyArg::Float(0.5), PyArg::Float(0.5), PyArg::Int(2), PyArg::Bool(true), PyArg::Bool(true)]).is_ok());
        assert!(SpatialNoiseShader::init(&[]).is_err() == true);
        assert!(SpatialNoiseShader::init(&vec![PyArg::Float(0.0); 6]).is_err());
    }
    #[test] fn shade_runs() {
        let shader = SpatialNoiseShader::init(&[PyArg::Float(0.5), PyArg::Float(0.5), PyArg::Int(2), PyArg::Bool(true), PyArg::Bool(true)]).unwrap();
        let mut stroke = Stroke { vertices: (0..5).map(|i| StrokeVertex {
            point: [i as f64, 0.0, 0.0], u: i as f32 / 4.0,
            curvilinear_abscissa: i as f32, ..Default::default() }).collect(),
            ..Default::default() };
        shader.shade(&mut stroke);
    }
}

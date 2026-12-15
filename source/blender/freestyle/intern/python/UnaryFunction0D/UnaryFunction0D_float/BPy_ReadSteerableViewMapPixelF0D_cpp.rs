//! Python binding for ReadSteerableViewMapPixelF0D: steerable view-map pixel for orientation and level.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction0D/UnaryFunction0D_float/BPy_ReadSteerableViewMapPixelF0D.cpp";
pub const ORIGINAL_LINES: u32 = 113;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub enum PyArg { Float(f64), Int(i32), UInt(u32), Str(String), Integration(IntegrationType) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param { pub name: &'static str, pub kind: &'static str, pub required: bool, pub default: Option<&'static str> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub doc: &'static str,
    pub flags: u32, pub init_params: &'static [Param], pub methods: &'static [&'static str],
    pub getsets: &'static [&'static str], pub registered_types: &'static [&'static str] }
/// Py_TPFLAGS_BASETYPE; Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
/// Integration methods for 1D functions (default MEAN upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IntegrationType { #[default] Mean, Min, Max, First, Last }
impl IntegrationType {
    pub fn name(self) -> &'static str { match self { Self::Mean=>"MEAN", Self::Min=>"MIN",
        Self::Max=>"MAX", Self::First=>"FIRST", Self::Last=>"LAST" } }
    pub fn integrate_f64(self, values: &[f64]) -> f64 {
        if values.is_empty() { return 0.0; }
        match self { Self::Mean => values.iter().sum::<f64>() / values.len() as f64,
            Self::Min => values.iter().copied().fold(f64::INFINITY, f64::min),
            Self::Max => values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            Self::First => values[0], Self::Last => values[values.len()-1] } }
    pub fn integrate_f32(self, values: &[f32]) -> f32 {
        self.integrate_f64(&values.iter().map(|v| *v as f64).collect::<Vec<_>>()) as f32 }
    pub fn integrate_u32(self, values: &[u32]) -> u32 {
        self.integrate_f64(&values.iter().map(|v| *v as f64).collect::<Vec<_>>()).round().max(0.0) as u32 }
    /// Edge-nature bitmask aggregation: MEAN is the union of natures in this stand-in.
    pub fn integrate_nature(self, values: &[u16]) -> u16 {
        if values.is_empty() { return 0; }
        match self { Self::Mean => values.iter().fold(0u16, |a, v| a | v),
            Self::Min => *values.iter().min().unwrap(), Self::Max => *values.iter().max().unwrap(),
            Self::First => values[0], Self::Last => values[values.len()-1] } }
    pub fn integrate_vec2(self, values: &[[f32; 2]]) -> [f32; 2] {
        [self.integrate_f32(&values.iter().map(|v| v[0]).collect::<Vec<_>>()),
         self.integrate_f32(&values.iter().map(|v| v[1]).collect::<Vec<_>>())] }
    pub fn integrate_vec3(self, values: &[[f32; 3]]) -> [f32; 3] {
        [self.integrate_f32(&values.iter().map(|v| v[0]).collect::<Vec<_>>()),
         self.integrate_f32(&values.iter().map(|v| v[1]).collect::<Vec<_>>()),
         self.integrate_f32(&values.iter().map(|v| v[2]).collect::<Vec<_>>())] }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Id { pub first: u32, pub second: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrsMaterial { pub name: String, pub diffuse: [f32; 3] }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewShape { pub id: u64, pub name: String }
/// EdgeNature bit flags (Nature namespace upstream).
pub mod nature { pub const NO_FEATURE: u16 = 0; pub const SILHOUETTE: u16 = 1 << 0;
    pub const BORDER: u16 = 1 << 1; pub const CREASE: u16 = 1 << 2; pub const RIDGE: u16 = 1 << 3;
    pub const VALLEY: u16 = 1 << 4; pub const SUGGESTIVE_CONTOUR: u16 = 1 << 5;
    pub const MATERIAL_BOUNDARY: u16 = 1 << 6; pub const EDGE_MARK: u16 = 1 << 7; }
/// Stand-in for one Interface0D element / iterator target, precomputed fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interface0D {
    pub point: [f64; 3], pub projected: [f64; 3],
    pub normal2d: [f32; 2], pub vertex_orientation2d: [f32; 2], pub vertex_orientation3d: [f32; 3],
    pub orientation2d: [f32; 2], pub orientation3d: [f32; 3],
    pub density: f64, pub local_average_depth: f64, pub curvature2d_angle: f64, pub z_discontinuity: f64,
    pub complete_viewmap_density: f64, pub directional_viewmap_density: f64,
    pub steerable_viewmap_density: f64, pub gradient_norm: f64,
    pub parameter: f32, pub curvilinear_abscissa: f32,
    pub quantitative_invisibility: u32, pub curve_nature: u16,
    pub shape_id: Id, pub material: FrsMaterial,
    pub shape: Option<ViewShape>, pub occludee: Option<ViewShape>,
    pub occluders: Vec<Option<ViewShape>>,
    pub gradient_norms: Vec<(i32, f32)>, pub complete_pixels: Vec<(i32, f32)>,
    pub map_pixels: Vec<(String, i32, f32)>, pub steerable_pixels: Vec<(u32, i32, f32)>,
}
/// Stand-in for one Interface1D chain.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interface1D {
    pub samples: Vec<Interface0D>, pub is_view_edge: bool,
    pub shape: Option<ViewShape>, pub occludee: Option<ViewShape>,
    pub occluders: Vec<Option<ViewShape>>,
    pub timestamp: u32, pub chaining_timestamp: u32,
}
pub fn lookup_level(table: &[(i32, f32)], level: i32) -> f32 {
    table.iter().find(|(l, _)| *l == level).map(|(_, v)| *v).unwrap_or(0.0) }
fn dedupe_shapes(values: Vec<Option<ViewShape>>) -> Vec<Option<ViewShape>> {
    let mut out: Vec<Option<ViewShape>> = Vec::new();
    for v in values { if !out.contains(&v) { out.push(v); } } out }
fn arg<T: FromPyArg>(args: &[PyArg], i: usize, name: &str) -> Result<T, String> {
    args.get(i).ok_or_else(|| format!("missing argument: {name}"))
        .and_then(|a| T::from_py_arg(a.clone(), name)) }
fn opt_arg<T: FromPyArg>(args: &[PyArg], i: usize, name: &str, default: T) -> Result<T, String> {
    match args.get(i) { None => Ok(default), Some(a) => T::from_py_arg(a.clone(), name) } }
trait FromPyArg: Sized { fn from_py_arg(a: PyArg, name: &str) -> Result<Self, String>; }
impl FromPyArg for f64 { fn from_py_arg(a: PyArg, n: &str) -> Result<Self, String> {
    match a { PyArg::Float(v) => Ok(v), PyArg::Int(v) => Ok(v as f64),
        PyArg::UInt(v) => Ok(v as f64), _ => Err(format!("{n}: expected float")) } } }
impl FromPyArg for f32 { fn from_py_arg(a: PyArg, n: &str) -> Result<Self, String> {
    Ok(f64::from_py_arg(a, n)? as f32) } }
impl FromPyArg for i32 { fn from_py_arg(a: PyArg, n: &str) -> Result<Self, String> {
    match a { PyArg::Int(v) => Ok(v), _ => Err(format!("{n}: expected int")) } } }
impl FromPyArg for u32 { fn from_py_arg(a: PyArg, n: &str) -> Result<Self, String> {
    match a { PyArg::UInt(v) => Ok(v), PyArg::Int(v) if v >= 0 => Ok(v as u32),
        _ => Err(format!("{n}: expected unsigned int")) } } }
impl FromPyArg for String { fn from_py_arg(a: PyArg, n: &str) -> Result<Self, String> {
    match a { PyArg::Str(v) => Ok(v), _ => Err(format!("{n}: expected str")) } } }
impl FromPyArg for IntegrationType { fn from_py_arg(a: PyArg, n: &str) -> Result<Self, String> {
    match a { PyArg::Integration(v) => Ok(v),
        _ => Err(format!("{n}: expected IntegrationType")) } } }

pub const INIT_PARAMS: &[Param] = &[Param { name: "orientation", kind: "u32", required: true, default: None }, Param { name: "level", kind: "i32", required: true, default: None }];
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "ReadSteerableViewMapPixelF0D", base: "UnaryFunction0DFloat", doc: "Class hierarchy: UnaryFunction0DFloat > ReadSteerableViewMapPixelF0D; steerable view-map pixel for orientation and level.", flags: PY_TPFLAGS_BASETYPE,
    init_params: INIT_PARAMS, methods: &["__init__", "__call__"],
    getsets: &[],
    registered_types: &[],
};

#[derive(Clone, Debug, PartialEq)]
pub struct ReadSteerableViewMapPixelF0D {
    pub orientation: u32,
    pub level: i32,
}
impl ReadSteerableViewMapPixelF0D {
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() > INIT_PARAMS.len() { return Err("too many arguments".to_string()); }
        let orientation: u32 = arg(args, 0, "orientation")?;
        let level: i32 = arg(args, 1, "level")?;
        Ok(Self { orientation, level })
    }

    pub fn get_name(&self) -> &'static str { "ReadSteerableViewMapPixelF0D" }
    /// `__call__(it)` over the stand-in element: steerable view-map pixel for orientation and level.
    pub fn call(&self, it: &Interface0D) -> f32 { it.steerable_pixels.iter().find(|(o,l,_)| *o==self.orientation && *l==self.level).map(|(_,_,v)| *v).unwrap_or(0.0) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "ReadSteerableViewMapPixelF0D");
        assert_eq!(TYPE_DESCRIPTOR.base, "UnaryFunction0DFloat");
        assert_eq!(TYPE_DESCRIPTOR.flags, 1 << 10);
        assert_eq!(INIT_PARAMS.len(), 2);
        assert!(ReadSteerableViewMapPixelF0D::init(&[PyArg::UInt(0), PyArg::Int(1)]).is_ok());
        assert!(ReadSteerableViewMapPixelF0D::init(&vec![PyArg::Float(0.0); 3]).is_err());
    }

    #[test] fn call_reads_stand_in() {
        let f = ReadSteerableViewMapPixelF0D::init(&[PyArg::UInt(0), PyArg::Int(1)]).unwrap();
        let mut it = Interface0D::default();
        it.point = [1.0, 2.0, 3.0]; it.projected = [4.0, 5.0, 6.0];
        it.density = 0.25; it.local_average_depth = 7.0; it.curvature2d_angle = 0.5;
        it.z_discontinuity = 9.0; it.parameter = 0.75; it.curvilinear_abscissa = 11.0;
        it.quantitative_invisibility = 3; it.curve_nature = nature::SILHOUETTE | nature::BORDER;
        it.normal2d = [1.0, 0.0]; it.vertex_orientation2d = [0.0, 1.0];
        it.vertex_orientation3d = [0.0, 0.0, 1.0];
        it.shape_id = Id { first: 5, second: 6 };
        it.shape = Some(ViewShape { id: 1, name: "s".to_string() });
        it.occludee = Some(ViewShape { id: 2, name: "o".to_string() });
        it.occluders = vec![None, it.shape.clone()];
        it.gradient_norms = vec![(1, 1.5)]; it.complete_pixels = vec![(1, 2.5)];
        it.map_pixels = vec![("m".to_string(), 1, 3.5)];
        it.steerable_pixels = vec![(0, 1, 4.5)];
        let _ = f.call(&it);
        assert_eq!(f.get_name(), "ReadSteerableViewMapPixelF0D");
    }
}

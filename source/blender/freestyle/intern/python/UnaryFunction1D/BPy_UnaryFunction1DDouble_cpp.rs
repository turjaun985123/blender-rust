//! Python binding for UnaryFunction1DDouble: base class for unary functions on Interface1D returning double.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction1D/BPy_UnaryFunction1DDouble.cpp";
pub const ORIGINAL_LINES: u32 = 298;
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

pub const INIT_PARAMS: &[Param] = &[Param { name: "integration", kind: "IntegrationType", required: false, default: Some("IntegrationType.MEAN") }];
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "UnaryFunction1DDouble", base: "UnaryFunction1D", doc: "Class hierarchy: UnaryFunction1D > UnaryFunction1DDouble; base class for unary functions on Interface1D returning double.", flags: PY_TPFLAGS_BASETYPE,
    init_params: INIT_PARAMS, methods: &["__init__", "__repr__", "__call__"],
    getsets: &["integration_type"],
    registered_types: &["UnaryFunction1DDouble", "DensityF1D", "Curvature2DAngleF1D", "GetCompleteViewMapDensityF1D", "GetDirectionalViewMapDensityF1D", "GetProjectedXF1D", "GetProjectedYF1D", "GetProjectedZF1D", "GetSteerableViewMapDensityF1D", "GetViewMapGradientNormF1D", "GetXF1D", "GetYF1D", "GetZF1D", "LocalAverageDepthF1D", "ZDiscontinuityF1D"],
};

#[derive(Clone, Debug, PartialEq)]
pub struct UnaryFunction1DDouble {
    pub integration: IntegrationType,
    pub result: Option<f64>,
    pub overridden: bool,
    pub alive: bool,
}
impl UnaryFunction1DDouble {
    pub fn init(args: &[PyArg]) -> Result<Self, String> {
        if args.len() > INIT_PARAMS.len() { return Err("too many arguments".to_string()); }
        let integration: IntegrationType = opt_arg(args, 0, "integration", IntegrationType::Mean)?;
        let result = None;
        let overridden = false;
        let alive = true;
        Ok(Self { integration, result, overridden, alive })
    }

    pub fn get_name(&self) -> &'static str { "UnaryFunction1DDouble" }
    /// `type: <name> - address: <ptr>` repr over a stand-in address.
    pub fn repr(&self, address: usize) -> String {
        format!("type: {} - address: {:#x}", "UnaryFunction1DDouble", address) }
    /// Dealloc: drop the wrapped functor/result; later calls fail.
    pub fn dealloc(&mut self) { self.result = None; self.alive = false; }
    pub fn integration_type(&self) -> IntegrationType { self.integration }
    pub fn set_integration_type(&mut self, value: IntegrationType) { self.integration = value; }
    /// Base `__call__(inter)`: exact-type instances are not properly
    /// overridden; a subclass functor returning Err maps to the upstream
    /// RuntimeError unless it already raised (modelled by the `raised:` prefix).
    pub fn call_with<F>(&mut self, inter: &Interface1D, mut functor: F) -> Result<f64, String>
    where F: FnMut(&Interface1D) -> Result<f64, String> {
        if !self.alive { return Err("call on deallocated object".to_string()); }
        if !self.overridden {
            return Err("__call__ method not properly overridden".to_string()); }
        match functor(inter) {
            Ok(value) => { self.result = Some(value.clone()); Ok(value) }
            Err(e) if e.starts_with("raised:") => Err(e["raised:".len()..].to_string()),
            Err(_) => Err(format!("{} __call__ method failed", "UnaryFunction1DDouble")),
        }
    }
/// Module initialization: registers ['UnaryFunction1DDouble', 'DensityF1D', 'Curvature2DAngleF1D', 'GetCompleteViewMapDensityF1D', 'GetDirectionalViewMapDensityF1D', 'GetProjectedXF1D', 'GetProjectedYF1D', 'GetProjectedZF1D', 'GetSteerableViewMapDensityF1D', 'GetViewMapGradientNormF1D', 'GetXF1D', 'GetYF1D', 'GetZF1D', 'LocalAverageDepthF1D', 'ZDiscontinuityF1D'] in order; a null
/// module or a failed type-ready step returns -1 (stopping at that type).
pub fn module_init<F>(module_present: bool, mut type_ready: F) -> Result<Vec<&'static str>, i32>
where F: FnMut(&str) -> bool {
    if !module_present { return Err(-1); }
    let mut registered = Vec::new();
    for type_name in ["UnaryFunction1DDouble", "DensityF1D", "Curvature2DAngleF1D", "GetCompleteViewMapDensityF1D", "GetDirectionalViewMapDensityF1D", "GetProjectedXF1D", "GetProjectedYF1D", "GetProjectedZF1D", "GetSteerableViewMapDensityF1D", "GetViewMapGradientNormF1D", "GetXF1D", "GetYF1D", "GetZF1D", "LocalAverageDepthF1D", "ZDiscontinuityF1D"] {
        if !type_ready(type_name) { return Err(-1); }
        registered.push(type_name);
    }
    Ok(registered)
}
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "UnaryFunction1DDouble");
        assert_eq!(TYPE_DESCRIPTOR.base, "UnaryFunction1D");
        assert_eq!(TYPE_DESCRIPTOR.flags, 1 << 10);
        assert_eq!(INIT_PARAMS.len(), 1);
        assert!(UnaryFunction1DDouble::init(&[]).is_ok());
        assert!(UnaryFunction1DDouble::init(&vec![PyArg::Float(0.0); 2]).is_err());
    }

    #[test] fn base_call_rules() {
        let mut f = UnaryFunction1DDouble::init(&[]).unwrap();
        let input = Interface1D::default();
        assert_eq!(f.call_with(&input, |_| Ok(Default::default())).unwrap_err(),
            "__call__ method not properly overridden");
        f.overridden = true;
        assert!(f.call_with(&input, |_| Ok(Default::default())).is_ok());
        assert_eq!(f.call_with(&input, |_| Err("boom".to_string())).unwrap_err(),
            "UnaryFunction1DDouble __call__ method failed");
        assert_eq!(f.call_with(&input, |_| Err("raised:ValueError".to_string())).unwrap_err(), "ValueError");
        assert!(f.repr(0x1234).starts_with("type: UnaryFunction1DDouble - address: 0x"));
        f.dealloc(); assert!(f.call_with(&input, |_| Ok(Default::default())).is_err());
    }
    #[test] fn module_registration() {
        assert_eq!(module_init(false, |_| true), Err(-1));
        assert_eq!(module_init(true, |_| true).unwrap(), vec!["UnaryFunction1DDouble", "DensityF1D", "Curvature2DAngleF1D", "GetCompleteViewMapDensityF1D", "GetDirectionalViewMapDensityF1D", "GetProjectedXF1D", "GetProjectedYF1D", "GetProjectedZF1D", "GetSteerableViewMapDensityF1D", "GetViewMapGradientNormF1D", "GetXF1D", "GetYF1D", "GetZF1D", "LocalAverageDepthF1D", "ZDiscontinuityF1D"]);
        assert_eq!(module_init(true, |_| false), Err(-1));
    }
}

//! Python binding for UnaryFunction0DDouble: base class for unary functions on Interface0D returning float value.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction0D/BPy_UnaryFunction0DDouble.cpp";
pub const ORIGINAL_LINES: u32 = 208;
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
    name: "UnaryFunction0DDouble", base: "UnaryFunction0D", doc: "UnaryFunction0D > UnaryFunction0DDouble",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()"],
    methods: &["__init__", "__repr__", "__call__"], getsets: &[], registered_types: &["UnaryFunction0DDouble", "DensityF0D", "LocalAverageDepthF0D", "Curvature2DAngleF0D", "GetProjectedXF0D", "GetProjectedYF0D", "GetProjectedZF0D", "GetXF0D", "GetYF0D", "GetZF0D", "ZDiscontinuityF0D"] };

/// Stand-in iterator target handed to `__call__(it)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interface0D { pub point: [f64; 3], pub parameter: f32,
    pub curvilinear_abscissa: f32, pub curve_nature: u16, pub density: f64 }
#[derive(Clone, Debug, PartialEq)]
pub struct UnaryFunction0DDouble { pub result: Option<f64>, pub overridden: bool, pub alive: bool }
impl UnaryFunction0DDouble {
    /// `__init__()` takes no arguments upstream.
    pub fn init(arg_count: usize) -> Result<Self, String> {
        if arg_count != 0 { return Err("invalid argument(s)".to_string()); }
        Ok(Self { result: None, overridden: false, alive: true })
    }
    pub fn repr(&self, address: usize) -> String {
        format!("type: {} - address: {:#x}", "UnaryFunction0DDouble", address)
    }
    pub fn dealloc(&mut self) { self.result = None; self.alive = false; }
    /// Base `__call__(it)`: exact-type instances are not properly
    /// overridden; a subclass functor error maps to the upstream
    /// RuntimeError unless it already raised (`raised:` prefix).
    pub fn call_with<F>(&mut self, it: &Interface0D, mut functor: F) -> Result<f64, String>
    where F: FnMut(&Interface0D) -> Result<f64, String> {
        if !self.alive { return Err("call on deallocated object".to_string()); }
        if !self.overridden {
            return Err("__call__ method not properly overridden".to_string());
        }
        match functor(it) {
            Ok(value) => { self.result = Some(value); Ok(value) }
            Err(e) if e.starts_with("raised:") => Err(e["raised:".len()..].to_string()),
            Err(_) => Err(format!("{} __call__ method failed", "UnaryFunction0DDouble")),
        }
    }
}
/// `UnaryFunction0DDouble_Init(module)`: registers ['UnaryFunction0DDouble', 'DensityF0D', 'LocalAverageDepthF0D', 'Curvature2DAngleF0D', 'GetProjectedXF0D', 'GetProjectedYF0D', 'GetProjectedZF0D', 'GetXF0D', 'GetYF0D', 'GetZF0D', 'ZDiscontinuityF0D'] in upstream order; a missing
/// module or failed type-ready step returns -1 and stops there.
pub fn module_init<F>(module_present: bool, mut type_ready: F) -> Result<Vec<&'static str>, i32>
where F: FnMut(&str) -> bool {
    if !module_present { return Err(-1); }
    let mut registered = Vec::new();
    for type_name in &["UnaryFunction0DDouble", "DensityF0D", "LocalAverageDepthF0D", "Curvature2DAngleF0D", "GetProjectedXF0D", "GetProjectedYF0D", "GetProjectedZF0D", "GetXF0D", "GetYF0D", "GetZF0D", "ZDiscontinuityF0D"] {
        if !type_ready(type_name) { return Err(-1); }
        registered.push(type_name);
    }
    Ok(registered)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_init() {
        assert_eq!(TYPE_DESCRIPTOR.name, "UnaryFunction0DDouble");
        assert_eq!(TYPE_DESCRIPTOR.base, "UnaryFunction0D");
        assert_eq!(TYPE_DESCRIPTOR.registered_types.len(), 11);
        assert!(UnaryFunction0DDouble::init(0).is_ok());
        assert!(UnaryFunction0DDouble::init(1).is_err());
    }
    #[test] fn base_call_rules() {
        let mut f = UnaryFunction0DDouble::init(0).unwrap();
        let input = Interface0D::default();
        assert_eq!(f.call_with(&input, |_| Ok(0.0)).unwrap_err(),
            "__call__ method not properly overridden");
        f.overridden = true;
        assert_eq!(f.call_with(&input, |_| Ok(0.0)).unwrap(), 0.0);
        assert_eq!(f.call_with(&input, |_| Err("boom".to_string())).unwrap_err(),
            "UnaryFunction0DDouble __call__ method failed");
        assert_eq!(f.call_with(&input, |_| Err("raised:ValueError".to_string())).unwrap_err(),
            "ValueError");
        assert!(f.repr(0x1234).starts_with("type: UnaryFunction0DDouble - address: 0x"));
        f.dealloc();
        assert!(f.call_with(&input, |_| Ok(0.0)).is_err());
    }
    #[test] fn module_registration() {
        assert_eq!(module_init(false, |_| true), Err(-1));
        assert_eq!(module_init(true, |_| true).unwrap().len(), 11);
        assert_eq!(module_init(true, |_| false), Err(-1));
    }
}

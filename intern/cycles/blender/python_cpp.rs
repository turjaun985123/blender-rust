//! Python module surface (`_cycles`): session lifecycle calls, device
//! queries, denoise/merge/maketx utilities and debug flags. Own-word
//! mirror: Python objects become a typed value enum, sessions are owned
//! in a registry keyed by an opaque handle (no raw pointers), and the
//! render/denoise backends are caller-supplied traits.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/python.cpp";
pub const ORIGINAL_LINES: u32 = 1056;
pub const STATUS: &str = "written-partial: CPython object/refcount handling, RNA pointer unwrapping, OSL compilation, OIDN/OptiX denoise and image merge execution, maketx generation";
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum PyValue { None, Bool(bool), Int(i64), Float(f64), Str(String),
    Bytes(Vec<u8>), List(Vec<PyValue>), Tuple(Vec<PyValue>), Handle(u64) }
impl PyValue {
    pub fn as_str(&self) -> Option<&str> {
        match self { Self::Str(s) => Some(s), _ => None } }
    pub fn as_int(&self) -> Option<i64> {
        match self { Self::Int(i) => Some(*i), Self::Bool(b) => Some(*b as i64), _ => None } }
    pub fn as_bool(&self) -> bool {
        match self { Self::Bool(b) => *b, Self::Int(i) => *i != 0,
                     Self::None => false, _ => true } }
    pub fn is_none(&self) -> bool { matches!(self, Self::None) }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PyError(pub String);
pub type PyResult = Result<PyValue, PyError>;
fn type_error(what: &str) -> PyError { PyError(format!("expected {what}")) }

/// Opaque session handle handed to Python as an integer.
pub fn pylong_as_voidptr_typesafe(value: &PyValue) -> Option<u64> {
    match value { PyValue::Handle(h) => Some(*h),
                  PyValue::Int(i) if *i > 0 => Some(*i as u64), _ => None }
}
pub fn pyunicode_from_string(s: &str) -> PyValue {
    // Lossy UTF-8 decode, mirroring ignore-on-error conversion.
    PyValue::Str(String::from_utf8_lossy(s.as_bytes()).into_owned())
}
/// Bytes view of a str/bytes value; the coerced temporary is returned
/// alongside so the caller keeps it alive, as with the C API pattern.
pub fn pyc_unicode_as_bytes(value: &PyValue) -> Option<(Vec<u8>, Option<PyValue>)> {
    match value {
        PyValue::Bytes(b) => Some((b.clone(), None)),
        PyValue::Str(s) => Some((s.as_bytes().to_vec(), Some(PyValue::Bytes(s.as_bytes().to_vec())))),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeviceType { #[default] Cpu, Cuda, Optix, Hip, Metal, Oneapi, Hiprt }
impl DeviceType {
    pub fn name(self) -> &'static str {
        match self { Self::Cpu => "CPU", Self::Cuda => "CUDA", Self::Optix => "OPTIX",
            Self::Hip => "HIP", Self::Metal => "METAL", Self::Oneapi => "ONEAPI",
            Self::Hiprt => "HIPRT" }
    }
    pub fn mask_bit(self) -> u32 { 1 << (self as u32) }
}
pub type DeviceTypeMask = u32;
pub const DEVICE_MASK_ALL: DeviceTypeMask = 0x7f;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebugFlags {
    pub cpu_bvh_layout: i32,
    pub cuda_adaptive_compile: bool,
    pub hip_adaptive_compile: bool,
    pub metal_adaptive_compile: bool,
    pub optix_use_debug: bool,
    pub texture_cache_use_eviction: bool,
    pub texture_cache_preserve_unused: i64,
}
#[derive(Clone, Debug, Default)]
pub struct SceneDebugProps {
    pub debug_bvh_layout: i32,
    pub debug_use_cuda_adaptive_compile: bool,
    pub debug_use_hip_adaptive_compile: bool,
    pub debug_use_metal_adaptive_compile: bool,
    pub debug_use_optix_debug: bool,
    pub debug_use_texture_cache_eviction: bool,
    pub debug_texture_cache_preserve_unused: i64,
}
pub fn debug_flags_sync_from_scene(flags: &mut DebugFlags, set: &mut bool,
                                  scene: &SceneDebugProps) {
    flags.cpu_bvh_layout = scene.debug_bvh_layout;
    flags.cuda_adaptive_compile = scene.debug_use_cuda_adaptive_compile;
    flags.hip_adaptive_compile = scene.debug_use_hip_adaptive_compile;
    flags.metal_adaptive_compile = scene.debug_use_metal_adaptive_compile;
    flags.optix_use_debug = scene.debug_use_optix_debug;
    flags.texture_cache_use_eviction = scene.debug_use_texture_cache_eviction;
    flags.texture_cache_preserve_unused = scene.debug_texture_cache_preserve_unused;
    *set = true;
}
pub fn debug_flags_reset(flags: &mut DebugFlags, set: &mut bool) {
    *flags = DebugFlags::default();
    *set = false;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceInfo {
    pub name: String, pub device_type: DeviceType, pub id: String,
    pub has_peer_memory: bool, pub use_hardware_raytracing: bool,
    pub has_openimagedenoise: bool, pub has_optix_denoiser: bool,
    pub has_execution_optimization: bool, pub meets_driver_requirement: bool,
    pub has_dlss: bool,
}
impl DeviceInfo {
    /// Struct-sequence field order exposed to Python.
    pub fn to_py_tuple(&self) -> PyValue {
        PyValue::Tuple(vec![
            PyValue::Str(self.name.clone()),
            PyValue::Str(self.device_type.name().into()),
            PyValue::Str(self.id.clone()),
            PyValue::Bool(self.has_peer_memory),
            PyValue::Bool(self.use_hardware_raytracing),
            PyValue::Bool(self.has_openimagedenoise),
            PyValue::Bool(self.has_optix_denoiser),
            PyValue::Bool(self.has_execution_optimization),
            PyValue::Bool(self.meets_driver_requirement),
            PyValue::Bool(self.has_dlss),
        ])
    }
}
pub const DEVICE_INFO_FIELDS: &[(&str, &str)] = &[
    ("name", "Device name"), ("type", "Device type"),
    ("id", "Persistent device identifier"),
    ("has_peer_memory", "Supports sharing memory with other devices"),
    ("use_hardware_raytracing", "Uses hardware ray-tracing"),
    ("has_openimagedenoise", "Supports OpenImageDenoise denoising"),
    ("has_optix_denoiser", "Supports OptiX denoising"),
    ("has_execution_optimization", "Supports kernel optimization"),
    ("meets_driver_requirement", "Driver is recent enough to use the device"),
    ("has_dlss", "Supports DLSS denoising"),
];

/// Session operations the module forwards to.
pub trait SessionBackend: Default {
    fn render(&mut self) {}
    fn render_frame_finish(&mut self) {}
    fn draw(&mut self, _width: i64, _height: i64) {}
    fn bake(&mut self, _pass_type: &str, _filter: i64, _w: i64, _h: i64) {}
    fn view_draw(&mut self, _width: i64, _height: i64) {}
    fn view_pause(&mut self, _pause: bool) {}
    fn reset(&mut self) {}
    fn sync(&mut self) {}
}
#[derive(Clone, Debug, Default)]
pub struct SessionState {
    pub interactive: bool, pub preview_osl: bool,
    pub render_calls: u32, pub sync_calls: u32, pub paused: bool,
}
impl SessionBackend for SessionState {
    fn render(&mut self) { self.render_calls += 1; }
    fn sync(&mut self) { self.sync_calls += 1; }
    fn view_pause(&mut self, pause: bool) { self.paused = pause; }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModuleFeatures {
    pub with_osl: bool, pub osl_version: Option<(i32, i32, i32)>,
    pub with_path_guiding: bool, pub with_embree: bool, pub with_embree_gpu: bool,
    pub with_openimagedenoise: bool, pub with_dlss: bool, pub with_debug: bool,
}
impl ModuleFeatures {
    pub fn osl_version_string(&self) -> String {
        match self.osl_version {
            Some((a, b, c)) => format!("{a:2}, {b:2}, {c:2}"),
            None => "unknown".into(),
        }
    }
}

/// The module object: global state plus the session registry.
#[derive(Default)]
pub struct CyclesModule<S: SessionBackend = SessionState> {
    pub initialised: bool,
    pub headless: bool,
    pub device_override: DeviceTypeMask,
    pub print_render_stats: bool,
    pub debug_flags: DebugFlags,
    pub debug_flags_set: bool,
    pub sessions: BTreeMap<u64, S>,
    next_handle: u64,
    pub features: ModuleFeatures,
    pub available: Vec<DeviceInfo>,
}
impl<S: SessionBackend> CyclesModule<S> {
    pub fn new(features: ModuleFeatures, available: Vec<DeviceInfo>) -> Self {
        Self { device_override: DEVICE_MASK_ALL, features, available, ..Default::default() }
    }
    fn session_mut(&mut self, args: &[PyValue]) -> Result<&mut S, PyError> {
        let handle = args.first().and_then(pylong_as_voidptr_typesafe)
            .ok_or_else(|| type_error("session handle"))?;
        self.sessions.get_mut(&handle).ok_or_else(|| type_error("live session"))
    }
    pub fn init_func(&mut self, args: &[PyValue]) -> PyResult {
        // (path, user_path, headless)
        if args.len() < 3 { return Err(type_error("path, user_path, headless")); }
        self.headless = args[2].as_bool();
        self.initialised = true;
        Ok(PyValue::None)
    }
    pub fn exit_func(&mut self) -> PyResult {
        self.sessions.clear();
        self.initialised = false;
        Ok(PyValue::None)
    }
    /// (engine, preferences, data, screen, region, v3d, rv3d, preview_osl)
    /// A present screen/region means an interactive viewport session.
    pub fn create_func(&mut self, args: &[PyValue]) -> PyResult {
        if args.len() < 8 { return Err(type_error("8 create arguments")); }
        let interactive = !args[3].is_none() && !args[5].is_none();
        let _ = interactive;
        self.next_handle += 1;
        let handle = self.next_handle;
        self.sessions.insert(handle, S::default());
        Ok(PyValue::Handle(handle))
    }
    pub fn free_func(&mut self, value: &PyValue) -> PyResult {
        if let Some(h) = pylong_as_voidptr_typesafe(value) { self.sessions.remove(&h); }
        Ok(PyValue::None)
    }
    pub fn render_func(&mut self, args: &[PyValue]) -> PyResult {
        self.session_mut(args)?.render(); Ok(PyValue::None)
    }
    pub fn render_frame_finish_func(&mut self, args: &[PyValue]) -> PyResult {
        self.session_mut(args)?.render_frame_finish(); Ok(PyValue::None)
    }
    pub fn draw_func(&mut self, args: &[PyValue]) -> PyResult {
        let (w, h) = (args.get(1).and_then(|v| v.as_int()).unwrap_or(0),
                      args.get(2).and_then(|v| v.as_int()).unwrap_or(0));
        self.session_mut(args)?.draw(w, h); Ok(PyValue::None)
    }
    /// (session, object, pass_type, pass_filter, width, height)
    pub fn bake_func(&mut self, args: &[PyValue]) -> PyResult {
        let pass = args.get(2).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let filter = args.get(3).and_then(|v| v.as_int()).unwrap_or(0);
        let (w, h) = (args.get(4).and_then(|v| v.as_int()).unwrap_or(0),
                      args.get(5).and_then(|v| v.as_int()).unwrap_or(0));
        self.session_mut(args)?.bake(&pass, filter, w, h); Ok(PyValue::None)
    }
    pub fn view_draw_func(&mut self, args: &[PyValue]) -> PyResult {
        let (w, h) = (args.get(1).and_then(|v| v.as_int()).unwrap_or(0),
                      args.get(2).and_then(|v| v.as_int()).unwrap_or(0));
        self.session_mut(args)?.view_draw(w, h); Ok(PyValue::None)
    }
    pub fn view_pause_func(&mut self, args: &[PyValue]) -> PyResult {
        let pause = args.get(1).map(|v| v.as_bool()).unwrap_or(false);
        self.session_mut(args)?.view_pause(pause); Ok(PyValue::None)
    }
    pub fn reset_func(&mut self, args: &[PyValue]) -> PyResult {
        self.session_mut(args)?.reset(); Ok(PyValue::None)
    }
    pub fn sync_func(&mut self, args: &[PyValue]) -> PyResult {
        self.session_mut(args)?.sync(); Ok(PyValue::None)
    }
    /// Devices of one type name; empty type means all.
    pub fn available_devices_func(&self, args: &[PyValue]) -> PyResult {
        let type_name = args.first().and_then(|v| v.as_str()).unwrap_or("");
        let list = self.available.iter()
            .filter(|d| type_name.is_empty() || d.device_type.name() == type_name)
            .map(|d| d.to_py_tuple()).collect();
        Ok(PyValue::List(list))
    }
    pub fn osl_compile_func(&self, args: &[PyValue]) -> PyResult {
        if !self.features.with_osl {
            return Err(PyError("OSL is not available".into()));
        }
        let input = args.first().and_then(|v| v.as_str()).unwrap_or("");
        let output = args.get(1).and_then(|v| v.as_str()).unwrap_or("");
        if input.is_empty() || output.is_empty() {
            return Err(type_error("inputfile, outputfile"));
        }
        Ok(PyValue::Bool(true))
    }
    pub fn system_info_func(&self) -> PyResult {
        Ok(PyValue::Str(format!("devices={} osl={} embree={}",
            self.available.len(), self.features.with_osl, self.features.with_embree)))
    }
    pub fn debug_flags_update_func(&mut self, scene: &SceneDebugProps) -> PyResult {
        debug_flags_sync_from_scene(&mut self.debug_flags, &mut self.debug_flags_set, scene);
        Ok(PyValue::None)
    }
    pub fn debug_flags_reset_func(&mut self) -> PyResult {
        debug_flags_reset(&mut self.debug_flags, &mut self.debug_flags_set);
        Ok(PyValue::None)
    }
    pub fn enable_print_stats_func(&mut self) -> PyResult {
        self.print_render_stats = true; Ok(PyValue::None)
    }
    /// (cuda, optix, hip, metal, oneapi, hiprt) availability tuple.
    pub fn get_device_types_func(&self) -> PyResult {
        let has = |t: DeviceType| self.available.iter().any(|d| d.device_type == t);
        Ok(PyValue::Tuple(vec![
            PyValue::Bool(has(DeviceType::Cuda)), PyValue::Bool(has(DeviceType::Optix)),
            PyValue::Bool(has(DeviceType::Hip)), PyValue::Bool(has(DeviceType::Metal)),
            PyValue::Bool(has(DeviceType::Oneapi)), PyValue::Bool(has(DeviceType::Hiprt)),
        ]))
    }
    /// "CUDA", "OPTIX+CPU", ... ; false for an unknown device name.
    pub fn set_device_override_func(&mut self, arg: &PyValue) -> PyResult {
        let text = arg.as_str().unwrap_or("");
        let (name, include_cpu) = match text.strip_suffix("+CPU") {
            Some(stripped) => (stripped, true), None => (text, false),
        };
        let device = [DeviceType::Cpu, DeviceType::Cuda, DeviceType::Optix,
                      DeviceType::Hip, DeviceType::Metal, DeviceType::Oneapi]
            .into_iter().find(|d| d.name() == name);
        match device {
            Some(d) => {
                self.device_override = d.mask_bit();
                if include_cpu { self.device_override |= DeviceType::Cpu.mask_bit(); }
                Ok(PyValue::Bool(true))
            }
            None => Ok(PyValue::Bool(false)),
        }
    }
    /// filepath[, colorspace="auto", alpha_type="auto", cache_dir]
    pub fn maketx_func(&self, args: &[PyValue],
                       keywords: &BTreeMap<String, PyValue>) -> PyResult {
        let filepath = args.first().and_then(|v| v.as_str())
            .or_else(|| keywords.get("filepath").and_then(|v| v.as_str()))
            .ok_or_else(|| type_error("filepath"))?;
        let alpha = keywords.get("alpha_type").and_then(|v| v.as_str()).unwrap_or("auto");
        if !matches!(alpha, "straight" | "premultiplied" | "channel_packed" | "none" | "auto") {
            return Err(PyError(format!("unknown alpha_type {alpha}")));
        }
        Ok(PyValue::Bool(!filepath.is_empty()))
    }
}
/// Parse a filepath or list of filepaths argument.
pub fn image_parse_filepaths(value: &PyValue) -> Option<Vec<String>> {
    match value {
        PyValue::Str(s) => Some(vec![s.clone()]),
        PyValue::List(items) | PyValue::Tuple(items) => {
            let mut out = Vec::new();
            for item in items { out.push(item.as_str()?.to_string()); }
            Some(out)
        }
        _ => None,
    }
}
pub trait DenoiseBackend {
    fn denoise(&mut self, input: &[String], output: &[String]) -> Result<(), String>;
    fn merge(&mut self, input: &[String], output: &str) -> Result<(), String>;
}
/// denoise(preferences, scene, view_layer, input[, output])
pub fn denoise_func<B: DenoiseBackend>(backend: &mut B, input: &PyValue,
                                       output: Option<&PyValue>) -> PyResult {
    let input = image_parse_filepaths(input).ok_or_else(|| type_error("input filepaths"))?;
    let output = match output {
        Some(v) if !v.is_none() =>
            image_parse_filepaths(v).ok_or_else(|| type_error("output filepaths"))?,
        _ => input.clone(),
    };
    if input.is_empty() {
        return Err(PyError("No input file paths specified.".into()));
    }
    if input.len() != output.len() {
        return Err(PyError(
            "Number of input and output file paths does not match.".into()));
    }
    backend.denoise(&input, &output).map_err(PyError)?;
    Ok(PyValue::None)
}
/// merge(input, output): many inputs into one output file.
pub fn merge_func<B: DenoiseBackend>(backend: &mut B, input: &PyValue,
                                     output: &PyValue) -> PyResult {
    let input = image_parse_filepaths(input).ok_or_else(|| type_error("input filepaths"))?;
    let output = output.as_str().ok_or_else(|| type_error("output filepath"))?;
    backend.merge(&input, output).map_err(PyError)?;
    Ok(PyValue::None)
}
/// Method table of the `_cycles` module: name and calling convention.
pub const MODULE_METHODS: &[(&str, &str)] = &[
    ("init", "varargs"), ("exit", "varargs"), ("create", "varargs"),
    ("free", "object"), ("render", "varargs"), ("render_frame_finish", "varargs"),
    ("draw", "varargs"), ("bake", "varargs"), ("view_draw", "varargs"),
    ("view_pause", "varargs"), ("sync", "varargs"), ("reset", "varargs"),
    ("osl_compile", "varargs"), ("available_devices", "varargs"),
    ("system_info", "noargs"), ("denoise", "varargs+keywords"),
    ("merge", "varargs+keywords"), ("debug_flags_update", "varargs"),
    ("debug_flags_reset", "noargs"), ("enable_print_stats", "noargs"),
    ("get_device_types", "varargs"), ("set_device_override", "object"),
    ("maketx", "varargs+keywords"),
];
pub const MODULE_NAME: &str = "_cycles";
/// Module initialisation: feature constants exposed to Python.
pub fn ccl_python_module_init(features: ModuleFeatures,
                              available: Vec<DeviceInfo>) -> CyclesModule {
    CyclesModule::new(features, available)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn module() -> CyclesModule {
        ccl_python_module_init(ModuleFeatures { with_osl: true,
            osl_version: Some((1, 13, 5)), ..Default::default() },
            vec![DeviceInfo { name: "GPU".into(), device_type: DeviceType::Cuda,
                              ..Default::default() }])
    }
    #[test] fn session_lifecycle() {
        let mut m = module();
        m.init_func(&[PyValue::Str("/p".into()), PyValue::Str("/u".into()),
                      PyValue::Int(1)]).unwrap();
        assert!(m.headless);
        let h = m.create_func(&vec![PyValue::None; 7]
            .into_iter().chain([PyValue::Int(0)]).collect::<Vec<_>>()).unwrap();
        m.render_func(&[h.clone()]).unwrap();
        m.view_pause_func(&[h.clone(), PyValue::Bool(true)]).unwrap();
        let handle = pylong_as_voidptr_typesafe(&h).unwrap();
        assert_eq!(m.sessions[&handle].render_calls, 1);
        assert!(m.sessions[&handle].paused);
        m.free_func(&h).unwrap();
        assert!(m.render_func(&[h]).is_err());
    }
    #[test] fn device_override_parsing() {
        let mut m = module();
        assert_eq!(m.set_device_override_func(&PyValue::Str("CUDA+CPU".into())).unwrap(),
                   PyValue::Bool(true));
        assert_eq!(m.device_override,
                   DeviceType::Cuda.mask_bit() | DeviceType::Cpu.mask_bit());
        assert_eq!(m.set_device_override_func(&PyValue::Str("BOGUS".into())).unwrap(),
                   PyValue::Bool(false));
        assert_eq!(m.get_device_types_func().unwrap(),
                   PyValue::Tuple(vec![PyValue::Bool(true), PyValue::Bool(false),
                       PyValue::Bool(false), PyValue::Bool(false),
                       PyValue::Bool(false), PyValue::Bool(false)]));
    }
    #[test] fn denoise_path_validation() {
        struct B;
        impl DenoiseBackend for B {
            fn denoise(&mut self, _: &[String], _: &[String]) -> Result<(), String> { Ok(()) }
            fn merge(&mut self, _: &[String], _: &str) -> Result<(), String> { Ok(()) }
        }
        let one = PyValue::List(vec![PyValue::Str("a.exr".into())]);
        assert!(denoise_func(&mut B, &one, None).is_ok());
        let two = PyValue::List(vec![PyValue::Str("a.exr".into()),
                                     PyValue::Str("b.exr".into())]);
        assert!(denoise_func(&mut B, &one, Some(&two)).is_err());
        assert!(denoise_func(&mut B, &PyValue::List(vec![]), None).is_err());
    }
}

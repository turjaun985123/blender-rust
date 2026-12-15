//! Conversion of `source/blender/render/hydra/python.cc`: the
//! `_bpy_hydra` Python module — engine create/free/update/render/
//! view-draw/set-setting and image-file caching, with argument parsing
//! and value conversion. CPython/RNA are stand-ins (typed values and an
//! engine registry keyed by opaque handle); dispatch logic is real.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/python.cc";
pub const ORIGINAL_LINES: u32 = 261;
pub const STATUS: &str =
    "written-partial: CPython, RNA pointers and Hydra engines are stand-ins";

pub const MODULE_NAME: &str = "_bpy_hydra";
pub const MODULE_DOC: &str = "Hydra render API";
pub const METHODS: &[&str] = &[
    "engine_create", "engine_free", "engine_update", "engine_render",
    "engine_view_draw", "engine_set_render_setting", "cache_or_get_image_file",
];

/// Stand-in for a Python object crossing the boundary.
#[derive(Clone, Debug, PartialEq)]
pub enum PyValue {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    /// RNA-wrapped datablock: (RNA type name, data pointer id).
    Rna { type_name: &'static str, data_id: i64 },
    /// Opaque engine handle returned by engine_create (PyLong pointer).
    Handle(u64),
}
impl PyValue {
    fn as_str(&self) -> Option<&str> {
        if let PyValue::String(s) = self { Some(s) } else { None }
    }
    fn as_handle(&self) -> Option<u64> {
        if let PyValue::Handle(h) = self { Some(*h) } else { None }
    }
}

/// pyrna_to_pointer: data id only when the RNA type matches.
pub fn pyrna_to_pointer(value: &PyValue, expected_type: &str) -> Option<i64> {
    match value {
        PyValue::Rna { type_name, data_id } if *type_name == expected_type => Some(*data_id),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum VtValue { Empty, Bool(bool), Int(i64), Float(f64), String(String) }

/// get_setting_val: bool before int (Python bool is an int subclass);
/// unsupported types yield an empty VtValue.
pub fn get_setting_val(value: &PyValue) -> VtValue {
    match value {
        PyValue::Bool(b) => VtValue::Bool(*b),
        PyValue::Int(i) => VtValue::Int(*i),
        PyValue::Float(f) => VtValue::Float(*f),
        PyValue::String(s) => VtValue::String(s.clone()),
        _ => VtValue::Empty,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind { Viewport, Preview, Final }
impl EngineKind {
    /// Unknown engine types fall through to Final, as upstream.
    pub fn from_type_str(s: &str) -> Self {
        match s {
            "VIEWPORT" => EngineKind::Viewport,
            "PREVIEW" => EngineKind::Preview,
            _ => EngineKind::Final,
        }
    }
}

#[derive(Clone, Debug)]
pub struct HydraEngineStandIn {
    pub kind: EngineKind,
    pub bl_engine_id: Option<i64>,
    pub render_delegate_id: String,
    pub synced: u64,
    pub rendered: u64,
    pub view_drawn: u64,
    pub settings: HashMap<String, VtValue>,
    /// GIL released around render/view_draw upstream.
    pub gil_released_during_render: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgError(pub String);
fn arg_err(func: &str) -> ArgError {
    ArgError(format!("{func}: bad argument tuple"))
}

#[derive(Default)]
pub struct HydraModule {
    engines: HashMap<u64, HydraEngineStandIn>,
    next_handle: u64,
    pub log: Vec<String>,
    /// Delegate ids whose creation fails (plugin missing).
    pub failing_delegates: Vec<String>,
    pub image_file_cache: HashMap<i64, String>,
}
impl HydraModule {
    pub fn new() -> Self { HydraModule { next_handle: 1, ..Default::default() } }

    /// engine_create(engine, engine_type, render_delegate_id) -> handle
    /// (0/null handle when delegate creation throws).
    pub fn engine_create(&mut self, args: &[PyValue]) -> Result<PyValue, ArgError> {
        let (pyengine, engine_type, delegate) = match args {
            [e, t, d] => (e, t.as_str(), d.as_str()),
            _ => return Err(arg_err("engine_create")),
        };
        let (Some(engine_type), Some(delegate)) = (engine_type, delegate) else {
            return Err(arg_err("engine_create"));
        };
        let bl_engine_id = pyrna_to_pointer(pyengine, "RenderEngine");
        self.log.push(format!("Engine {engine_type}"));
        if self.failing_delegates.iter().any(|d| d == delegate) {
            self.log.push(format!("Cannot create render delegate: {delegate}"));
            return Ok(PyValue::Handle(0));
        }
        let handle = self.next_handle;
        self.next_handle += 1;
        self.engines.insert(handle, HydraEngineStandIn {
            kind: EngineKind::from_type_str(engine_type),
            bl_engine_id,
            render_delegate_id: delegate.into(),
            synced: 0, rendered: 0, view_drawn: 0,
            settings: HashMap::new(), gil_released_during_render: false,
        });
        Ok(PyValue::Handle(handle))
    }

    pub fn engine_free(&mut self, args: &[PyValue]) -> Result<PyValue, ArgError> {
        let handle = match args { [h] => h.as_handle(), _ => None }
            .ok_or_else(|| arg_err("engine_free"))?;
        self.engines.remove(&handle);
        Ok(PyValue::None)
    }

    /// engine_update(engine, depsgraph, context): sync.
    pub fn engine_update(&mut self, args: &[PyValue]) -> Result<PyValue, ArgError> {
        let (handle, depsgraph, context) = match args {
            [h, d, c] => (h.as_handle(), d, c),
            _ => return Err(arg_err("engine_update")),
        };
        let handle = handle.ok_or_else(|| arg_err("engine_update"))?;
        let _depsgraph_id = pyrna_to_pointer(depsgraph, "Depsgraph");
        let _context_id = pyrna_to_pointer(context, "Context");
        if let Some(e) = self.engines.get_mut(&handle) {
            e.synced += 1;
        }
        Ok(PyValue::None)
    }

    pub fn engine_render(&mut self, args: &[PyValue]) -> Result<PyValue, ArgError> {
        let handle = match args { [h] => h.as_handle(), _ => None }
            .ok_or_else(|| arg_err("engine_render"))?;
        if let Some(e) = self.engines.get_mut(&handle) {
            e.gil_released_during_render = true;
            e.rendered += 1;
        }
        Ok(PyValue::None)
    }

    /// engine_view_draw(engine, context): viewport engines only render
    /// with a context; other kinds are a no-op here.
    pub fn engine_view_draw(&mut self, args: &[PyValue]) -> Result<PyValue, ArgError> {
        let (handle, _context) = match args {
            [h, c] => (h.as_handle(), c),
            _ => return Err(arg_err("engine_view_draw")),
        };
        let handle = handle.ok_or_else(|| arg_err("engine_view_draw"))?;
        if let Some(e) = self.engines.get_mut(&handle) {
            if e.kind == EngineKind::Viewport {
                e.gil_released_during_render = true;
                e.view_drawn += 1;
            }
        }
        Ok(PyValue::None)
    }

    /// engine_set_render_setting(engine, key, value)
    pub fn engine_set_render_setting(&mut self, args: &[PyValue])
                                     -> Result<PyValue, ArgError> {
        let (handle, key, value) = match args {
            [h, k, v] => (h.as_handle(), k.as_str(), v),
            _ => return Err(arg_err("engine_set_render_setting")),
        };
        let (Some(handle), Some(key)) = (handle, key) else {
            return Err(arg_err("engine_set_render_setting"));
        };
        if let Some(e) = self.engines.get_mut(&handle) {
            e.settings.insert(key.into(), get_setting_val(value));
        }
        Ok(PyValue::None)
    }

    /// cache_or_get_image_file(context, image) -> path string. Cached
    /// images return their existing path.
    pub fn cache_or_get_image_file(&mut self, args: &[PyValue])
                                   -> Result<PyValue, ArgError> {
        let (_context, image) = match args {
            [c, i] => (c.as_handle(), i.as_handle()),
            _ => return Err(arg_err("cache_or_get_image_file")),
        };
        let image_id = image.ok_or_else(|| arg_err("cache_or_get_image_file"))? as i64;
        let path = self.image_file_cache.entry(image_id)
            .or_insert_with(|| format!("/tmp/hydra_image_{image_id}.png"))
            .clone();
        Ok(PyValue::String(path))
    }

    pub fn engine(&self, handle: u64) -> Option<&HydraEngineStandIn> {
        self.engines.get(&handle)
    }
    pub fn dispatch(&mut self, method: &str, args: &[PyValue])
                    -> Result<PyValue, ArgError> {
        match method {
            "engine_create" => self.engine_create(args),
            "engine_free" => self.engine_free(args),
            "engine_update" => self.engine_update(args),
            "engine_render" => self.engine_render(args),
            "engine_view_draw" => self.engine_view_draw(args),
            "engine_set_render_setting" => self.engine_set_render_setting(args),
            "cache_or_get_image_file" => self.cache_or_get_image_file(args),
            _ => Err(ArgError(format!("unknown method {method}"))),
        }
    }
}

/// BPyInit_hydra: module definition (name, doc, methods, -1 state size).
pub fn module_def() -> (&'static str, &'static str, &'static [&'static str], i32) {
    (MODULE_NAME, MODULE_DOC, METHODS, -1)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rna(t: &'static str, id: i64) -> PyValue { PyValue::Rna { type_name: t, data_id: id } }
    #[test]
    fn create_dispatch_and_lifecycle() {
        let mut m = HydraModule::new();
        let h = m.dispatch("engine_create", &[
            rna("RenderEngine", 5), PyValue::String("VIEWPORT".into()),
            PyValue::String("HdStormRendererPlugin".into())]).unwrap();
        let PyValue::Handle(handle) = h else { panic!("handle") };
        assert_eq!(m.engine(handle).unwrap().kind, EngineKind::Viewport);
        assert_eq!(m.engine(handle).unwrap().bl_engine_id, Some(5));
        m.dispatch("engine_update", &[h.clone(), rna("Depsgraph", 1), rna("Context", 2)]).unwrap();
        m.dispatch("engine_view_draw", &[h.clone(), rna("Context", 2)]).unwrap();
        assert_eq!(m.engine(handle).unwrap().synced, 1);
        assert_eq!(m.engine(handle).unwrap().view_drawn, 1);
        m.dispatch("engine_free", &[h]).unwrap();
        assert!(m.engine(handle).is_none());
    }
    #[test]
    fn unknown_type_is_final_and_failure_is_null_handle() {
        let mut m = HydraModule::new();
        m.failing_delegates.push("Missing".into());
        let h = m.engine_create(&[PyValue::None,
            PyValue::String("WHATEVER".into()),
            PyValue::String("Missing".into())]).unwrap();
        assert_eq!(h, PyValue::Handle(0));
        let h = m.engine_create(&[PyValue::None,
            PyValue::String("WHATEVER".into()),
            PyValue::String("HdEmbreeRendererPlugin".into())]).unwrap();
        let PyValue::Handle(handle) = h else { panic!() };
        assert_eq!(m.engine(handle).unwrap().kind, EngineKind::Final);
    }
    #[test]
    fn setting_value_conversion_bool_before_int() {
        assert_eq!(get_setting_val(&PyValue::Bool(true)), VtValue::Bool(true));
        assert_eq!(get_setting_val(&PyValue::Int(3)), VtValue::Int(3));
        assert_eq!(get_setting_val(&PyValue::None), VtValue::Empty);
        let mut m = HydraModule::new();
        assert!(m.engine_create(&[PyValue::None]).is_err());
        let p1 = m.cache_or_get_image_file(
            &[PyValue::Handle(1), PyValue::Handle(9)]).unwrap();
        let p2 = m.cache_or_get_image_file(
            &[PyValue::Handle(1), PyValue::Handle(9)]).unwrap();
        assert_eq!(p1, p2);
    }
}

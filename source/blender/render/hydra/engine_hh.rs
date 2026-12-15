//! Conversion of `source/blender/render/hydra/engine.hh`: the Hydra
//! Engine base class layout — render delegate, render index, scene
//! index delegates, task delegates — and its virtual interface, which
//! Final/Viewport/Preview engines specialise.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/engine.hh";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str =
    "written-partial: pxr Hd/Hgi objects and Blender context types are stand-ins";

pub const LOG_HYDRA_RENDER: &str = "hydra.render";
pub const FREE_CAMERA_PATH: &str = "/freeCamera";
pub const RENDER_TASK_PATH: &str = "/renderTask";
pub const LIGHT_TASKS_PATH: &str = "/lightTasks";
pub const SCENE_PATH: &str = "/scene";
pub const USD_SCENE_PATH: &str = "/usd_scene";
pub const STORM_DELEGATE: &str = "HdStormRendererPlugin";

#[derive(Clone, Debug, PartialEq)]
pub enum VtValue {
    Empty, Bool(bool), Int(i64), Float(f64), String(String),
}
impl VtValue {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            VtValue::Float(v) => Some(*v),
            VtValue::Int(v) => Some(*v as f64),
            _ => None,
        }
    }
}

/// Which scene-export path sync() takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportMethod { Hydra, Usd }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuBackend { None, Any, OpenGl, Metal, Vulkan }

/// Hgi token for a GPU backend; empty token selects the platform Hgi.
pub fn hgi_token(backend: GpuBackend) -> Option<&'static str> {
    match backend {
        GpuBackend::Metal => Some("Metal"),
        GpuBackend::OpenGl => Some("OpenGL"),
        GpuBackend::Vulkan => Some("Vulkan"),
        GpuBackend::None | GpuBackend::Any => None,
    }
}

/// Base-class state. Deletion order upstream is field order (Hgi driver
/// outlives delegate, etc.); here ownership is explicit flags/ids.
#[derive(Clone, Debug)]
pub struct EngineBase {
    pub render_delegate_name: String,
    pub bl_engine_id: i64,
    pub bl_engine_type_flag: u32,
    pub depsgraph_id: Option<i64>,
    pub context_id: Option<i64>,
    pub scene_id: Option<i64>,
    pub has_hgi: bool,
    pub hgi_token: Option<&'static str>,
    pub has_render_delegate: bool,
    pub has_render_index: bool,
    pub free_camera_id: String,
    pub hydra_scene_index_path: Option<String>,
    pub has_usd_scene_delegate: bool,
    pub has_task_scene_index: bool,
    pub gpu_render_task: bool,
    pub has_light_tasks: bool,
    pub has_hd_engine: bool,
    pub render_settings: HashMap<String, VtValue>,
    pub render_stats: HashMap<String, f64>,
}
impl EngineBase {
    pub fn uses_gpu_context(&self) -> bool {
        self.bl_engine_type_flag & (1 << 7) != 0 // RE_USE_GPU_CONTEXT
    }
    pub fn uses_materialx(&self) -> bool {
        self.bl_engine_type_flag & (1 << 10) != 0 // RE_USE_MATERIALX
    }
    pub fn set_render_setting(&mut self, key: &str, val: VtValue) {
        self.render_settings.insert(key.into(), val);
    }
    pub fn renderer_percent_done(&self) -> f32 {
        self.render_stats.get("percentDone").copied().unwrap_or(0.0) as f32
    }
}

/// Virtual interface implemented by the concrete engines.
pub trait HydraEngine {
    fn base(&self) -> &EngineBase;
    fn base_mut(&mut self) -> &mut EngineBase;
    fn render(&mut self);
    fn camera_object(&self) -> Option<i64>;
    fn notify_status(&mut self, progress: f32, title: &str, info: &str);
    fn set_render_setting(&mut self, key: &str, val: VtValue) {
        self.base_mut().set_render_setting(key, val);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hgi_tokens() {
        assert_eq!(hgi_token(GpuBackend::Vulkan), Some("Vulkan"));
        assert_eq!(hgi_token(GpuBackend::None), None);
        assert_eq!(hgi_token(GpuBackend::Any), None);
    }
    #[test]
    fn vt_value_numeric() {
        assert_eq!(VtValue::Int(3).as_f64(), Some(3.0));
        assert_eq!(VtValue::String("x".into()).as_f64(), None);
    }
}

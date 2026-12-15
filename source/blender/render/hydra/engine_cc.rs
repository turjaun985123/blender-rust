//! Conversion of `source/blender/render/hydra/engine.cc`: Hydra engine
//! construction (render delegate, Hgi driver, task delegates), scene
//! sync (fast Hydra scene-index path vs slow USD export), render
//! settings, progress and task assembly. pxr objects are stand-ins;
//! the construction/sync/task-order logic follows upstream.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/engine.cc";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str =
    "written-partial: pxr render delegate/scene indices and depsgraph are stand-ins";

pub const RE_USE_GPU_CONTEXT: u32 = 1 << 7;
pub const RE_USE_MATERIALX: u32 = 1 << 10;
pub const STORM_DELEGATE: &str = "HdStormRendererPlugin";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuBackend { None, Any, OpenGl, Metal, Vulkan }
pub fn hgi_token(backend: GpuBackend) -> Option<&'static str> {
    match backend {
        GpuBackend::Metal => Some("Metal"),
        GpuBackend::OpenGl => Some("OpenGL"),
        GpuBackend::Vulkan => Some("Vulkan"),
        GpuBackend::None | GpuBackend::Any => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum VtValue { Empty, Bool(bool), Int(i64), Float(f64), String(String) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportMethod { Hydra, Usd }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlphaMode { Premul, Straight, Sky }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskKind { Skydome, SimpleLight, Render }

#[derive(Clone, Debug)]
pub struct Engine {
    pub render_delegate_name: String,
    pub bl_engine_type_flag: u32,
    pub depsgraph_id: Option<i64>,
    pub context_id: Option<i64>,
    pub scene_id: Option<i64>,
    pub scene_alpha_mode: AlphaMode,
    pub export_method: ExportMethod,
    pub hgi_token: Option<&'static str>,
    pub has_hgi_driver: bool,
    pub free_camera_path: String,
    pub camera_object_id: Option<i64>,
    pub hydra_scene_index_path: Option<String>,
    pub hydra_scene_populated: u64,
    pub usd_scene_delegate: bool,
    pub usd_scene_populated: u64,
    /// Scene-index filter chain applied on the fast path, in order.
    pub scene_index_filters: Vec<&'static str>,
    pub task_scene_index_inserted: bool,
    pub gpu_render_task: bool,
    pub render_task_camera: String,
    pub has_light_tasks: bool,
    pub light_tasks_camera: Option<String>,
    pub render_settings: HashMap<String, VtValue>,
    pub render_stats: HashMap<String, f64>,
    pub log: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineCreateError(pub String);

impl Engine {
    /// Construction fails when the named render delegate plugin cannot
    /// be created (upstream throws std::runtime_error).
    pub fn new(render_delegate_name: &str, bl_engine_type_flag: u32,
               backend: GpuBackend, delegate_available: bool)
               -> Result<Engine, EngineCreateError> {
        if !delegate_available {
            return Err(EngineCreateError(format!(
                "Cannot create render delegate: {render_delegate_name}")));
        }
        let use_gpu = bl_engine_type_flag & RE_USE_GPU_CONTEXT != 0;
        let mut engine = Engine {
            render_delegate_name: render_delegate_name.into(),
            bl_engine_type_flag,
            depsgraph_id: None, context_id: None, scene_id: None,
            scene_alpha_mode: AlphaMode::Premul,
            export_method: ExportMethod::Hydra,
            hgi_token: if use_gpu { hgi_token(backend) } else { None },
            has_hgi_driver: use_gpu,
            free_camera_path: "/freeCamera".into(),
            camera_object_id: None,
            hydra_scene_index_path: None, hydra_scene_populated: 0,
            usd_scene_delegate: false, usd_scene_populated: 0,
            scene_index_filters: Vec::new(),
            task_scene_index_inserted: true,
            // GPU render task only for OpenGL GPU-context engines.
            gpu_render_task: use_gpu && backend == GpuBackend::OpenGl,
            render_task_camera: "/freeCamera".into(),
            has_light_tasks: false, light_tasks_camera: None,
            render_settings: HashMap::new(), render_stats: HashMap::new(),
            log: Vec::new(),
        };
        // Light tasks exist only for Storm.
        if render_delegate_name == STORM_DELEGATE {
            engine.has_light_tasks = true;
            engine.light_tasks_camera = Some("/freeCamera".into());
        }
        Ok(engine)
    }

    pub fn uses_materialx(&self) -> bool {
        self.bl_engine_type_flag & RE_USE_MATERIALX != 0
    }

    /// Sync scene + camera. Fast path populates the Hydra scene index
    /// (creating it, with its filter chain, on first use) and drops any
    /// USD delegate; slow path clears the Hydra index and populates the
    /// USD scene delegate.
    pub fn sync(&mut self, depsgraph_id: i64, context_id: Option<i64>,
                scene_id: i64, export_method: ExportMethod,
                camera_object_id: Option<i64>) {
        self.depsgraph_id = Some(depsgraph_id);
        self.context_id = context_id;
        self.scene_id = Some(scene_id);
        self.export_method = export_method;
        match export_method {
            ExportMethod::Hydra => {
                self.usd_scene_delegate = false;
                if self.hydra_scene_index_path.is_none() {
                    self.hydra_scene_index_path = Some("/scene".into());
                    self.scene_index_filters = vec![
                        "ExtComputationPrimvarPruning",
                        "Flattening",
                        "MaterialBindingsResolving",
                    ];
                }
                self.hydra_scene_populated += 1;
            }
            ExportMethod::Usd => {
                // Hydra index is cleared but kept for a later fast sync.
                if !self.usd_scene_delegate {
                    self.usd_scene_delegate = true;
                }
                self.usd_scene_populated += 1;
            }
        }
        self.camera_object_id = camera_object_id;
    }

    pub fn set_render_setting(&mut self, key: &str, val: VtValue) {
        self.render_settings.insert(key.into(), val);
    }

    pub fn renderer_percent_done(&self) -> f32 {
        self.render_stats.get("percentDone").copied().unwrap_or(0.0) as f32
    }

    /// Task order: skydome (unless premultiplied alpha or macOS, where
    /// it crashes), simple light, then the render task.
    pub fn tasks(&self, is_macos: bool) -> Vec<TaskKind> {
        let mut res = Vec::new();
        if self.has_light_tasks {
            if self.scene_alpha_mode != AlphaMode::Premul && !is_macos {
                res.push(TaskKind::Skydome);
            }
            res.push(TaskKind::SimpleLight);
        }
        res.push(TaskKind::Render);
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_delegate_errors() {
        let err = Engine::new("Nope", 0, GpuBackend::None, false).unwrap_err();
        assert!(err.0.contains("Nope"));
    }
    #[test]
    fn storm_gets_light_tasks_and_gpu_task_rules() {
        let e = Engine::new(STORM_DELEGATE, RE_USE_GPU_CONTEXT,
                            GpuBackend::OpenGl, true).unwrap();
        assert!(e.has_light_tasks && e.gpu_render_task);
        assert_eq!(e.hgi_token, Some("OpenGL"));
        let v = Engine::new(STORM_DELEGATE, RE_USE_GPU_CONTEXT,
                            GpuBackend::Vulkan, true).unwrap();
        assert!(!v.gpu_render_task);
        let cpu = Engine::new("HdEmbreeRendererPlugin", 0,
                              GpuBackend::None, true).unwrap();
        assert!(!cpu.has_light_tasks && !cpu.has_hgi_driver);
        assert_eq!(cpu.tasks(false), [TaskKind::Render]);
    }
    #[test]
    fn sync_paths_and_task_order() {
        let mut e = Engine::new(STORM_DELEGATE, 0, GpuBackend::None, true).unwrap();
        e.sync(1, Some(2), 3, ExportMethod::Hydra, Some(9));
        assert_eq!(e.hydra_scene_index_path.as_deref(), Some("/scene"));
        assert_eq!(e.scene_index_filters.len(), 3);
        e.sync(1, None, 3, ExportMethod::Usd, Some(9));
        assert!(e.usd_scene_delegate && e.usd_scene_populated == 1);
        e.sync(1, None, 3, ExportMethod::Hydra, Some(9));
        assert!(!e.usd_scene_delegate && e.hydra_scene_populated == 2);
        e.scene_alpha_mode = AlphaMode::Straight;
        assert_eq!(e.tasks(false),
                   [TaskKind::Skydome, TaskKind::SimpleLight, TaskKind::Render]);
        assert_eq!(e.tasks(true), [TaskKind::SimpleLight, TaskKind::Render]);
        e.scene_alpha_mode = AlphaMode::Premul;
        assert_eq!(e.tasks(false), [TaskKind::SimpleLight, TaskKind::Render]);
        assert_eq!(e.renderer_percent_done(), 0.0);
        e.render_stats.insert("percentDone".into(), 42.5);
        assert_eq!(e.renderer_percent_done(), 42.5);
    }
}

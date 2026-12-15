//! Rust mirror of `engines/eevee/eevee_engine.cc`.
//! CPU-mirror: engine instance vending, static free, final-render entry
//! (per-view instance recreation), pass update hook, and the registered
//! RenderEngineType descriptor. Rendering itself is recorded, not run.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_engine.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 110;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// RenderEngineType flag bits (RE_* stand-in values).
pub mod engine_flags {
    pub const INTERNAL: u32 = 1 << 0;
    pub const USE_PREVIEW: u32 = 1 << 1;
    pub const USE_STEREO_VIEWPORT: u32 = 1 << 2;
    pub const USE_GPU_CONTEXT: u32 = 1 << 3;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderEngineTypeDesc {
    pub idname: &'static str,
    pub name: &'static str,
    pub flag: u32,
    pub render: Option<&'static str>,
    pub update_render_passes: Option<&'static str>,
    pub update: Option<&'static str>,
    pub render_frame_finish: Option<&'static str>,
    pub draw: Option<&'static str>,
    pub bake: Option<&'static str>,
    pub view_update: Option<&'static str>,
    pub view_draw: Option<&'static str>,
    pub view_pause: Option<&'static str>,
    pub view_resume: Option<&'static str>,
    pub view_use_backface_culling: Option<&'static str>,
    pub update_script_node: Option<&'static str>,
    pub update_custom_camera: Option<&'static str>,
    pub has_rna_ext: bool,
}

/// `DRW_engine_viewport_eevee_type`.
pub const ENGINE_TYPE: RenderEngineTypeDesc = RenderEngineTypeDesc {
    idname: "BLENDER_EEVEE",
    name: "EEVEE",
    flag: engine_flags::INTERNAL | engine_flags::USE_PREVIEW
        | engine_flags::USE_STEREO_VIEWPORT | engine_flags::USE_GPU_CONTEXT,
    render: Some("eevee_render"),
    update_render_passes: Some("eevee_render_update_passes"),
    update: None,
    render_frame_finish: None,
    draw: None,
    bake: None,
    view_update: None,
    view_draw: None,
    view_pause: None,
    view_resume: None,
    view_use_backface_culling: None,
    update_script_node: None,
    update_custom_camera: None,
    has_rna_ext: false,
};

/// Stand-in Eevee instance.
#[derive(Debug, Clone, Default)]
pub struct Instance {
    pub id: u64,
    pub initialized: bool,
    pub size: [i32; 2],
    pub rect: [i32; 4],
    pub visible_rect: [i32; 4],
    pub camera_object: Option<u64>,
    pub rendered_views: Vec<String>,
    pub metadata_stored: u32,
    pub passes_updated: u32,
}

impl Instance {
    pub fn new(id: u64) -> Self {
        Self { id, ..Self::default() }
    }
    pub fn init(&mut self, size: [i32; 2], rect: [i32; 4],
        visible_rect: [i32; 4], camera_object: Option<u64>) {
        self.size = size;
        self.rect = rect;
        self.visible_rect = visible_rect;
        self.camera_object = camera_object;
        self.initialized = true;
    }
    pub fn render_frame(&mut self, view_name: &str) {
        self.rendered_views.push(view_name.to_string());
    }
    pub fn store_metadata(&mut self) { self.metadata_stored += 1; }
    pub fn update_passes(&mut self) { self.passes_updated += 1; }
}

/// `eevee::Engine` pointer object.
#[derive(Debug, Default)]
pub struct Engine {
    next_instance_id: u64,
    pub static_freed: bool,
    pub shader_module_frees: u32,
}

impl Engine {
    pub fn new() -> Self { Self::default() }
    /// `create_instance` -> new Instance.
    pub fn create_instance(&mut self) -> Instance {
        self.next_instance_id += 1;
        self.static_freed = false;
        Instance::new(self.next_instance_id)
    }
    /// `free_static` -> ShaderModule::module_free().
    pub fn free_static(&mut self) {
        self.static_freed = true;
        self.shader_module_frees += 1;
    }
}

/// One view of a final render (`eevee_render_to_image` lambda inputs).
#[derive(Debug, Clone)]
pub struct RenderViewJob {
    pub view_name: String,
    pub resolution: [i32; 2],
    pub view_rect: [i32; 4],
    pub camera_object: Option<u64>,
}

/// `eevee_render`: DRW_render_to_image drives per-view jobs; the instance
/// is deleted and recreated per view (multiview leak workaround, and it
/// must be created with an active DRWContext). Metadata is stored via
/// the second callback. Returns the last instance for inspection.
pub fn eevee_render(engine: &mut Engine, jobs: &[RenderViewJob]) -> Option<Instance> {
    let mut instance: Option<Instance> = None;
    for job in jobs {
        // delete instance; instance = new Instance();
        instance = Some(engine.create_instance());
        let inst = instance.as_mut().unwrap();
        let rect = job.view_rect;
        let visible_rect = rect;
        inst.init(job.resolution, rect, visible_rect, job.camera_object);
        inst.render_frame(&job.view_name);
    }
    if let Some(inst) = &mut instance {
        inst.store_metadata();
    }
    instance
}

/// `eevee_render_update_passes` -> Instance::update_passes.
pub fn eevee_render_update_passes(instance: &mut Instance) {
    instance.update_passes();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn engine_type_and_render() {
        assert_eq!(ENGINE_TYPE.idname, "BLENDER_EEVEE");
        assert_eq!(ENGINE_TYPE.render, Some("eevee_render"));
        assert!(ENGINE_TYPE.flag & engine_flags::USE_GPU_CONTEXT != 0);
        let mut engine = Engine::new();
        let jobs = vec![
            RenderViewJob { view_name: "left".to_string(),
                resolution: [1920, 1080], view_rect: [0, 1920, 0, 1080],
                camera_object: Some(1) },
            RenderViewJob { view_name: "right".to_string(),
                resolution: [1920, 1080], view_rect: [0, 1920, 0, 1080],
                camera_object: Some(1) },
        ];
        let inst = eevee_render(&mut engine, &jobs).unwrap();
        // Recreated per view: only the last view is on the final instance.
        assert_eq!(inst.rendered_views, vec!["right".to_string()]);
        assert_eq!(inst.metadata_stored, 1);
        engine.free_static();
        assert!(engine.static_freed);
    }
}

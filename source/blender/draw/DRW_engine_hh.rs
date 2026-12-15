//! Rust mirror of `source/blender/draw/DRW_engine.hh` (draw engine API).
//! CPU-mirror: declared entry points as descriptors plus lifecycle state
//! machine for module/GPU-context/locks. Stand-in handles; no drawing.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/DRW_engine.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 219;
/// Conversion status of this file.
pub const STATUS: &str = "written";

macro_rules! handle {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        pub struct $name(pub u64);
    };
}
handle!(DrwInstanceDataList);
handle!(GhostIContext);
handle!(ARegion);
handle!(BlfDrawParams);
handle!(BlfStyle);
handle!(Depsgraph);
handle!(DrwData);
handle!(GpuMaterial);
handle!(GpuOffScreen);
handle!(GpuVertFormat);
handle!(GpuViewport);
handle!(Id);
handle!(Main);
handle!(Object);
handle!(RegionView3D);
handle!(Render);
handle!(RenderEngine);
handle!(RenderEngineType);
handle!(Scene);
handle!(View3D);
handle!(ViewLayer);
handle!(BContext);
handle!(Rcti);

/// `bke::AttrType` forward declaration (int16-backed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum AttrType {
    Float = 0, Int32 = 1, Float2 = 2, Float3 = 3, ColorByte = 4,
    ColorFloat = 5, Bool = 6, Int8 = 7, Int16 = 8, Float4x4 = 9,
    String = 10, Quat = 11, Int32_2D = 12,
}

/// `eDRWSelectStage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SelectStage { Pre = 1, Post = 2 }

pub type SelectPassFn = fn(SelectStage, u64) -> bool;
pub type ObjectFilterFn = fn(Object, u64) -> bool;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OffscreenRenderOptions {
    pub is_image_render: bool,
    pub draw_background: bool,
    pub do_color_management: bool,
    pub has_context: bool,
    pub has_viewport: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SelectLoopOptions {
    pub draw_surface: bool,
    pub use_nearest: bool,
    pub do_material_sub_selection: bool,
    pub has_rect: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DepthLoopOptions {
    pub use_gpencil: bool,
    pub use_only_selected: bool,
    pub use_only_active_object: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiGroup {
    Registration, DrawLoops, GreasePencilRender, RenderContext, Locks,
    GpuContext, Xr, CacheGc, ViewportData, AttributeAliases,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiEntry {
    pub name: &'static str,
    pub group: ApiGroup,
    pub returns_value: bool,
    pub note: &'static str,
}

macro_rules! api {
    ($name:literal, $group:expr, $ret:expr, $note:literal) => {
        ApiEntry { name: $name, group: $group, returns_value: $ret, note: $note }
    };
}

pub const API: &[ApiEntry] = &[
    api!("DRW_engines_register", ApiGroup::Registration, false, "register all draw engines"),
    api!("DRW_engines_free", ApiGroup::Registration, false, "free engine types"),
    api!("DRW_module_init", ApiGroup::Registration, false, "module init"),
    api!("DRW_module_exit", ApiGroup::Registration, false, "module exit"),
    api!("DRW_engine_external_free", ApiGroup::Registration, false, "free per-region external data"),
    api!("DRW_draw_view", ApiGroup::DrawLoops, false, "everything starts here: cache+render per engine/mode"),
    api!("DRW_draw_region_engine_info", ApiGroup::DrawLoops, false, "engine info text"),
    api!("DRW_draw_render_loop_offscreen", ApiGroup::DrawLoops, false, "offscreen render; context/viewport optional"),
    api!("DRW_draw_select_loop", ApiGroup::DrawLoops, false, "object-mode select loop"),
    api!("DRW_draw_depth_loop", ApiGroup::DrawLoops, false, "auto-depth/depth queries"),
    api!("DRW_draw_select_id", ApiGroup::DrawLoops, false, "draw selection ids"),
    api!("DRW_draw_in_progress", ApiGroup::DrawLoops, true, "prevent nested draw calls"),
    api!("DRW_render_check_grease_pencil", ApiGroup::GreasePencilRender, true, "viewport exclusion / GP ids / node GP"),
    api!("DRW_render_gpencil", ApiGroup::GreasePencilRender, false, "GP over engine output; creates DRWContext"),
    api!("DRW_render_context_enable", ApiGroup::RenderContext, false, "enable render context"),
    api!("DRW_render_context_disable", ApiGroup::RenderContext, false, "disable render context"),
    api!("DRW_mutexes_init", ApiGroup::Locks, false, "init mutexes"),
    api!("DRW_mutexes_exit", ApiGroup::Locks, false, "exit mutexes"),
    api!("DRW_lock_start", ApiGroup::Locks, false, "lock DRW manager vs concurrent context use"),
    api!("DRW_lock_end", ApiGroup::Locks, false, "unlock DRW manager"),
    api!("DRW_submission_start", ApiGroup::Locks, false, "gpu::Shader critical section"),
    api!("DRW_submission_end", ApiGroup::Locks, false, "end shader critical section"),
    api!("DRW_gpu_context_create", ApiGroup::GpuContext, false, "create context"),
    api!("DRW_gpu_context_destroy", ApiGroup::GpuContext, false, "destroy context"),
    api!("DRW_gpu_context_enable", ApiGroup::GpuContext, false, "bind thread; creates in background mode"),
    api!("DRW_gpu_context_try_enable", ApiGroup::GpuContext, true, "false if context absent"),
    api!("DRW_gpu_context_is_enabled", ApiGroup::GpuContext, true, "enabled on calling thread"),
    api!("DRW_gpu_context_disable", ApiGroup::GpuContext, false, "unbind thread"),
    api!("DRW_gpu_context_enable_ex", ApiGroup::GpuContext, false, "never use; closing Blender only"),
    api!("DRW_gpu_context_disable_ex", ApiGroup::GpuContext, false, "never use; closing Blender only"),
    api!("DRW_system_gpu_render_context_enable", ApiGroup::GpuContext, false, "system context first"),
    api!("DRW_system_gpu_render_context_disable", ApiGroup::GpuContext, false, "system context last"),
    api!("DRW_blender_gpu_render_context_enable", ApiGroup::GpuContext, false, "then blender context"),
    api!("DRW_blender_gpu_render_context_disable", ApiGroup::GpuContext, false, "then disable blender"),
    api!("DRW_gpu_context_release", ApiGroup::GpuContext, true, "release, return prior state"),
    api!("DRW_gpu_context_activate", ApiGroup::GpuContext, false, "activate with saved state"),
    api!("DRW_system_gpu_context_get", ApiGroup::Xr, true, "WITH_XR_OPENXR only"),
    api!("DRW_xr_blender_gpu_context_get", ApiGroup::Xr, true, "WITH_XR_OPENXR only"),
    api!("DRW_xr_drawing_begin", ApiGroup::Xr, false, "WITH_XR_OPENXR only"),
    api!("DRW_xr_drawing_end", ApiGroup::Xr, false, "WITH_XR_OPENXR only"),
    api!("DRW_cache_free_old_batches", ApiGroup::CacheGc, false, "garbage collection"),
    api!("DRW_cache_free_old_subdiv", ApiGroup::CacheGc, false, "free GC subdivision data"),
    api!("DRW_viewport_data_create", ApiGroup::ViewportData, true, "create DRWData"),
    api!("DRW_viewport_data_free", ApiGroup::ViewportData, false, "free DRWData"),
    api!("DRW_cdlayer_attr_aliases_add", ApiGroup::AttributeAliases, false, "custom-data layer aliases into vert format"),
];

pub fn api_in_group(group: ApiGroup) -> Vec<&'static ApiEntry> {
    API.iter().filter(|e| e.group == group).collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EngineModuleState {
    pub engines_registered: bool,
    pub module_initialized: bool,
    pub mutexes_initialized: bool,
    pub lock_depth: u32,
    pub submission_depth: u32,
    pub gpu_context_exists: bool,
    pub gpu_context_enabled: bool,
    pub draw_in_progress: bool,
    pub xr_drawing: bool,
    next_viewport_data: u64,
}

impl EngineModuleState {
    pub fn new() -> Self { Self::default() }
    pub fn engines_register(&mut self) { self.engines_registered = true; }
    pub fn engines_free(&mut self) { self.engines_registered = false; }
    pub fn module_init(&mut self) {
        self.module_initialized = true;
        self.mutexes_initialized = true;
    }
    pub fn module_exit(&mut self) {
        self.module_initialized = false;
        self.mutexes_initialized = false;
        self.gpu_context_enabled = false;
    }
    pub fn lock_start(&mut self) { self.lock_depth += 1; }
    pub fn lock_end(&mut self) { self.lock_depth = self.lock_depth.saturating_sub(1); }
    pub fn submission_start(&mut self) { self.submission_depth += 1; }
    pub fn submission_end(&mut self) {
        self.submission_depth = self.submission_depth.saturating_sub(1);
    }
    pub fn gpu_context_create(&mut self) { self.gpu_context_exists = true; }
    pub fn gpu_context_destroy(&mut self) {
        self.gpu_context_exists = false;
        self.gpu_context_enabled = false;
    }
    pub fn gpu_context_enable(&mut self) {
        self.gpu_context_exists = true;
        self.gpu_context_enabled = true;
    }
    pub fn gpu_context_try_enable(&mut self) -> bool {
        if self.gpu_context_exists { self.gpu_context_enabled = true; true } else { false }
    }
    pub fn gpu_context_is_enabled(&self) -> bool { self.gpu_context_enabled }
    pub fn gpu_context_disable(&mut self) { self.gpu_context_enabled = false; }
    pub fn gpu_context_release(&mut self) -> bool {
        let was = self.gpu_context_enabled;
        self.gpu_context_enabled = false;
        was
    }
    pub fn gpu_context_activate(&mut self, drw_state: bool) {
        self.gpu_context_enabled = drw_state && self.gpu_context_exists;
    }
    pub fn begin_draw(&mut self) -> bool {
        if self.draw_in_progress { return false; }
        self.draw_in_progress = true;
        true
    }
    pub fn end_draw(&mut self) { self.draw_in_progress = false; }
    pub fn viewport_data_create(&mut self) -> DrwData {
        self.next_viewport_data += 1;
        DrwData(self.next_viewport_data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CdLayerAliasRequest {
    pub format: GpuVertFormat,
    pub base_name: String,
    pub data_type: AttrType,
    pub layer_name: String,
    pub is_active_render: bool,
    pub is_active_layer: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let mut s = EngineModuleState::new();
        assert!(!s.gpu_context_try_enable());
        s.gpu_context_enable();
        assert!(s.gpu_context_is_enabled());
        let was = s.gpu_context_release();
        assert!(was && !s.gpu_context_is_enabled());
        s.gpu_context_activate(was);
        assert!(s.gpu_context_is_enabled());
        assert!(s.begin_draw() && !s.begin_draw());
        s.end_draw();
        assert_eq!(SelectStage::Pre as i32, 1);
    }
    #[test]
    fn api_table() {
        assert_eq!(API.len(), 45);
        assert_eq!(api_in_group(ApiGroup::Xr).len(), 4);
    }
}

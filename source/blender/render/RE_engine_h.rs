//! Conversion of `source/blender/render/RE_engine.h`: external render
//! engine type/instance, capability and state flags, the engine registry
//! and the result/stats/pause protocol. Python engines, depsgraph and
//! GPU contexts are stand-ins; registry, flags and protocol state real.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/RE_engine.h";
pub const ORIGINAL_LINES: u32 = 321;
pub const STATUS: &str =
    "written-partial: Python engine callbacks, depsgraph and GPU context are stand-ins";

pub mod type_flag {
    pub const RE_INTERNAL: u32 = 1 << 0;
    pub const RE_USE_PREVIEW: u32 = 1 << 1;
    pub const RE_USE_POSTPROCESS: u32 = 1 << 2;
    pub const RE_USE_EEVEE_VIEWPORT: u32 = 1 << 3;
    pub const RE_USE_SHADING_NODES_CUSTOM: u32 = 1 << 4;
    pub const RE_USE_SPHERICAL_STEREO: u32 = 1 << 5;
    pub const RE_USE_STEREO_VIEWPORT: u32 = 1 << 6;
    pub const RE_USE_GPU_CONTEXT: u32 = 1 << 7;
    pub const RE_USE_CUSTOM_FREESTYLE: u32 = 1 << 8;
    pub const RE_USE_NO_IMAGE_SAVE: u32 = 1 << 9;
    pub const RE_USE_MATERIALX: u32 = 1 << 10;
    pub const RE_WRITE_VIEWPORT_DEPTH: u32 = 1 << 11;
}
pub mod engine_flag {
    pub const RE_ENGINE_ANIMATION: u32 = 1 << 0;
    pub const RE_ENGINE_PREVIEW: u32 = 1 << 1;
    pub const RE_ENGINE_DO_DRAW: u32 = 1 << 2;
    pub const RE_ENGINE_DO_UPDATE: u32 = 1 << 3;
    pub const RE_ENGINE_RENDERING: u32 = 1 << 4;
    pub const RE_ENGINE_HIGHLIGHT_TILES: u32 = 1 << 5;
    pub const RE_ENGINE_CAN_DRAW: u32 = 1 << 6;
    pub const RE_ENGINE_VIEW_PAUSED: u32 = 1 << 7;
    pub const RE_ENGINE_VIEW_PAUSED_AUTO: u32 = 1 << 8;
    pub const RE_ENGINE_VIEW_PAUSED_NOTIFIED: u32 = 1 << 9;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackfaceCulling { None, All }

/// Which optional callbacks an engine type provides (function pointers
/// upstream; presence + names here, invoked through the trait below).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EngineCallbacks {
    pub update: bool, pub render: bool, pub render_frame_finish: bool,
    pub draw: bool, pub bake: bool, pub view_update: bool,
    pub view_draw: bool, pub view_pause: bool, pub view_resume: bool,
    pub update_script_node: bool, pub update_render_passes: bool,
    pub update_custom_camera: bool,
}

#[derive(Clone, Debug)]
pub struct RenderEngineType {
    pub idname: String, // max 64 upstream
    pub name: String,
    pub flag: u32,
    pub callbacks: EngineCallbacks,
    pub backface_culling: BackfaceCulling,
}
impl RenderEngineType {
    pub fn new(idname: &str, name: &str, flag: u32) -> Self {
        RenderEngineType { idname: idname.chars().take(63).collect(),
            name: name.chars().take(63).collect(), flag,
            callbacks: EngineCallbacks::default(),
            backface_culling: BackfaceCulling::None }
    }
    pub fn is_internal(&self) -> bool { self.flag & type_flag::RE_INTERNAL != 0 }
    pub fn uses_gpu_context(&self) -> bool { self.flag & type_flag::RE_USE_GPU_CONTEXT != 0 }
    pub fn can_bake(&self) -> bool { self.callbacks.bake }
}

#[derive(Default)]
pub struct EngineRegistry {
    types: Vec<RenderEngineType>,
}
impl EngineRegistry {
    pub fn register(&mut self, ty: RenderEngineType) {
        if let Some(slot) = self.types.iter_mut().find(|t| t.idname == ty.idname) {
            *slot = ty;
        } else {
            self.types.push(ty);
        }
    }
    pub fn find(&self, idname: &str) -> Option<&RenderEngineType> {
        self.types.iter().find(|t| t.idname == idname)
    }
    pub fn is_registered(&self, idname: &str) -> bool { self.find(idname).is_some() }
    pub fn exit(&mut self) { self.types.clear(); }
    pub fn len(&self) -> usize { self.types.len() }
    pub fn is_empty(&self) -> bool { self.types.is_empty() }
}

#[derive(Clone, Debug, Default)]
pub struct RegisteredPass {
    pub name: String,
    pub channels: i32,
    pub chan_id: String,
    pub socket_type: i32,
}

#[derive(Clone, Debug, Default)]
pub struct BakeState {
    pub has_targets: bool,
    pub image_id: i32,
    pub object_id: i32,
}

#[derive(Clone, Debug)]
pub struct RenderEngine {
    pub type_idname: String,
    pub type_flag: u32,
    pub flag: u32,
    pub camera_override: Option<i64>,
    pub layer_override: u32,
    pub text: String,
    pub resolution: [i32; 2],
    pub bake: BakeState,
    pub has_grease_pencil: bool,
    pub active_view: String,
    pub progress: f32,
    pub stats: String,
    pub info: String,
    pub mem_used: f32,
    pub mem_peak: f32,
    pub error_message: String,
    pub reports: Vec<(i32, String)>,
    pub registered_passes: Vec<RegisteredPass>,
    pub current_tiles: Vec<[i32; 4]>,
    pub highlighted_tiles: Vec<[i32; 4]>,
    pub gpu_context_created: bool,
    pub gpu_context_enabled: bool,
    pub gpu_context_lock_depth: u32,
    pub frame: i32,
    pub subframe: f32,
    pub persistent_data: bool,
    pub break_requested: bool,
}
impl RenderEngine {
    pub fn create(ty: &RenderEngineType) -> Self {
        RenderEngine { type_idname: ty.idname.clone(), type_flag: ty.flag,
            flag: 0, camera_override: None, layer_override: 0,
            text: String::new(), resolution: [0, 0], bake: BakeState::default(),
            has_grease_pencil: false, active_view: String::new(), progress: 0.0,
            stats: String::new(), info: String::new(), mem_used: 0.0,
            mem_peak: 0.0, error_message: String::new(), reports: Vec::new(),
            registered_passes: Vec::new(), current_tiles: Vec::new(),
            highlighted_tiles: Vec::new(), gpu_context_created: false,
            gpu_context_enabled: false, gpu_context_lock_depth: 0,
            frame: 1, subframe: 0.0, persistent_data: false,
            break_requested: false }
    }
    pub fn is_external(&self) -> bool { self.type_flag & type_flag::RE_INTERNAL == 0 }
    pub fn test_break(&self) -> bool { self.break_requested }
    pub fn update_progress(&mut self, progress: f32) {
        self.progress = progress.clamp(0.0, 1.0);
    }
    pub fn update_stats(&mut self, stats: &str, info: &str) {
        self.stats = stats.into(); self.info = info.into();
    }
    pub fn update_memory_stats(&mut self, used: f32, peak: f32) {
        self.mem_used = used; self.mem_peak = peak.max(used);
    }
    pub fn report(&mut self, kind: i32, msg: &str) {
        self.reports.push((kind, msg.into()));
    }
    pub fn set_error_message(&mut self, msg: &str) { self.error_message = msg.into(); }
    pub fn frame_set(&mut self, frame: i32, subframe: f32) {
        self.frame = frame; self.subframe = subframe;
    }
    pub fn register_pass(&mut self, pass: RegisteredPass) {
        if !self.registered_passes.iter().any(|p| p.name == pass.name) {
            self.registered_passes.push(pass);
        }
    }
    /// Camera shift for a view: only the named stereo view shifts.
    pub fn camera_shift_x(&self, viewname: &str, shift: f32) -> f32 {
        if viewname.is_empty() || viewname == self.active_view { shift } else { -shift }
    }
    pub fn spherical_stereo(&self, camera_is_panorama: bool) -> bool {
        self.type_flag & type_flag::RE_USE_SPHERICAL_STEREO != 0 && camera_is_panorama
    }
    // Viewport pause protocol: user pause and auto pause are separate
    // bits; the engine is notified only when the combined state flips.
    pub fn view_pause_set(&mut self, pause: bool) {
        self.set_flag(engine_flag::RE_ENGINE_VIEW_PAUSED, pause);
    }
    pub fn view_auto_pause_set(&mut self, pause: bool) {
        self.set_flag(engine_flag::RE_ENGINE_VIEW_PAUSED_AUTO, pause);
    }
    pub fn view_pause_get(&self) -> bool {
        self.flag & (engine_flag::RE_ENGINE_VIEW_PAUSED
                     | engine_flag::RE_ENGINE_VIEW_PAUSED_AUTO) != 0
    }
    /// Returns true when a pause/resume notification must be sent.
    pub fn view_pause_notify(&mut self) -> bool {
        let paused = self.view_pause_get();
        let notified = self.flag & engine_flag::RE_ENGINE_VIEW_PAUSED_NOTIFIED != 0;
        if paused != notified {
            self.set_flag(engine_flag::RE_ENGINE_VIEW_PAUSED_NOTIFIED, paused);
            true
        } else { false }
    }
    fn set_flag(&mut self, bit: u32, on: bool) {
        if on { self.flag |= bit; } else { self.flag &= !bit; }
    }
    pub fn gpu_context_create(&mut self) -> bool {
        if self.type_flag & type_flag::RE_USE_GPU_CONTEXT == 0 { return false; }
        self.gpu_context_created = true;
        true
    }
    pub fn gpu_context_destroy(&mut self) {
        self.gpu_context_created = false;
        self.gpu_context_enabled = false;
        self.gpu_context_lock_depth = 0;
    }
    pub fn gpu_context_enable(&mut self) -> bool {
        if !self.gpu_context_created { return false; }
        self.gpu_context_enabled = true;
        true
    }
    pub fn gpu_context_disable(&mut self) { self.gpu_context_enabled = false; }
    pub fn gpu_context_lock(&mut self) { self.gpu_context_lock_depth += 1; }
    pub fn gpu_context_unlock(&mut self) {
        self.gpu_context_lock_depth = self.gpu_context_lock_depth.saturating_sub(1);
    }
    pub fn tile_highlight_set(&mut self, tiles: &[[i32; 4]]) {
        self.highlighted_tiles = tiles.to_vec();
        self.set_flag(engine_flag::RE_ENGINE_HIGHLIGHT_TILES, !tiles.is_empty());
    }
    pub fn tile_highlight_clear_all(&mut self) { self.tile_highlight_set(&[]); }
    pub fn use_persistent_data(&self) -> bool { self.persistent_data }
    /// Free Blender-side memory held for the engine (results, reports).
    pub fn free_blender_memory(&mut self) {
        self.reports.clear();
        self.current_tiles.clear();
        self.highlighted_tiles.clear();
        self.text.clear();
    }
}

/// Passes an engine declares per view layer, keyed by layer name.
pub type PassDeclaration = HashMap<String, Vec<RegisteredPass>>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_replaces_same_idname() {
        let mut reg = EngineRegistry::default();
        reg.register(RenderEngineType::new("CYCLES", "Cycles", type_flag::RE_INTERNAL));
        reg.register(RenderEngineType::new("CYCLES", "Cycles X", type_flag::RE_INTERNAL));
        assert_eq!(reg.len(), 1);
        assert_eq!(reg.find("CYCLES").unwrap().name, "Cycles X");
        assert!(reg.is_registered("CYCLES") && !reg.is_registered("EEVEE"));
    }
    #[test]
    fn pause_notify_only_on_flip() {
        let ty = RenderEngineType::new("X", "X", 0);
        let mut e = RenderEngine::create(&ty);
        assert!(e.is_external());
        e.view_auto_pause_set(true);
        assert!(e.view_pause_get() && e.view_pause_notify());
        assert!(!e.view_pause_notify());
        e.view_pause_set(true);
        e.view_auto_pause_set(false);
        assert!(e.view_pause_get() && !e.view_pause_notify());
        e.view_pause_set(false);
        assert!(e.view_pause_notify());
    }
    #[test]
    fn gpu_context_gated_by_type_flag() {
        let mut e = RenderEngine::create(&RenderEngineType::new("X", "X", 0));
        assert!(!e.gpu_context_create());
        let mut g = RenderEngine::create(&RenderEngineType::new(
            "Y", "Y", type_flag::RE_USE_GPU_CONTEXT));
        assert!(g.gpu_context_create() && g.gpu_context_enable());
        g.gpu_context_lock(); g.gpu_context_lock(); g.gpu_context_unlock();
        assert_eq!(g.gpu_context_lock_depth, 1);
        g.update_progress(1.7);
        assert_eq!(g.progress, 1.0);
    }
}

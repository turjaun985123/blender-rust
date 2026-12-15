//! Port of upstream Blender `source/blender/draw/intern/DRW_render.hh` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/DRW_render.hh";
pub const ORIGINAL_LINES: u32 = 472;
pub const STATUS: &str = "written-partial: engine/context declarations as stand-in state and mode logic";

//! Draw-engine interface and render context declarations.

pub const GPU_INFO_SIZE: usize = 512;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundSphere { pub center: [f32; 3], pub radius: f32 }

#[derive(Clone, Debug)]
pub struct DrawEngineState {
    pub info: String, // capped at GPU_INFO_SIZE upstream
    pub used: bool,
}
impl Default for DrawEngineState {
    fn default() -> Self { Self { info: String::new(), used: false } }
}
impl DrawEngineState {
    pub fn set_info(&mut self, info: &str) {
        self.info = info.chars().take(GPU_INFO_SIZE - 1).collect();
    }
}

/// Engine lifecycle contract (viewport): init, begin_sync, object_sync,
/// end_sync, draw. `uses_render_border` defaults to false.
pub trait DrawEngine {
    fn name_get(&self) -> &str;
    fn uses_render_border(&self) -> bool { false }
    fn init(&mut self);
    fn begin_sync(&mut self);
    fn object_sync(&mut self, object_id: u64);
    fn end_sync(&mut self);
    fn draw(&mut self);
}

/// Owning pointer wrapper: lazily creates the instance when first used.
#[derive(Clone, Debug, Default)]
pub struct EnginePointer {
    pub has_instance: bool,
    pub used: bool,
    pub creations: u64,
}
impl EnginePointer {
    pub fn set_used(&mut self, used: bool) {
        if used {
            if !self.has_instance { self.has_instance = true; self.creations += 1; }
            self.used = true;
        } else if self.has_instance {
            self.used = false;
        }
    }
    pub fn free_instance(&mut self) { self.has_instance = false; self.used = false; }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ContextMode {
    Viewport = 0,
    ViewportXr,
    ViewportOffscreen,
    ViewportRender,
    SelectObject,
    SelectObjectMaterial,
    SelectEditMesh,
    Depth,
    DepthActiveObject,
    Render,
    Custom,
}
impl ContextMode {
    pub fn is_select(self) -> bool {
        matches!(self, Self::SelectObject | Self::SelectObjectMaterial | Self::SelectEditMesh)
    }
    pub fn is_material_select(self) -> bool { self == Self::SelectObjectMaterial }
    pub fn is_depth(self) -> bool { matches!(self, Self::Depth | Self::DepthActiveObject) }
    pub fn is_image_render(self) -> bool { matches!(self, Self::ViewportRender | Self::Render) }
    pub fn is_scene_render(self) -> bool { self == Self::Render }
    pub fn is_viewport_image_render(self) -> bool { self == Self::ViewportRender }
    pub fn is_viewport_xr(self) -> bool { self == Self::ViewportXr }
}

#[derive(Clone, Debug)]
pub struct DrwContext {
    pub mode: ContextMode,
    pub size: [f32; 2],
    pub inv_size: [f32; 2],
    pub draw_background: bool,
    pub has_viewport: bool,
    pub has_region: bool,
    pub has_view3d: bool,
    pub has_rv3d: bool,
    pub object_mode: i32,
    pub delayed_extraction: Vec<u64>,
    pub data_acquired: bool,
    pub last_sync_time: f32,
    pub last_submission_time: f32,
    pub playback: bool,
    pub navigating: bool,
    pub painting: bool,
    pub transforming: bool,
    pub viewport_compositor_used: bool,
}
impl DrwContext {
    pub fn new(mode: ContextMode, size: [i32; 2]) -> Self {
        Self { mode, size: [size[0] as f32, size[1] as f32],
            inv_size: [1.0 / size[0].max(1) as f32, 1.0 / size[1].max(1) as f32],
            draw_background: false, has_viewport: false, has_region: false,
            has_view3d: false, has_rv3d: false, object_mode: 0,
            delayed_extraction: Vec::new(), data_acquired: false,
            last_sync_time: 0.0, last_submission_time: 0.0,
            playback: false, navigating: false, painting: false,
            transforming: false, viewport_compositor_used: false }
    }
    pub fn viewport_size_get(&self) -> [f32; 2] { self.size }
    pub fn acquire_data(&mut self) { self.data_acquired = true; }
    pub fn release_data(&mut self) { self.data_acquired = false; }
    /// Engines are enabled from context except in render/custom modes.
    pub fn enable_engines_needed(&self) -> bool {
        !matches!(self.mode, ContextMode::Render | ContextMode::Custom)
    }
    pub fn is_playback(&self) -> bool { self.playback }
    pub fn is_navigating(&self) -> bool { self.navigating }
    pub fn is_painting(&self) -> bool { self.painting }
    pub fn is_transforming(&self) -> bool { self.transforming }
    pub fn is_viewport_compositor_used(&self) -> bool { self.viewport_compositor_used }
}

/// Object visibility/renderability queries as caller-supplied facts.
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectVisibility {
    pub renderable: bool,
    pub in_edit_mode: bool,
    pub visibility_flags: i32,
    pub use_hide_faces: bool,
    pub psys_visible: bool,
}

/// Which mesh representation drawing uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshForDrawing { Base, TessellatedSubdivision }

pub fn mesh_get_for_drawing(gpu_subdiv_enabled: bool) -> MeshForDrawing {
    if gpu_subdiv_enabled { MeshForDrawing::Base }
    else { MeshForDrawing::TessellatedSubdivision }
}

/// Viewport pass texture registry (compositor passes).
#[derive(Clone, Debug, Default)]
pub struct ViewportPassTextures { pub names: Vec<String> }
impl ViewportPassTextures {
    pub fn get(&mut self, pass_name: &str) -> usize {
        if let Some(i) = self.names.iter().position(|n| n == pass_name) { return i; }
        self.names.push(pass_name.to_string());
        self.names.len() - 1
    }
    pub fn exists(&self, pass_name: &str) -> bool {
        self.names.iter().any(|n| n == pass_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn modes() {
        assert!(ContextMode::Render.is_scene_render());
        assert!(ContextMode::ViewportRender.is_image_render());
        assert!(!ContextMode::ViewportRender.is_scene_render());
        assert!(ContextMode::SelectEditMesh.is_select());
        assert!(ContextMode::DepthActiveObject.is_depth());
    }
    #[test] fn pointer_and_context() {
        let mut p = EnginePointer::default();
        p.set_used(true);
        p.set_used(false);
        p.set_used(true);
        assert_eq!(p.creations, 1);
        let ctx = DrwContext::new(ContextMode::Viewport, [800, 600]);
        assert_eq!(ctx.viewport_size_get(), [800.0, 600.0]);
        assert!(ctx.enable_engines_needed());
        assert!(!DrwContext::new(ContextMode::Render, [1, 1]).enable_engines_needed());
    }
}

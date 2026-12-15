//! Private context interface: per-context state and the backend hooks a
//! concrete context must provide. Handles are stand-ins; backend operations
//! are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_context_private.hh";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written-partial: concrete backend contexts (GL/Vulkan/Metal) are action recorders";

use std::sync::atomic::{AtomicI32, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameBufferHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BatchHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertBufHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowHandle(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Activate, Deactivate, BeginFrame, EndFrame, Flush, Finish,
    DebugGroupBegin { name: String, index: usize }, DebugGroupEnd,
    DebugCaptureBegin { title: String }, DebugCaptureEnd,
    DebugUnbindAllUbo, DebugUnbindAllSsbo, FreeResources,
}

pub trait ContextBackend {
    fn activate(&mut self);
    fn deactivate(&mut self);
    fn begin_frame(&mut self);
    fn end_frame(&mut self);
    fn flush(&mut self);
    fn finish(&mut self);
    fn memory_statistics(&self) -> (i32, i32);
    fn debug_group_begin(&mut self, _name: &str, _index: usize) {}
    fn debug_group_end(&mut self) {}
    fn debug_capture_begin(&mut self, title: &str) -> bool;
    fn debug_capture_end(&mut self);
    fn debug_capture_scope_create(&mut self, name: &str) -> Option<u64>;
    fn debug_capture_scope_begin(&mut self, scope: u64) -> bool;
    fn debug_capture_scope_end(&mut self, scope: u64);
    fn debug_unbind_all_ubo(&mut self);
    fn debug_unbind_all_ssbo(&mut self);
}

static CONTEXT_COUNTER: AtomicI32 = AtomicI32::new(0);

#[derive(Debug)]
pub struct Context {
    pub shader: Option<ShaderHandle>,
    pub active_fb: Option<FrameBufferHandle>,
    pub has_matrix_state: bool,
    pub has_state_manager: bool,
    pub has_immediate: bool,
    pub back_left: Option<FrameBufferHandle>,
    pub front_left: Option<FrameBufferHandle>,
    pub back_right: Option<FrameBufferHandle>,
    pub front_right: Option<FrameBufferHandle>,
    pub debug_stack: Vec<String>,
    pub debug_is_capturing: bool,
    pub debug_pipeline_creation: bool,
    pub context_id: i32,
    pub printf_buf_count: usize,
    pub dummy_vbo: Option<VertBufHandle>,
    pub procedural_points: Option<BatchHandle>,
    pub procedural_lines: Option<BatchHandle>,
    pub procedural_triangles: Option<BatchHandle>,
    pub procedural_triangle_strips: Option<BatchHandle>,
    pub has_texture_pool: bool,
    pub srgb_transform: i32,
    pub srgb_is_dirty: bool,
    active_thread: Option<u64>,
    pub ghost_window: Option<WindowHandle>,
    pub actions: Vec<Action>,
}
impl Default for Context { fn default() -> Self { Self::new(None) } }
impl Context {
    pub fn new(ghost_window: Option<WindowHandle>) -> Self {
        Self { shader: None, active_fb: None, has_matrix_state: true,
            has_state_manager: true, has_immediate: true,
            back_left: None, front_left: None, back_right: None, front_right: None,
            debug_stack: Vec::new(), debug_is_capturing: false,
            debug_pipeline_creation: false,
            context_id: CONTEXT_COUNTER.fetch_add(1, Ordering::Relaxed),
            printf_buf_count: 0, dummy_vbo: None,
            procedural_points: None, procedural_lines: None,
            procedural_triangles: None, procedural_triangle_strips: None,
            has_texture_pool: true, srgb_transform: 0, srgb_is_dirty: false,
            active_thread: None, ghost_window, actions: Vec::new() }
    }
    pub fn is_offscreen(&self) -> bool { self.ghost_window.is_none() }
    pub fn mark_active(&mut self, thread: Option<u64>) { self.active_thread = thread; }
    pub fn is_active_on_thread(&self, thread: u64) -> bool {
        self.active_thread == Some(thread)
    }
    pub fn default_framebuffer(&self) -> Option<FrameBufferHandle> { self.back_left }
    pub fn framebuffer_shader_compatibility(&self, debug_gpu: bool, write_color: bool,
                                            fragment_output_bits: u16,
                                            fb_attachment_bits: u16,
                                            shader_name: &str, fb_name: &str)
                                            -> Option<String> {
        if !debug_gpu || !write_color { return None; }
        if fb_attachment_bits & !fragment_output_bits != 0 {
            return Some(format!(
                "shader {shader_name} does not write all color attachments of {fb_name}"));
        }
        None
    }
    pub fn free_resources(&mut self) {
        self.dummy_vbo = None;
        self.procedural_points = None;
        self.procedural_lines = None;
        self.procedural_triangles = None;
        self.procedural_triangle_strips = None;
        self.has_texture_pool = false;
        self.actions.push(Action::FreeResources);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GpuContextHandle(pub i32);
pub fn wrap(ctx: &Context) -> GpuContextHandle { GpuContextHandle(ctx.context_id) }
pub fn unwrap_id(handle: GpuContextHandle) -> i32 { handle.0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids_are_unique_and_wrap_round_trips() {
        let a = Context::default();
        let b = Context::default();
        assert_ne!(a.context_id, b.context_id);
        assert_eq!(unwrap_id(wrap(&a)), a.context_id);
        assert!(a.is_offscreen());
    }
    #[test]
    fn compatibility_only_in_debug() {
        let ctx = Context::default();
        assert!(ctx.framebuffer_shader_compatibility(false, true, 0, 1, "s", "fb").is_none());
        assert!(ctx.framebuffer_shader_compatibility(true, true, 0, 1, "s", "fb").is_some());
        assert!(ctx.framebuffer_shader_compatibility(true, true, 3, 1, "s", "fb").is_none());
    }
}

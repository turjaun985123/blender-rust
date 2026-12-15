// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_context.mm` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal calls recorded as actions.
// No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_context.mm";
pub const ORIGINAL_LINES: u32 = 2157;
pub const STATUS: &str = "written-partial: native device/encoder/drawable/sampler calls recorded as actions; frame, binding, pipeline-state and dummy-resource logic mirrored on CPU";

// Metal context implementation: frame lifecycle, framebuffer/shader
// binding, render/compute pipeline-state ensuring, texture/sampler
// binding caches, dummy resources, viewport/scissor, visibility and
// memory statistics. Native calls are recorded as actions.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};

pub const MTL_FRAME_AVERAGE_COUNT: usize = 16;
pub const GPU_MAX_VIEWPORTS: usize = 16;
pub const MTL_MAX_TEXTURE_SLOTS: usize = 31;
pub const MTL_MAX_SAMPLER_SLOTS: usize = 16;
pub const MTL_MAX_BUFFER_BINDINGS: u32 = 31;

// Global memory-manager refcounting (shared across contexts).
static GLOBAL_MEMORY_MANAGER_REFCOUNT: AtomicI32 = AtomicI32::new(0);
static MAX_DRAWABLES_IN_FLIGHT: AtomicI32 = AtomicI32::new(0);
static AVG_DRAWABLE_LATENCY_US: AtomicI64 = AtomicI64::new(0);
pub fn global_memory_manager_acquire() -> i32 {
    GLOBAL_MEMORY_MANAGER_REFCOUNT.fetch_add(1, Ordering::SeqCst) + 1 }
pub fn global_memory_manager_release() -> i32 {
    GLOBAL_MEMORY_MANAGER_REFCOUNT.fetch_sub(1, Ordering::SeqCst) - 1 }
pub fn max_drawables_in_flight() -> i32 { MAX_DRAWABLES_IN_FLIGHT.load(Ordering::Relaxed) }
pub fn avg_drawable_latency_us() -> i64 { AVG_DRAWABLE_LATENCY_US.load(Ordering::Relaxed) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuTextureType { Float1d, Float2d, Float3d, FloatCube, Float2dArray,
    Int2d, Uint2d, Depth2d }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MtlSamplerState { pub wrap: u32, pub filter: u32,
    pub mip_filter: u32, pub compare: u32, pub lod_bias_bits: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlPrimitiveType { Point, Line, LineStrip, Triangle, TriangleStrip }
#[derive(Clone, Debug, PartialEq)]
pub enum MtlContextAction {
    BeginFrame, EndFrame, Flush, Finish, Activate, Deactivate,
    BeginRenderPass { framebuffer: u64 }, EndRenderPass,
    BindFramebuffer { framebuffer: u64 },
    SetViewport { viewport: [i32; 4] }, SetScissor { scissor: [i32; 4], enabled: bool },
    BindRenderPipeline { pso: u64 }, BindComputePipeline { pso: u64 },
    BindDepthStencilState { state: u64 },
    BindTexture { unit: u32, texture: u64, is_image: bool },
    UnbindTexture { texture: u64 },
    BindSampler { unit: u32, sampler: u64 },
    CreateSampler { handle: u64 },
    BindBuffer { slot: u32, buffer: u64, offset: u64 },
    Dispatch { groups: [i32; 3] }, DispatchIndirect { buffer: u64 },
    ClearBuffer { buffer: u64, offset: u64, size: u64, value: u32 },
    PresentDrawable,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferClearParams { pub buffer: u64, pub offset: u64,
    pub size: u64, pub clear_value: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoryStatistics { pub total_mem_mb: i32, pub free_mem_mb: i32 }

#[derive(Clone, Debug)]
pub struct MtlContext {
    pub device: u64, pub ghost_context: u64, pub ghost_window: u64,
    pub active: bool, pub in_frame: bool, pub frame_index: u64,
    pub current_framebuffer: u64, pub default_framebuffer: u64,
    pub framebuffer_stack: Vec<u64>,
    pub active_shader: u64, pub specialization_values: Vec<u64>,
    pub render_pass_active: bool, pub render_encoder: u64,
    pub compute_encoder_active: bool,
    pub viewport: [i32; 4], pub viewports: [[i32; 4]; GPU_MAX_VIEWPORTS],
    pub viewport_count: usize, pub scissor: [i32; 4], pub scissor_enabled: bool,
    pub bound_textures: BTreeMap<u32, u64>, pub bound_images: BTreeMap<u32, u64>,
    pub bound_samplers: BTreeMap<u32, u64>,
    pub sampler_cache: BTreeMap<MtlSamplerState, u64>,
    pub default_sampler: u64,
    pub bound_buffers: BTreeMap<u32, (u64, u64)>,
    pub null_buffer: u64, pub null_attribute_buffer: u64,
    pub dummy_textures: BTreeMap<u32, u64>,
    pub current_pso: u64, pub pso_dirty: bool, pub depth_stencil_dirty: bool,
    pub depth_stencil_state: u64, pub compute_pso: u64,
    pub visibility_buffer: u64, pub visibility_dirty: bool,
    pub recommended_max_working_set: u64, pub allocated_size: u64,
    pub frame_latency: [i64; MTL_FRAME_AVERAGE_COUNT], pub latency_cursor: usize,
    pub buffer_clear_pso: u64,
    next_handle: u64, pub actions: Vec<MtlContextAction>,
}
impl MtlContext {
    pub fn new(device: u64) -> Self { Self { device, ghost_context: 0,
        ghost_window: 0, active: false, in_frame: false, frame_index: 0,
        current_framebuffer: 0, default_framebuffer: 0, framebuffer_stack: Vec::new(),
        active_shader: 0, specialization_values: Vec::new(),
        render_pass_active: false, render_encoder: 0, compute_encoder_active: false,
        viewport: [0; 4], viewports: [[0; 4]; GPU_MAX_VIEWPORTS], viewport_count: 1,
        scissor: [0; 4], scissor_enabled: false,
        bound_textures: BTreeMap::new(), bound_images: BTreeMap::new(),
        bound_samplers: BTreeMap::new(), sampler_cache: BTreeMap::new(),
        default_sampler: 0, bound_buffers: BTreeMap::new(),
        null_buffer: 0, null_attribute_buffer: 0, dummy_textures: BTreeMap::new(),
        current_pso: 0, pso_dirty: true, depth_stencil_dirty: true,
        depth_stencil_state: 0, compute_pso: 0, visibility_buffer: 0,
        visibility_dirty: false, recommended_max_working_set: 0, allocated_size: 0,
        frame_latency: [0; MTL_FRAME_AVERAGE_COUNT], latency_cursor: 0,
        buffer_clear_pso: 0, next_handle: 1, actions: Vec::new() } }
    fn alloc(&mut self) -> u64 { let h = self.next_handle; self.next_handle += 1; h }
    pub fn set_ghost_context(&mut self, ghost: u64) { self.ghost_context = ghost; }
    pub fn set_ghost_window(&mut self, ghost: u64) { self.ghost_window = ghost; }
    pub fn activate(&mut self) {
        if !self.active { self.active = true;
            self.actions.push(MtlContextAction::Activate); } }
    pub fn deactivate(&mut self) {
        if self.active { self.flush(); self.active = false;
            self.actions.push(MtlContextAction::Deactivate); } }
    pub fn begin_frame(&mut self) {
        self.in_frame = true; self.frame_index += 1;
        self.actions.push(MtlContextAction::BeginFrame);
    }
    pub fn end_frame(&mut self) {
        if self.render_pass_active { self.end_render_pass(); }
        self.actions.push(MtlContextAction::PresentDrawable);
        self.actions.push(MtlContextAction::EndFrame);
        self.in_frame = false;
    }
    pub fn record_frame_latency(&mut self, latency_us: i64) {
        self.frame_latency[self.latency_cursor % MTL_FRAME_AVERAGE_COUNT] = latency_us;
        self.latency_cursor += 1;
        let n = self.latency_cursor.min(MTL_FRAME_AVERAGE_COUNT) as i64;
        let avg = self.frame_latency.iter().take(n as usize).sum::<i64>() / n.max(1);
        AVG_DRAWABLE_LATENCY_US.store(avg, Ordering::Relaxed);
    }
    pub fn check_error(&self, _info: &str) -> bool { true } // no native error queue
    pub fn flush(&mut self) {
        if self.render_pass_active { self.end_render_pass(); }
        self.actions.push(MtlContextAction::Flush);
    }
    pub fn finish(&mut self) {
        self.flush(); self.actions.push(MtlContextAction::Finish); }
    pub fn memory_statistics_get(&self) -> MemoryStatistics {
        let total = (self.recommended_max_working_set / (1024 * 1024)) as i32;
        let used = (self.allocated_size / (1024 * 1024)) as i32;
        MemoryStatistics { total_mem_mb: total, free_mem_mb: (total - used).max(0) }
    }
    // -- framebuffer / render pass ---------------------------------------
    pub fn framebuffer_bind(&mut self, framebuffer: u64) {
        if self.render_pass_active && framebuffer != self.current_framebuffer {
            self.end_render_pass();
        }
        self.current_framebuffer = framebuffer;
        self.pso_dirty = true;
        self.actions.push(MtlContextAction::BindFramebuffer { framebuffer });
    }
    pub fn framebuffer_restore(&mut self) {
        let target = self.framebuffer_stack.pop().unwrap_or(self.default_framebuffer);
        self.framebuffer_bind(target);
    }
    pub fn framebuffer_push(&mut self) {
        self.framebuffer_stack.push(self.current_framebuffer); }
    pub fn ensure_begin_render_pass(&mut self) -> u64 {
        if !self.render_pass_active {
            self.render_encoder = self.alloc();
            self.render_pass_active = true;
            self.actions.push(MtlContextAction::BeginRenderPass {
                framebuffer: self.current_framebuffer });
            self.actions.push(MtlContextAction::SetViewport { viewport: self.viewport });
            if self.scissor_enabled {
                self.actions.push(MtlContextAction::SetScissor {
                    scissor: self.scissor, enabled: true });
            }
        }
        self.render_encoder
    }
    pub fn end_render_pass(&mut self) {
        if self.render_pass_active {
            self.render_pass_active = false; self.render_encoder = 0;
            self.actions.push(MtlContextAction::EndRenderPass);
        }
    }
    pub fn get_current_framebuffer(&self) -> u64 { self.current_framebuffer }
    pub fn get_default_framebuffer(&self) -> u64 { self.default_framebuffer }
    pub fn get_active_shader(&self) -> u64 { self.active_shader }
    pub fn set_active_shader(&mut self, shader: u64) {
        if shader != self.active_shader {
            self.active_shader = shader; self.pso_dirty = true;
            self.bound_buffers.clear();
        }
    }
    pub fn specialization_constants_set(&mut self, values: &[u64]) {
        if self.specialization_values != values {
            self.specialization_values = values.to_vec(); self.pso_dirty = true; }
    }
    // -- dummy / null resources --------------------------------------------
    pub fn get_null_buffer(&mut self) -> u64 {
        if self.null_buffer == 0 { self.null_buffer = self.alloc(); }
        self.null_buffer
    }
    pub fn get_null_attribute_buffer(&mut self) -> u64 {
        if self.null_attribute_buffer == 0 { self.null_attribute_buffer = self.alloc(); }
        self.null_attribute_buffer
    }
    pub fn get_dummy_texture(&mut self, ty: GpuTextureType) -> u64 {
        let key = ty as u32;
        if let Some(h) = self.dummy_textures.get(&key) { return *h; }
        let h = self.alloc(); self.dummy_textures.insert(key, h); h
    }
    pub fn free_dummy_resources(&mut self) {
        self.dummy_textures.clear(); self.null_buffer = 0;
        self.null_attribute_buffer = 0;
    }
    // -- pipeline state ------------------------------------------------------
    pub fn pipeline_state_init(&mut self) {
        self.pso_dirty = true; self.depth_stencil_dirty = true;
        self.current_pso = 0; self.compute_pso = 0;
    }
    pub fn ensure_render_pipeline_state(&mut self, _prim: MtlPrimitiveType) -> bool {
        if self.active_shader == 0 { return false; }
        self.ensure_begin_render_pass();
        if self.pso_dirty {
            self.current_pso = self.alloc();
            self.actions.push(MtlContextAction::BindRenderPipeline { pso: self.current_pso });
            self.pso_dirty = false;
        }
        self.ensure_depth_stencil_state();
        true
    }
    pub fn ensure_depth_stencil_state(&mut self) {
        if self.depth_stencil_dirty {
            self.depth_stencil_state = self.alloc();
            self.actions.push(MtlContextAction::BindDepthStencilState {
                state: self.depth_stencil_state });
            self.depth_stencil_dirty = false;
        }
    }
    pub fn ensure_compute_pipeline_state(&mut self) -> Option<u64> {
        if self.active_shader == 0 { return None; }
        if self.render_pass_active { self.end_render_pass(); }
        if self.compute_pso == 0 || self.pso_dirty {
            self.compute_pso = self.alloc();
            self.actions.push(MtlContextAction::BindComputePipeline { pso: self.compute_pso });
            self.pso_dirty = false;
        }
        self.compute_encoder_active = true;
        Some(self.compute_pso)
    }
    pub fn compute_dispatch(&mut self, x: i32, y: i32, z: i32) {
        if self.ensure_compute_pipeline_state().is_some() {
            self.actions.push(MtlContextAction::Dispatch {
                groups: [x.max(1), y.max(1), z.max(1)] });
        }
    }
    pub fn compute_dispatch_indirect(&mut self, indirect_buf: u64) {
        if self.ensure_compute_pipeline_state().is_some() {
            self.actions.push(MtlContextAction::DispatchIndirect { buffer: indirect_buf });
        }
    }
    pub fn get_buffer_clear_pso(&mut self) -> u64 {
        if self.buffer_clear_pso == 0 { self.buffer_clear_pso = self.alloc(); }
        self.buffer_clear_pso
    }
    pub fn clear_buffer(&mut self, params: BufferClearParams) {
        self.get_buffer_clear_pso();
        self.actions.push(MtlContextAction::ClearBuffer { buffer: params.buffer,
            offset: params.offset, size: params.size, value: params.clear_value });
    }
    // -- viewport / scissor --------------------------------------------------
    pub fn set_viewport(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.viewport = [x, y, w, h]; self.viewports[0] = self.viewport;
        self.viewport_count = 1;
        if self.render_pass_active {
            self.actions.push(MtlContextAction::SetViewport { viewport: self.viewport }); }
    }
    pub fn set_viewports(&mut self, viewports: &[[i32; 4]]) {
        self.viewport_count = viewports.len().min(GPU_MAX_VIEWPORTS);
        self.viewports[..self.viewport_count].copy_from_slice(&viewports[..self.viewport_count]);
        if let Some(first) = viewports.first() { self.viewport = *first; }
    }
    pub fn set_scissor(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.scissor = [x, y, w, h];
        if self.render_pass_active && self.scissor_enabled {
            self.actions.push(MtlContextAction::SetScissor {
                scissor: self.scissor, enabled: true }); }
    }
    pub fn set_scissor_enabled(&mut self, enabled: bool) {
        self.scissor_enabled = enabled;
        if self.render_pass_active {
            self.actions.push(MtlContextAction::SetScissor {
                scissor: self.scissor, enabled }); }
    }
    // -- visibility ------------------------------------------------------------
    pub fn set_visibility_buffer(&mut self, buffer: u64) {
        if buffer != self.visibility_buffer {
            self.visibility_buffer = buffer; self.visibility_dirty = true; } }
    pub fn get_visibility_buffer(&self) -> u64 { self.visibility_buffer }
    pub fn clear_visibility_dirty(&mut self) { self.visibility_dirty = false; }
    pub fn is_visibility_dirty(&self) -> bool { self.visibility_dirty }
    // -- texture / sampler / buffer binding ------------------------------------
    pub fn texture_bind(&mut self, texture: u64, unit: u32, is_image: bool) {
        let map = if is_image { &mut self.bound_images } else { &mut self.bound_textures };
        if map.get(&unit) == Some(&texture) { return; }
        map.insert(unit, texture);
        self.actions.push(MtlContextAction::BindTexture { unit, texture, is_image });
    }
    pub fn texture_unbind(&mut self, texture: u64, is_image: bool) {
        let map = if is_image { &mut self.bound_images } else { &mut self.bound_textures };
        let before = map.len();
        map.retain(|_, t| *t != texture);
        if map.len() != before {
            self.actions.push(MtlContextAction::UnbindTexture { texture }); }
    }
    pub fn texture_unbind_all(&mut self, is_image: bool) {
        if is_image { self.bound_images.clear(); } else { self.bound_textures.clear(); }
    }
    pub fn sampler_state_cache_init(&mut self) { self.sampler_cache.clear(); }
    pub fn get_sampler_from_state(&mut self, state: MtlSamplerState) -> u64 {
        if let Some(h) = self.sampler_cache.get(&state) { return *h; }
        let h = self.alloc();
        self.sampler_cache.insert(state, h);
        self.actions.push(MtlContextAction::CreateSampler { handle: h });
        h
    }
    pub fn get_default_sampler_state(&mut self) -> u64 {
        if self.default_sampler == 0 {
            self.default_sampler = self.get_sampler_from_state(MtlSamplerState::default()); }
        self.default_sampler
    }
    pub fn sampler_bind(&mut self, state: MtlSamplerState, unit: u32) {
        let sampler = self.get_sampler_from_state(state);
        if self.bound_samplers.get(&unit) != Some(&sampler) {
            self.bound_samplers.insert(unit, sampler);
            self.actions.push(MtlContextAction::BindSampler { unit, sampler });
        }
    }
    pub fn bind_buffer(&mut self, slot: u32, buffer: u64, offset: u64) {
        if self.bound_buffers.get(&slot) != Some(&(buffer, offset)) {
            self.bound_buffers.insert(slot, (buffer, offset));
            self.actions.push(MtlContextAction::BindBuffer { slot, buffer, offset });
        }
    }
    /// Fill unbound texture slots the shader reads with dummy textures.
    pub fn ensure_texture_bindings(&mut self, used_mask: u64, ty: GpuTextureType) {
        for unit in 0..MTL_MAX_TEXTURE_SLOTS as u32 {
            if used_mask & (1u64 << unit.min(62)) != 0
                && !self.bound_textures.contains_key(&unit) {
                let dummy = self.get_dummy_texture(ty);
                self.texture_bind(dummy, unit, false);
            }
        }
    }
    /// Push constants occupy the last buffer slot when present.
    pub fn ensure_push_constant(&mut self, buffer: u64) {
        if buffer != 0 { self.bind_buffer(MTL_MAX_BUFFER_BINDINGS - 1, buffer, 0); } }
    pub fn bind_atomic_workaround_buffer(&mut self, buffer: u64, slot: u32) {
        self.bind_buffer(slot, buffer, 0); }
    pub fn bind_sampler_argument_buffer(&mut self, buffer: u64) {
        self.bind_buffer(MTL_MAX_BUFFER_BINDINGS - 2, buffer, 0); }
    pub fn ensure_buffer_bindings(&mut self, used_mask: u32) {
        for slot in 0..MTL_MAX_BUFFER_BINDINGS {
            if used_mask & (1u32 << slot.min(30)) != 0
                && !self.bound_buffers.contains_key(&slot) {
                let null = self.get_null_buffer();
                self.bind_buffer(slot, null, 0);
            }
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn frame_and_pass_lifecycle() {
        let mut ctx = MtlContext::new(1);
        ctx.activate(); ctx.begin_frame();
        ctx.default_framebuffer = 10; ctx.framebuffer_bind(10);
        ctx.set_viewport(0, 0, 800, 600);
        let enc = ctx.ensure_begin_render_pass();
        assert_ne!(enc, 0); assert_eq!(ctx.ensure_begin_render_pass(), enc);
        ctx.set_active_shader(5);
        assert!(ctx.ensure_render_pipeline_state(MtlPrimitiveType::Triangle));
        let pso = ctx.current_pso;
        assert!(ctx.ensure_render_pipeline_state(MtlPrimitiveType::Triangle));
        assert_eq!(ctx.current_pso, pso); // cached
        ctx.end_frame(); assert!(!ctx.in_frame && !ctx.render_pass_active);
    }
    #[test] fn bindings_and_dummies() {
        let mut ctx = MtlContext::new(1);
        ctx.texture_bind(7, 0, false); ctx.texture_bind(7, 0, false);
        assert_eq!(ctx.actions.iter().filter(|a|
            matches!(a, MtlContextAction::BindTexture { .. })).count(), 1);
        ctx.ensure_texture_bindings(0b101, GpuTextureType::Float2d);
        assert!(ctx.bound_textures.contains_key(&2));
        ctx.texture_unbind(7, false); assert!(!ctx.bound_textures.contains_key(&0));
        let s1 = ctx.get_sampler_from_state(MtlSamplerState::default());
        assert_eq!(s1, ctx.get_default_sampler_state());
        ctx.ensure_buffer_bindings(0b11);
        assert_eq!(ctx.bound_buffers.len(), 2);
        ctx.ensure_push_constant(99);
        assert_eq!(ctx.bound_buffers[&30], (99, 0));
        ctx.free_dummy_resources(); assert!(ctx.dummy_textures.is_empty());
    }
    #[test] fn compute_and_stats() {
        let mut ctx = MtlContext::new(1);
        ctx.compute_dispatch(4, 1, 1); // no shader: no dispatch
        assert!(ctx.actions.is_empty());
        ctx.set_active_shader(3); ctx.compute_dispatch(4, 2, 1);
        assert!(matches!(ctx.actions.last(),
            Some(MtlContextAction::Dispatch { groups: [4, 2, 1] })));
        ctx.recommended_max_working_set = 8 * 1024 * 1024 * 1024;
        ctx.allocated_size = 2 * 1024 * 1024 * 1024;
        assert_eq!(ctx.memory_statistics_get(),
            MemoryStatistics { total_mem_mb: 8192, free_mem_mb: 6144 });
        assert_eq!(global_memory_manager_acquire(), 1);
        assert_eq!(global_memory_manager_release(), 0);
    }
}

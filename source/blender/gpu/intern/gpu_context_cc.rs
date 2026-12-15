//! Context and backend lifecycle: creation, activation, frame boundaries,
//! render begin/end/step, backend selection and overrides, vsync override,
//! secondary contexts, and procedural dummy batches.
//!
//! Backend/GHOST work is recorded as actions over stand-in handles.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_context.cc";
pub const ORIGINAL_LINES: u32 = 798;
pub const STATUS: &str = "written-partial: GHOST window contexts and backend creation are recorded as actions";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContextHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GhostContextHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BatchHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertBufHandle(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendType { None, OpenGl, Vulkan, Metal }
impl BackendType {
    pub fn name(self) -> &'static str {
        match self { Self::None => "None", Self::OpenGl => "OpenGL",
            Self::Vulkan => "Vulkan", Self::Metal => "Metal" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProceduralKind { Points, Lines, Triangles, TriangleStrips }
impl ProceduralKind {
    pub fn primitive(self) -> &'static str {
        match self { Self::Points => "points", Self::Lines => "lines",
            Self::Triangles => "triangles", Self::TriangleStrips => "triangle_strip" }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    BackendCreate(BackendType), BackendDiscard,
    BackendInitResources, BackendDeleteResources,
    CreateContext { ghost: Option<GhostContextHandle> },
    DiscardContext(ContextHandle),
    Activate(ContextHandle), Deactivate(ContextHandle),
    BeginFrame(ContextHandle), EndFrame(ContextHandle),
    DebugPipelineCreation { ctx: ContextHandle, enable: bool },
    MainLock, MainUnlock,
    RenderBegin, RenderEnd, RenderStep { force_release: bool },
    CreateDummyVbo, CreateProceduralBatch(ProceduralKind),
    PrintSupportedDevices, ReleaseDrawingContext(GhostContextHandle),
}

#[derive(Debug, Default)]
struct ContextState {
    ghost: Option<GhostContextHandle>,
    dummy_vbo: Option<VertBufHandle>,
    procedural: HashMap<&'static str, BatchHandle>,
    debug_pipeline: bool,
    frame_open: bool,
}

#[derive(Debug)]
pub struct ContextManager {
    contexts: HashMap<ContextHandle, ContextState>,
    next_context: u32, next_batch: u32,
    active: Option<ContextHandle>,
    backend: BackendType, backend_users: usize,
    selection: BackendType, selection_override: Option<BackendType>,
    vsync: i32, vsync_override: Option<i32>,
    ghost_system: Option<u64>,
    preferred_device: Option<(i32, String)>,
    render_depth: usize, main_locked: bool,
    pub actions: Vec<Action>,
}
impl Default for ContextManager {
    fn default() -> Self {
        Self { contexts: HashMap::new(), next_context: 1, next_batch: 1, active: None,
            backend: BackendType::None, backend_users: 0, selection: BackendType::None,
            selection_override: None, vsync: 0, vsync_override: None, ghost_system: None,
            preferred_device: None, render_depth: 0, main_locked: false, actions: Vec::new() }
    }
}
impl ContextManager {
    pub fn new() -> Self { Self::default() }
    fn ensure_backend(&mut self) {
        if self.backend == BackendType::None {
            self.backend = if self.selection == BackendType::None {
                BackendType::OpenGl } else { self.selection };
            self.actions.push(Action::BackendCreate(self.backend));
            self.actions.push(Action::BackendInitResources);
        }
        self.backend_users += 1;
    }
    fn release_backend(&mut self) {
        self.backend_users = self.backend_users.saturating_sub(1);
        if self.backend_users == 0 && self.backend != BackendType::None {
            self.actions.push(Action::BackendDeleteResources);
            self.actions.push(Action::BackendDiscard);
            self.backend = BackendType::None;
        }
    }
    pub fn backend_supported(&self, available: &[BackendType]) -> bool {
        let wanted = self.selection_override.unwrap_or(self.selection);
        wanted == BackendType::None || available.contains(&wanted)
    }
    pub fn backend_type(&self) -> BackendType { self.backend }
    pub fn backend_name(&self) -> &'static str { self.backend.name() }
    pub fn context_create(&mut self, ghost: Option<GhostContextHandle>) -> ContextHandle {
        self.ensure_backend();
        let handle = ContextHandle(self.next_context);
        self.next_context += 1;
        self.contexts.insert(handle, ContextState { ghost, ..Default::default() });
        self.actions.push(Action::CreateContext { ghost });
        handle
    }
    pub fn context_discard(&mut self, ctx: ContextHandle) {
        if self.contexts.remove(&ctx).is_none() { return; }
        if self.active == Some(ctx) { self.active = None; }
        self.actions.push(Action::DiscardContext(ctx));
        self.release_backend();
    }
    pub fn context_active_set(&mut self, ctx: Option<ContextHandle>) {
        if let Some(old) = self.active { self.actions.push(Action::Deactivate(old)); }
        self.active = ctx.filter(|c| self.contexts.contains_key(c));
        if let Some(new) = self.active { self.actions.push(Action::Activate(new)); }
    }
    pub fn context_active_get(&self) -> Option<ContextHandle> { self.active }
    pub fn begin_frame(&mut self, ctx: ContextHandle) {
        if let Some(state) = self.contexts.get_mut(&ctx) {
            state.frame_open = true;
            self.actions.push(Action::BeginFrame(ctx));
        }
    }
    pub fn end_frame(&mut self, ctx: ContextHandle) {
        if let Some(state) = self.contexts.get_mut(&ctx) {
            if state.frame_open {
                state.frame_open = false;
                self.actions.push(Action::EndFrame(ctx));
            }
        }
    }
    pub fn debug_pipeline_creation(&mut self, ctx: ContextHandle, enable: bool) {
        if let Some(state) = self.contexts.get_mut(&ctx) {
            state.debug_pipeline = enable;
            self.actions.push(Action::DebugPipelineCreation { ctx, enable });
        }
    }
    pub fn main_lock(&mut self) { self.main_locked = true; self.actions.push(Action::MainLock); }
    pub fn main_unlock(&mut self) {
        self.main_locked = false; self.actions.push(Action::MainUnlock);
    }
    pub fn is_main_locked(&self) -> bool { self.main_locked }
    pub fn render_begin(&mut self) {
        self.render_depth += 1; self.actions.push(Action::RenderBegin);
    }
    pub fn render_end(&mut self) {
        self.render_depth = self.render_depth.saturating_sub(1);
        self.actions.push(Action::RenderEnd);
    }
    pub fn render_step(&mut self, force_resource_release: bool) {
        self.actions.push(Action::RenderStep { force_release: force_resource_release });
    }
    pub fn render_depth(&self) -> usize { self.render_depth }
    pub fn dummy_vbo_get(&mut self, ctx: ContextHandle) -> Option<VertBufHandle> {
        let state = self.contexts.get_mut(&ctx)?;
        if state.dummy_vbo.is_none() {
            state.dummy_vbo = Some(VertBufHandle(1));
            self.actions.push(Action::CreateDummyVbo);
        }
        state.dummy_vbo
    }
    pub fn procedural_batch_get(&mut self, ctx: ContextHandle,
                                kind: ProceduralKind) -> Option<BatchHandle> {
        self.dummy_vbo_get(ctx)?;
        let next = self.next_batch;
        let state = self.contexts.get_mut(&ctx)?;
        if let Some(existing) = state.procedural.get(kind.primitive()) {
            return Some(*existing);
        }
        let batch = BatchHandle(next);
        self.next_batch += 1;
        state.procedural.insert(kind.primitive(), batch);
        self.actions.push(Action::CreateProceduralBatch(kind));
        Some(batch)
    }
    pub fn ghost_system_set(&mut self, system: Option<u64>) { self.ghost_system = system; }
    pub fn ghost_system_get(&self) -> Option<u64> { self.ghost_system }
    pub fn backend_type_selection_set(&mut self, backend: BackendType) {
        self.selection = backend;
    }
    pub fn backend_type_selection_get(&self) -> BackendType {
        self.selection_override.unwrap_or(self.selection)
    }
    pub fn backend_type_selection_set_override(&mut self, backend: BackendType) {
        self.selection_override = Some(backend);
    }
    pub fn backend_type_selection_is_overridden(&self) -> bool {
        self.selection_override.is_some()
    }
    pub fn backend_type_selection_detect(&mut self, available: &[BackendType]) -> bool {
        for candidate in [BackendType::Vulkan, BackendType::Metal, BackendType::OpenGl] {
            if available.contains(&candidate) {
                self.selection = candidate;
                return true;
            }
        }
        self.selection = BackendType::None;
        false
    }
    pub fn vsync_get(&self) -> i32 { self.vsync_override.unwrap_or(self.vsync) }
    pub fn vsync_set(&mut self, vsync: i32) { self.vsync = vsync; }
    pub fn vsync_set_override(&mut self, vsync: i32) { self.vsync_override = Some(vsync); }
    pub fn vsync_is_overridden(&self) -> bool { self.vsync_override.is_some() }
    pub fn preferred_device_set_override(&mut self, index: i32, name: &str) {
        self.preferred_device = Some((index, name.into()));
    }
    pub fn preferred_device_get(&self) -> Option<&(i32, String)> {
        self.preferred_device.as_ref()
    }
    pub fn vulkan_supported_devices_print(&mut self) {
        self.actions.push(Action::PrintSupportedDevices);
    }
}

#[derive(Debug, Clone)]
pub struct SecondaryContextData {
    pub gpu_context: Option<ContextHandle>,
    pub ghost_context: Option<GhostContextHandle>,
}
impl ContextManager {
    pub fn create_secondary_context(&mut self, ghost: GhostContextHandle)
                                    -> SecondaryContextData {
        let previous = self.context_active_get();
        let ctx = self.context_create(Some(ghost));
        self.context_active_set(previous);
        SecondaryContextData { gpu_context: Some(ctx), ghost_context: Some(ghost) }
    }
    pub fn activate_secondary_context(&mut self, data: &SecondaryContextData) {
        self.context_active_set(data.gpu_context);
    }
    pub fn deactivate_secondary_context(&mut self, _data: &SecondaryContextData) {
        self.context_active_set(None);
    }
    pub fn destroy_secondary_context(&mut self, data: &mut SecondaryContextData) {
        if let Some(ctx) = data.gpu_context.take() { self.context_discard(ctx); }
        if let Some(ghost) = data.ghost_context.take() {
            self.actions.push(Action::ReleaseDrawingContext(ghost));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_backend_refcount() {
        let mut mgr = ContextManager::new();
        mgr.backend_type_selection_set(BackendType::Vulkan);
        let ctx = mgr.context_create(None);
        mgr.context_active_set(Some(ctx));
        assert_eq!(mgr.context_active_get(), Some(ctx));
        assert_eq!(mgr.backend_type(), BackendType::Vulkan);
        let batch = mgr.procedural_batch_get(ctx, ProceduralKind::Triangles).unwrap();
        assert_eq!(mgr.procedural_batch_get(ctx, ProceduralKind::Triangles), Some(batch));
        mgr.context_discard(ctx);
        assert_eq!(mgr.backend_type(), BackendType::None);
    }
    #[test]
    fn overrides_win() {
        let mut mgr = ContextManager::new();
        mgr.vsync_set(1);
        mgr.vsync_set_override(0);
        assert_eq!(mgr.vsync_get(), 0);
        assert!(mgr.vsync_is_overridden());
        assert!(mgr.backend_type_selection_detect(&[BackendType::OpenGl]));
        assert_eq!(mgr.backend_type_selection_get(), BackendType::OpenGl);
    }
}

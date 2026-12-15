//! Rust port of upstream Blender file `source/blender/gpu/GPU_context.hh`.
//! Upstream commit: 7d892b4e. Backend selection, context lifecycle, secondary contexts and render bracketing.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_context.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 214;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GHOST window/context creation, real backend probing and device enumeration omitted";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GpuBackendType {
    #[default]
    None = 0,
    OpenGl = 1 << 0,
    Metal = 1 << 1,
    Vulkan = 1 << 3,
    Any = 0xFFFF_FFFF,
}
impl GpuBackendType {
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::OpenGl => "OpenGL",
            Self::Metal => "Metal",
            Self::Vulkan => "Vulkan",
            Self::Any => "Any",
        }
    }
    pub fn is_concrete(self) -> bool {
        matches!(self, Self::OpenGl | Self::Metal | Self::Vulkan)
    }
}

/// Preferred-device override (index plus PCI-style vendor/device ids).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreferredDevice {
    pub index: i32,
    pub vendor_id: u32,
    pub device_id: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContextId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GhostWindowId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GhostContextId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GhostSystemId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextAction {
    BackendSelectionSet(GpuBackendType),
    BackendSelectionOverride(GpuBackendType),
    PreferredDeviceOverride(PreferredDevice),
    VsyncOverride(i32),
    ContextCreate { id: ContextId, window: GhostWindowId, ghost: GhostContextId },
    ContextDiscard(ContextId),
    ContextActiveSet(Option<ContextId>),
    BeginFrame(ContextId),
    EndFrame(ContextId),
    MainLock,
    MainUnlock,
    DebugPipelineCreation { ctx: ContextId, enable: bool },
    RenderBegin,
    RenderEnd,
    RenderStep { force_resource_release: bool },
    GhostSystemSet(GhostSystemId),
    SecondaryCreate { ghost: GhostContextId, gpu: ContextId },
    SecondaryActivate(ContextId),
    SecondaryDeactivate(ContextId),
    SecondaryDestroy(ContextId),
    PrintVulkanDevices,
}

/// Backend-selection and context bookkeeping. Detection inputs (which
/// backends the platform offers) are supplied by the caller.
#[derive(Clone, Debug, Default)]
pub struct ContextState {
    pub supported: Vec<GpuBackendType>,
    pub selection: GpuBackendType,
    pub selection_override: Option<GpuBackendType>,
    pub preferred_device: PreferredDevice,
    pub vsync: i32,
    pub vsync_override: Option<i32>,
    pub active: Option<ContextId>,
    pub contexts: Vec<ContextId>,
    pub ghost_system: Option<GhostSystemId>,
    pub main_lock_depth: u32,
    pub render_depth: u32,
    pub debug_pipeline_creation: bool,
    next_id: u32,
    pub actions: Vec<ContextAction>,
}
impl ContextState {
    pub fn new(supported: Vec<GpuBackendType>) -> Self {
        Self { supported, next_id: 1, ..Self::default() }
    }
    pub fn backend_supported(&self) -> bool {
        self.supported.iter().any(|b| b.is_concrete())
    }
    pub fn selection_set(&mut self, backend: GpuBackendType) {
        self.selection = backend;
        self.actions.push(ContextAction::BackendSelectionSet(backend));
    }
    pub fn selection_get(&self) -> GpuBackendType { self.selection }
    /// Effective backend: an override wins over the plain selection.
    pub fn backend_get_type(&self) -> GpuBackendType {
        self.selection_override.unwrap_or(self.selection)
    }
    pub fn backend_get_name(&self) -> &'static str { self.backend_get_type().name() }
    /// Pick the first supported concrete backend; false when none.
    pub fn selection_detect(&mut self) -> bool {
        match self.supported.iter().copied().find(|b| b.is_concrete()) {
            Some(b) => { self.selection = b; true }
            None => false,
        }
    }
    pub fn selection_set_override(&mut self, backend: GpuBackendType) {
        self.selection_override = Some(backend);
        self.actions.push(ContextAction::BackendSelectionOverride(backend));
    }
    pub fn selection_is_overridden(&self) -> bool { self.selection_override.is_some() }
    pub fn preferred_device_set_override(&mut self, device: PreferredDevice) {
        self.preferred_device = device;
        self.actions.push(ContextAction::PreferredDeviceOverride(device));
    }
    pub fn preferred_device_get(&self) -> PreferredDevice { self.preferred_device }
    pub fn print_vulkan_supported_devices(&mut self) {
        self.actions.push(ContextAction::PrintVulkanDevices);
    }
    pub fn vsync_get(&self) -> i32 { self.vsync_override.unwrap_or(self.vsync) }
    pub fn vsync_set_override(&mut self, vsync: i32) {
        self.vsync_override = Some(vsync);
        self.actions.push(ContextAction::VsyncOverride(vsync));
    }
    pub fn vsync_is_overridden(&self) -> bool { self.vsync_override.is_some() }

    fn alloc_id(&mut self) -> ContextId {
        let id = ContextId(self.next_id);
        self.next_id += 1;
        self.contexts.push(id);
        id
    }
    pub fn context_create(&mut self, window: GhostWindowId, ghost: GhostContextId) -> ContextId {
        let id = self.alloc_id();
        self.actions.push(ContextAction::ContextCreate { id, window, ghost });
        id
    }
    pub fn context_discard(&mut self, id: ContextId) {
        self.contexts.retain(|c| *c != id);
        if self.active == Some(id) { self.active = None; }
        self.actions.push(ContextAction::ContextDiscard(id));
    }
    pub fn context_active_set(&mut self, id: Option<ContextId>) {
        self.active = id;
        self.actions.push(ContextAction::ContextActiveSet(id));
    }
    pub fn context_active_get(&self) -> Option<ContextId> { self.active }
    pub fn context_begin_frame(&mut self, id: ContextId) {
        self.actions.push(ContextAction::BeginFrame(id));
    }
    pub fn context_end_frame(&mut self, id: ContextId) {
        self.actions.push(ContextAction::EndFrame(id));
    }
    pub fn main_lock(&mut self) {
        self.main_lock_depth += 1;
        self.actions.push(ContextAction::MainLock);
    }
    pub fn main_unlock(&mut self) {
        self.main_lock_depth = self.main_lock_depth.saturating_sub(1);
        self.actions.push(ContextAction::MainUnlock);
    }
    pub fn debug_pipeline_creation(&mut self, ctx: ContextId, enable: bool) {
        self.debug_pipeline_creation = enable;
        self.actions.push(ContextAction::DebugPipelineCreation { ctx, enable });
    }
    pub fn render_begin(&mut self) {
        self.render_depth += 1;
        self.actions.push(ContextAction::RenderBegin);
    }
    pub fn render_end(&mut self) {
        self.render_depth = self.render_depth.saturating_sub(1);
        self.actions.push(ContextAction::RenderEnd);
    }
    pub fn render_step(&mut self, force_resource_release: bool) {
        self.actions.push(ContextAction::RenderStep { force_resource_release });
    }
    pub fn ghost_system_set(&mut self, system: GhostSystemId) {
        self.ghost_system = Some(system);
        self.actions.push(ContextAction::GhostSystemSet(system));
    }
    pub fn ghost_system_get(&self) -> Option<GhostSystemId> { self.ghost_system }

    pub fn create_secondary_context(&mut self, ghost: GhostContextId) -> SecondaryContextData {
        let gpu = self.alloc_id();
        self.actions.push(ContextAction::SecondaryCreate { ghost, gpu });
        SecondaryContextData { ghost_context: Some(ghost), gpu_context: Some(gpu) }
    }
    pub fn activate_secondary_context(&mut self, data: &SecondaryContextData) {
        if let Some(id) = data.gpu_context {
            self.active = Some(id);
            self.actions.push(ContextAction::SecondaryActivate(id));
        }
    }
    pub fn deactivate_secondary_context(&mut self, data: &SecondaryContextData) {
        if let Some(id) = data.gpu_context {
            if self.active == Some(id) { self.active = None; }
            self.actions.push(ContextAction::SecondaryDeactivate(id));
        }
    }
    pub fn destroy_secondary_context(&mut self, data: &mut SecondaryContextData) {
        if let Some(id) = data.gpu_context.take() {
            self.contexts.retain(|c| *c != id);
            self.actions.push(ContextAction::SecondaryDestroy(id));
        }
        data.ghost_context = None;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SecondaryContextData {
    pub ghost_context: Option<GhostContextId>,
    pub gpu_context: Option<ContextId>,
}

/// RAII-style owner mirroring the upstream secondary-context wrapper:
/// activation is explicit, destruction is recorded on drop of the data
/// through `destroy` (no hidden global state to touch in `Drop`).
#[derive(Clone, Debug, Default)]
pub struct SecondaryContext {
    pub data: SecondaryContextData,
}
impl SecondaryContext {
    pub fn new(state: &mut ContextState, ghost: GhostContextId) -> Self {
        Self { data: state.create_secondary_context(ghost) }
    }
    pub fn activate(&self, state: &mut ContextState) {
        state.activate_secondary_context(&self.data);
    }
    pub fn destroy(&mut self, state: &mut ContextState) {
        state.destroy_secondary_context(&mut self.data);
    }
}

/// Scoped pipeline-creation debug flag: enables on construction and
/// restores on `finish` (explicit, since the state is borrowed data).
pub struct DebugScopePipelineCreation {
    pub context: ContextId,
    finished: bool,
}
impl DebugScopePipelineCreation {
    pub fn new(state: &mut ContextState, context: ContextId) -> Self {
        state.debug_pipeline_creation(context, true);
        Self { context, finished: false }
    }
    pub fn finish(&mut self, state: &mut ContextState) {
        if !self.finished {
            state.debug_pipeline_creation(self.context, false);
            self.finished = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_and_contexts() {
        let mut s = ContextState::new(vec![GpuBackendType::Vulkan]);
        assert!(s.backend_supported());
        assert!(s.selection_detect());
        assert_eq!(s.backend_get_name(), "Vulkan");
        s.selection_set_override(GpuBackendType::OpenGl);
        assert!(s.selection_is_overridden());
        assert_eq!(s.backend_get_type(), GpuBackendType::OpenGl);
        let ctx = s.context_create(GhostWindowId(1), GhostContextId(2));
        s.context_active_set(Some(ctx));
        s.context_discard(ctx);
        assert_eq!(s.context_active_get(), None);
    }
}

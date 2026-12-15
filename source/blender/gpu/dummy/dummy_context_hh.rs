//! Rust port of upstream Blender file `source/blender/gpu/dummy/dummy_context.hh`.
//! Upstream commit: 7d892b4e. No-op context with its dummy back framebuffer.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/dummy/dummy_context.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 58;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const DUMMY_FRAMEBUFFER_NAME: &str = "DummyFramebuffer";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DummyContextAction {
    Activate,
    Deactivate,
    BeginFrame,
    EndFrame,
    Flush,
    Finish,
    MemoryStatisticsGet,
    DebugGroupBegin { name: String },
    DebugGroupEnd,
    DebugCaptureBegin { title: String },
    DebugCaptureEnd,
    DebugCaptureScopeCreate { name: String },
    DebugCaptureScopeBegin,
    DebugCaptureScopeEnd,
    DebugUnbindAllUbo,
    DebugUnbindAllSsbo,
    FreeResources,
}

/// Context whose back-left and active framebuffers are one dummy
/// framebuffer; every operation is a no-op, captures always refuse.
#[derive(Clone, Debug)]
pub struct DummyContext {
    pub back_left: String,
    pub active_fb: String,
    pub actions: Vec<DummyContextAction>,
}
impl Default for DummyContext {
    fn default() -> Self { Self::new() }
}
impl DummyContext {
    pub fn new() -> Self {
        Self {
            back_left: DUMMY_FRAMEBUFFER_NAME.to_string(),
            active_fb: DUMMY_FRAMEBUFFER_NAME.to_string(),
            actions: Vec::new(),
        }
    }
    pub fn free_resources(&mut self) {
        self.actions.push(DummyContextAction::FreeResources);
    }
    pub fn activate(&mut self) { self.actions.push(DummyContextAction::Activate); }
    pub fn deactivate(&mut self) {
        self.actions.push(DummyContextAction::Deactivate);
    }
    pub fn begin_frame(&mut self) {
        self.actions.push(DummyContextAction::BeginFrame);
    }
    pub fn end_frame(&mut self) { self.actions.push(DummyContextAction::EndFrame); }
    pub fn flush(&mut self) { self.actions.push(DummyContextAction::Flush); }
    pub fn finish(&mut self) { self.actions.push(DummyContextAction::Finish); }
    /// Leaves both outputs untouched, as upstream does.
    pub fn memory_statistics_get(&mut self, _total: &mut i32, _free: &mut i32) {
        self.actions.push(DummyContextAction::MemoryStatisticsGet);
    }
    pub fn debug_group_begin(&mut self, name: &str, _index: i32) {
        self.actions.push(DummyContextAction::DebugGroupBegin {
            name: name.to_string() });
    }
    pub fn debug_group_end(&mut self) {
        self.actions.push(DummyContextAction::DebugGroupEnd);
    }
    pub fn debug_capture_begin(&mut self, title: &str) -> bool {
        self.actions.push(DummyContextAction::DebugCaptureBegin {
            title: title.to_string() });
        false
    }
    pub fn debug_capture_end(&mut self) {
        self.actions.push(DummyContextAction::DebugCaptureEnd);
    }
    pub fn debug_capture_scope_create(&mut self, name: &str) -> Option<u32> {
        self.actions.push(DummyContextAction::DebugCaptureScopeCreate {
            name: name.to_string() });
        None
    }
    pub fn debug_capture_scope_begin(&mut self, _scope: Option<u32>) -> bool {
        self.actions.push(DummyContextAction::DebugCaptureScopeBegin);
        false
    }
    pub fn debug_capture_scope_end(&mut self, _scope: Option<u32>) {
        self.actions.push(DummyContextAction::DebugCaptureScopeEnd);
    }
    pub fn debug_unbind_all_ubo(&mut self) {
        self.actions.push(DummyContextAction::DebugUnbindAllUbo);
    }
    pub fn debug_unbind_all_ssbo(&mut self) {
        self.actions.push(DummyContextAction::DebugUnbindAllSsbo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_contract() {
        let mut ctx = DummyContext::new();
        assert_eq!(ctx.back_left, ctx.active_fb);
        assert!(!ctx.debug_capture_begin("cap"));
        assert_eq!(ctx.debug_capture_scope_create("s"), None);
        assert!(!ctx.debug_capture_scope_begin(None));
        let (mut total, mut free) = (7, 9);
        ctx.memory_statistics_get(&mut total, &mut free);
        assert_eq!((total, free), (7, 9));
    }
}

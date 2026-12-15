//! Rust port of upstream Blender file `source/blender/gpu/dummy/dummy_backend.hh`.
//! Upstream commit: 7d892b4e. No-op backend: every allocation result and capability mirrors upstream.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/dummy/dummy_backend.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 114;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Platform identity the dummy backend reports: any device/OS/driver,
/// unsupported, no backend, unknown vendor, immediate-mode rendering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DummyPlatform {
    pub device_mask: u32,
    pub os_mask: u32,
    pub driver_mask: u32,
    pub support_level: u8,
    pub backend_type: u32,
    pub vendor: &'static str,
    pub renderer: &'static str,
    pub version: &'static str,
    pub architecture: u8,
}
pub const DUMMY_PLATFORM: DummyPlatform = DummyPlatform {
    device_mask: 0xff,
    os_mask: 0xff00,
    driver_mask: 0xff0000,
    support_level: 2, // unsupported
    backend_type: 0,  // none
    vendor: "Unknown",
    renderer: "",
    version: "",
    architecture: 0, // immediate-mode rendering
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DummyBackendAction {
    InitResources,
    DeleteResources,
    ComputeDispatch { groups: [i32; 3] },
    ComputeDispatchIndirect,
    ContextAlloc,
    BatchAlloc,
    FrameBufferAlloc { name: String },
    VertBufAlloc,
    ShaderCacheDirClearOld,
    RenderBegin,
    RenderEnd,
    RenderStep { force_resource_release: bool },
}

/// Which allocations the dummy backend satisfies with a real (no-op)
/// object versus null, exactly as upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocResult { Object, Null }

#[derive(Clone, Debug, Default)]
pub struct DummyBackend {
    pub platform: DummyPlatform,
    pub actions: Vec<DummyBackendAction>,
}
impl Default for DummyPlatform {
    fn default() -> Self { DUMMY_PLATFORM.clone() }
}
impl DummyBackend {
    pub fn new() -> Self { Self::default() }
    pub fn init_resources(&mut self) {
        self.actions.push(DummyBackendAction::InitResources);
    }
    pub fn delete_resources(&mut self) {
        self.actions.push(DummyBackendAction::DeleteResources);
    }
    pub fn compute_dispatch(&mut self, groups: [i32; 3]) {
        self.actions.push(DummyBackendAction::ComputeDispatch { groups });
    }
    pub fn compute_dispatch_indirect(&mut self) {
        self.actions.push(DummyBackendAction::ComputeDispatchIndirect);
    }
    pub fn context_alloc(&mut self) -> AllocResult {
        self.actions.push(DummyBackendAction::ContextAlloc);
        AllocResult::Object
    }
    pub fn batch_alloc(&mut self) -> AllocResult {
        self.actions.push(DummyBackendAction::BatchAlloc);
        AllocResult::Object
    }
    pub fn fence_alloc(&mut self) -> AllocResult { AllocResult::Null }
    pub fn work_in_flight_alloc(&mut self, _max_in_flight: u32) -> AllocResult {
        AllocResult::Null
    }
    pub fn framebuffer_alloc(&mut self, name: &str) -> AllocResult {
        self.actions.push(DummyBackendAction::FrameBufferAlloc {
            name: name.to_string() });
        AllocResult::Object
    }
    pub fn indexbuf_alloc(&mut self) -> AllocResult { AllocResult::Null }
    pub fn pixelbuf_alloc(&mut self, _size: usize) -> AllocResult { AllocResult::Null }
    pub fn querypool_alloc(&mut self) -> AllocResult { AllocResult::Null }
    pub fn shader_alloc(&mut self, _name: &str) -> AllocResult { AllocResult::Null }
    pub fn texture_alloc(&mut self, _name: &str) -> AllocResult { AllocResult::Null }
    pub fn texturepool_alloc(&mut self) -> AllocResult { AllocResult::Null }
    pub fn uniformbuf_alloc(&mut self, _size: usize, _name: &str) -> AllocResult {
        AllocResult::Null
    }
    pub fn storagebuf_alloc(&mut self, _size: usize, _usage: u32,
                            _name: &str) -> AllocResult {
        AllocResult::Null
    }
    pub fn vertbuf_alloc(&mut self) -> AllocResult {
        self.actions.push(DummyBackendAction::VertBufAlloc);
        AllocResult::Object
    }
    pub fn tlas_alloc(&mut self, _name: &str) -> AllocResult { AllocResult::Null }
    pub fn blas_alloc(&mut self, _name: &str) -> AllocResult { AllocResult::Null }
    pub fn shader_cache_dir_clear_old(&mut self) {
        self.actions.push(DummyBackendAction::ShaderCacheDirClearOld);
    }
    pub fn render_begin(&mut self) {
        self.actions.push(DummyBackendAction::RenderBegin);
    }
    pub fn render_end(&mut self) {
        self.actions.push(DummyBackendAction::RenderEnd);
    }
    pub fn render_step(&mut self, force_resource_release: bool) {
        self.actions.push(DummyBackendAction::RenderStep {
            force_resource_release });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alloc_contract() {
        let mut backend = DummyBackend::new();
        assert_eq!(backend.platform.vendor, "Unknown");
        assert_eq!(backend.context_alloc(), AllocResult::Object);
        assert_eq!(backend.batch_alloc(), AllocResult::Object);
        assert_eq!(backend.framebuffer_alloc("fb"), AllocResult::Object);
        assert_eq!(backend.vertbuf_alloc(), AllocResult::Object);
        assert_eq!(backend.shader_alloc("s"), AllocResult::Null);
        assert_eq!(backend.texture_alloc("t"), AllocResult::Null);
        assert_eq!(backend.fence_alloc(), AllocResult::Null);
    }
}

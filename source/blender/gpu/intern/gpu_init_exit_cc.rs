//! GPU subsystem init/exit: ordered bring-up of backend resources, shader
//! dependencies, create-info registry, builtin shaders, pass cache and
//! batches; teardown in reverse. Repeated init is a no-op.
//!
//! Each subsystem step is recorded as an action.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_init_exit.cc";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written-partial: subsystem init/teardown bodies are recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    BackendInitResources,
    ShaderDependencyInit,
    ShaderCreateInfoInit,
    ShaderBuiltinWarmUp,
    PassCacheInit,
    BatchInit,
    BatchExit,
    PassCacheFree,
    MaterialDefaultsFreeGpu,
    ShaderFreeBuiltinShaders,
    BackendDeleteResources,
    ShaderDependencyExit,
    ShaderCreateInfoExit,
}

#[derive(Debug, Default)]
pub struct GpuLifecycle {
    initialized: bool,
    pub actions: Vec<Action>,
}
impl GpuLifecycle {
    pub fn new() -> Self { Self::default() }
    pub fn is_init(&self) -> bool { self.initialized }
    pub fn init(&mut self) {
        if self.initialized { return; }
        self.initialized = true;
        self.actions.extend([
            Action::BackendInitResources,
            Action::ShaderDependencyInit,
            Action::ShaderCreateInfoInit,
            Action::ShaderBuiltinWarmUp,
            Action::PassCacheInit,
            Action::BatchInit,
        ]);
    }
    pub fn exit(&mut self) {
        if !self.initialized { return; }
        self.actions.extend([
            Action::BatchExit,
            Action::PassCacheFree,
            Action::MaterialDefaultsFreeGpu,
            Action::ShaderFreeBuiltinShaders,
            Action::BackendDeleteResources,
            Action::ShaderDependencyExit,
            Action::ShaderCreateInfoExit,
        ]);
        self.initialized = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_idempotent_and_exit_reverses() {
        let mut gpu = GpuLifecycle::new();
        assert!(!gpu.is_init());
        gpu.init();
        gpu.init();
        assert!(gpu.is_init());
        assert_eq!(gpu.actions.len(), 6);
        gpu.exit();
        assert!(!gpu.is_init());
        assert_eq!(gpu.actions.len(), 13);
        gpu.exit();
        assert_eq!(gpu.actions.len(), 13);
        gpu.init();
        assert!(gpu.is_init());
    }
}

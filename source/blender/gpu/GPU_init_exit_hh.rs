//! Rust port of upstream Blender file `source/blender/gpu/GPU_init_exit.hh`.
//! Upstream commit: 7d892b4e. GPU module init/exit lifecycle flags.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_init_exit.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 17;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend resource creation/teardown omitted";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitAction { Init, Exit }

/// Lifecycle state for the GPU module. Init is idempotent in the
/// mirror (repeat calls are recorded but do not stack), matching the
/// single global backend upstream.
#[derive(Clone, Debug, Default)]
pub struct GpuInitState {
    pub initialized: bool,
    pub init_count: u32,
    pub actions: Vec<InitAction>,
}
impl GpuInitState {
    pub fn init(&mut self) {
        self.actions.push(InitAction::Init);
        if !self.initialized {
            self.initialized = true;
            self.init_count += 1;
        }
    }
    pub fn exit(&mut self) {
        self.actions.push(InitAction::Exit);
        self.initialized = false;
    }
    pub fn is_init(&self) -> bool { self.initialized }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let mut s = GpuInitState::default();
        assert!(!s.is_init());
        s.init();
        s.init();
        assert!(s.is_init());
        assert_eq!(s.init_count, 1);
        s.exit();
        assert!(!s.is_init());
    }
}

//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Context.hh`.
//!
//! Abstract context base: params, user data, active-context slot, default failure hooks, Win32 check helpers.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Context.hh";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VSyncMode { Unset = -2, Auto = -1, Off = 0, On = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextParams { pub is_stereo_visual: bool, pub is_debug: bool, pub no_hw_rt: bool, pub use_alpha: bool, pub vsync: VSyncMode }
impl Default for ContextParams {
    fn default() -> Self { Self { is_stereo_visual: false, is_debug: false, no_hw_rt: false, use_alpha: false, vsync: VSyncMode::Unset } }
}

/// Stand-in for the thread-local active context: caller-owned slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveContext(pub Option<u64>);
impl ActiveContext {
    pub fn get(&self) -> Option<u64> { self.0 }
    pub fn set(&mut self, id: u64) { self.0 = Some(id); }
    pub fn clear_if(&mut self, id: u64) { if self.0 == Some(id) { self.0 = None; } }
    pub fn clear(&mut self) { self.0 = None; }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub id: u64, pub params: ContextParams, pub user_data: u64, pub actions: Vec<String>,
}
impl Context {
    pub fn new(id: u64, params: ContextParams) -> Self { Self { id, params, user_data: 0, actions: Vec::new() } }
    pub fn destroy(&self, active: &mut ActiveContext) { active.clear_if(self.id); }
    pub fn update_drawing_context(&self) -> Success { Success::Failure }
    pub fn set_swap_interval(&self, _interval: i32) -> Success { Success::Failure }
    pub fn get_swap_interval(&self) -> Option<i32> { None }
    pub fn is_stereo_visual(&self) -> bool { self.params.is_stereo_visual }
    pub fn has_alpha(&self) -> bool { self.params.use_alpha }
    pub fn get_vsync(&self) -> VSyncMode { self.params.vsync }
    pub fn is_upside_down(&self) -> bool { false }
    pub fn default_framebuffer(&self) -> u32 { 0 }
    pub fn get_vulkan_handles(&self) -> Success { Success::Failure }
    pub fn get_vulkan_swap_chain_format(&self) -> Success { Success::Failure }
    pub fn set_vulkan_swap_buffers_callbacks(&self) -> Success { Success::Failure }
}
pub const ERROR_PROFILE_DOES_NOT_MATCH_DEVICE: u32 = 0x7E7;
/// win32_chk message selection (low 16 bits of the error code).
pub fn win32_error_message(error: u32) -> Option<&'static str> {
    match error & 0xFFFF {
        0x2095 => Some("The specified OpenGL version and feature set are either invalid or not supported.\n"),
        0x2096 => Some("The specified OpenGL profile and feature set are either invalid or not supported.\n"),
        0x2043 => Some("The specified pixel type is invalid.\n"),
        0x2054 => Some("The device contexts specified are not compatible. This can occur if the device contexts are managed by different drivers or possibly on different graphics adapters.\n"),
        ERROR_PROFILE_DOES_NOT_MATCH_DEVICE => Some("The specified profile is intended for a device of a different type than the specified device.\n"),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_active() {
        let mut active = ActiveContext::default();
        let c = Context::new(7, ContextParams::default());
        active.set(7); c.destroy(&mut active); assert_eq!(active.get(), None);
        assert_eq!(c.update_drawing_context(), Success::Failure);
        assert_eq!(c.default_framebuffer(), 0);
        assert!(win32_error_message(0x7E7).unwrap().contains("different type"));
        assert!(win32_error_message(12345).is_none());
    }
}

//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextNone.hh`.
//!
//! Headless/no-op context declaration; swap interval defaults to 1.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextNone.hh";
pub const ORIGINAL_LINES: u32 = 76;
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
pub struct ContextNone { pub id: u64, pub params: ContextParams, pub swap_interval: i32, pub actions: Vec<String> }
impl ContextNone {
    pub fn new(id: u64, params: ContextParams) -> Self { Self { id, params, swap_interval: 1, actions: Vec::new() } }
    pub fn swap_buffer_acquire(&self) -> Success { Success::Success }
    pub fn swap_buffer_release(&self) -> Success { Success::Success }
    pub fn activate(&mut self, active: &mut ActiveContext) -> Success { active.set(self.id); Success::Success }
    pub fn release(&mut self, active: &mut ActiveContext) -> Success { active.clear(); Success::Success }
    pub fn update(&self) -> Success { Success::Success }
    pub fn initialize(&mut self, active: &mut ActiveContext) -> Success { active.set(self.id); Success::Success }
    pub fn release_native_handles(&self) -> Success { Success::Success }
    pub fn set_swap_interval(&mut self, interval: i32) -> Success { self.swap_interval = interval; Success::Success }
    pub fn get_swap_interval(&self) -> (Success, i32) { (Success::Success, self.swap_interval) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn always_succeeds() {
        let mut active = ActiveContext::default();
        let mut c = ContextNone::new(3, ContextParams::default());
        assert_eq!(c.get_swap_interval(), (Success::Success, 1));
        assert_eq!(c.initialize(&mut active), Success::Success);
        assert_eq!(active.get(), Some(3));
        c.set_swap_interval(0); assert_eq!(c.get_swap_interval().1, 0);
        c.release(&mut active); assert_eq!(active.get(), None);
        assert_eq!(c.swap_buffer_release(), Success::Success);
    }
}

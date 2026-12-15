//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextSDL.cc`.
//!
//! SDL context init (attributes, hidden offscreen window, vsync), activate/release/swap, shared teardown.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextSDL.cc";
pub const ORIGINAL_LINES: u32 = 176;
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

pub const SDL_OPENGL_FLAGS_DEFAULT: i32 = 0;
pub const SDL_RESET_NOTIFICATION_STRATEGY_DEFAULT: i32 = 0;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedSdlContext { pub context: u64, pub count: i32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextSdl {
    pub id: u64, pub params: ContextParams, pub window: u64, pub hidden_window: u64,
    pub profile_mask: i32, pub major: i32, pub minor: i32, pub flags: i32,
    pub reset_strategy: i32, pub context: u64, pub swap_interval: i32, pub actions: Vec<String>,
}
impl ContextSdl {
    pub fn new(id: u64, params: ContextParams, window: u64, profile_mask: i32, major: i32, minor: i32, flags: i32, reset_strategy: i32) -> Self {
        Self { id, params, window, hidden_window: 0, profile_mask, major, minor, flags,
               reset_strategy, context: 0, swap_interval: 1, actions: Vec::new() }
    }
    pub fn swap_buffer_acquire(&self) -> Success { Success::Success }
    /// GL attributes set during initialize, in upstream order.
    pub fn gl_attributes(&self) -> Vec<(&'static str, i32)> {
        let mut a = vec![("PROFILE_MASK", self.profile_mask), ("MAJOR_VERSION", self.major),
            ("MINOR_VERSION", self.minor), ("CONTEXT_FLAGS", self.flags),
            ("SHARE_WITH_CURRENT_CONTEXT", 1), ("DOUBLEBUFFER", 1),
            ("RED_SIZE", 8), ("GREEN_SIZE", 8), ("BLUE_SIZE", 8)];
        // needAlpha is hard-coded false upstream: no ALPHA_SIZE.
        if self.params.is_stereo_visual { a.push(("STEREO", 1)); }
        a
    }
    pub fn initialize(&mut self, active: &mut ActiveContext, shared: &mut SharedSdlContext, created_context: u64, make_current_ok: bool) -> Success {
        self.actions.push("set_gl_attributes".into());
        if self.window == 0 {
            self.hidden_window = 1;
            self.window = self.hidden_window;
            self.actions.push("create_hidden_window:Offscreen Context Windows:1x1:OPENGL|BORDERLESS|HIDDEN".into());
        }
        self.context = created_context;
        if self.context == 0 { return Success::Failure; }
        if shared.context == 0 { shared.context = self.context; }
        shared.count += 1;
        let _ = make_current_ok; // upstream overwrites with Success below
        if self.params.vsync != VSyncMode::Unset { self.set_swap_interval(self.params.vsync as i32, true); }
        self.actions.push("init_clear_gl".into());
        self.actions.push("swap_window".into());
        active.set(self.id);
        Success::Success
    }
    pub fn activate(&mut self, active: &mut ActiveContext, make_current_ok: bool) -> Success {
        if self.context == 0 { return Success::Failure; }
        active.set(self.id);
        if make_current_ok { Success::Success } else { Success::Failure }
    }
    pub fn release(&mut self, active: &mut ActiveContext, make_current_ok: bool) -> Success {
        if self.context == 0 { return Success::Failure; }
        active.clear();
        if make_current_ok { Success::Success } else { Success::Failure }
    }
    pub fn swap_buffer_release(&mut self) -> Success { self.actions.push("swap_window".into()); Success::Success }
    pub fn release_native_handles(&mut self) -> Success { self.window = 0; Success::Success }
    pub fn set_swap_interval(&mut self, interval: i32, ok: bool) -> Success {
        if ok { self.swap_interval = interval; Success::Success } else { Success::Failure }
    }
    pub fn get_swap_interval(&self, ok: bool) -> Option<i32> { if ok { Some(self.swap_interval) } else { None } }
    /// Destructor shared-context bookkeeping.
    pub fn destroy(&mut self, shared: &mut SharedSdlContext, current_context: u64) {
        if self.context == 0 { return; }
        if self.window != 0 && self.context == current_context { self.actions.push("make_current_none".into()); }
        if self.context != shared.context || shared.count == 1 {
            shared.count -= 1;
            if shared.count == 0 { shared.context = 0; }
            self.actions.push("destroy_context".into());
        }
        if self.hidden_window != 0 { self.actions.push("destroy_hidden_window".into()); self.hidden_window = 0; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let mut active = ActiveContext::default();
        let mut shared = SharedSdlContext::default();
        let mut p = ContextParams::default(); p.vsync = VSyncMode::Off;
        let mut c = ContextSdl::new(1, p, 0, 1, 4, 5, 0, 0);
        assert_eq!(c.activate(&mut active, true), Success::Failure);
        assert_eq!(c.initialize(&mut active, &mut shared, 77, true), Success::Success);
        assert_eq!((shared.context, shared.count, c.swap_interval), (77, 1, 0));
        assert!(c.gl_attributes().iter().all(|(n, _)| *n != "ALPHA_SIZE"));
        c.destroy(&mut shared, 77);
        assert_eq!((shared.context, shared.count), (0, 0));
    }
}

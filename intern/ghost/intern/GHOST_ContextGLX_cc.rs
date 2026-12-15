//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextGLX.cc`.
//!
//! GLX context implementation logic.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextGLX.cc";
pub const ORIGINAL_LINES: u32 = 453;
pub const STATUS: &str = "written-partial: GLX/epoxy calls recorded as actions; profile gating, attribute lists, pbuffer fallback and shared teardown modelled";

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

pub const GLX_OPENGL_FLAGS_DEFAULT: i32 = 0;
pub const GLX_RESET_NOTIFICATION_STRATEGY_DEFAULT: i32 = 0;
pub mod glx_profile { pub const CORE: i32 = 0x0001; pub const COMPATIBILITY: i32 = 0x0002; pub const ES: i32 = 0x0004; }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedGlxContext { pub context: u64, pub count: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlxExtensions { pub create_context: bool, pub create_context_profile: bool, pub create_context_robustness: bool, pub es_profile: bool, pub es2_profile: bool, pub swap_control: bool }
/// GHOST_X11_GL_GetAttributes: returns count written (<= attribs_max).
pub fn x11_gl_get_attributes(is_stereo_visual: bool, need_alpha: bool, for_fb_config: bool, attribs_max: usize) -> Vec<i32> {
    // Symbolic values: attribute names encoded as small ids in order.
    let mut a = Vec::new();
    if is_stereo_visual { a.push(1); a.push(1); }
    if for_fb_config { a.push(2); a.push(1); } else { a.push(3); }
    a.push(4); a.push(1); // DOUBLEBUFFER, True
    a.push(5); a.push(1); // RED_SIZE, True
    a.push(6); a.push(1); // BLUE_SIZE, True
    a.push(7); a.push(1); // GREEN_SIZE, True
    if need_alpha { a.push(8); a.push(1); }
    a.push(0);
    assert!(a.len() <= attribs_max, "attribute size too small");
    a
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextGlx {
    pub id: u64, pub params: ContextParams, pub window: u64, pub display: u64, pub fbconfig: u64,
    pub profile_mask: i32, pub major: i32, pub minor: i32, pub flags: i32, pub reset_strategy: i32,
    pub context: u64, pub swap_interval: i32, pub warnings: Vec<String>, pub actions: Vec<String>,
}
impl ContextGlx {
    pub fn new(id: u64, params: ContextParams, window: u64, display: u64, fbconfig: u64,
               profile_mask: i32, major: i32, minor: i32, flags: i32, reset_strategy: i32) -> Self {
        Self { id, params, window, display, fbconfig, profile_mask, major, minor, flags,
               reset_strategy, context: 0, swap_interval: 1, warnings: Vec::new(), actions: Vec::new() }
    }
    pub fn swap_buffer_acquire(&self) -> Success { Success::Success }
    /// Effective profile mask after extension gating, with warnings.
    pub fn effective_profile_mask(&mut self, ext: &GlxExtensions) -> i32 {
        let core = self.profile_mask & glx_profile::CORE;
        let compat = self.profile_mask & glx_profile::COMPATIBILITY;
        let es = self.profile_mask & glx_profile::ES;
        if !ext.create_context_profile && core != 0 { self.warnings.push("core profile not available".into()); }
        if !ext.create_context_profile && compat != 0 { self.warnings.push("compatibility profile not available".into()); }
        if !ext.es_profile && es != 0 && self.major == 1 { self.warnings.push("ES profile not available".into()); }
        if !ext.es2_profile && es != 0 && self.major == 2 { self.warnings.push("ES2 profile not available".into()); }
        let mut mask = 0;
        if ext.create_context_profile && core != 0 { mask |= core; }
        if ext.create_context_profile && compat != 0 { mask |= compat; }
        if ext.es_profile && es != 0 { mask |= es; }
        if mask != self.profile_mask { self.warnings.push("ignoring untested profile mask bits".into()); }
        mask
    }
    pub fn context_attributes(&mut self, ext: &GlxExtensions) -> Vec<(&'static str, i32)> {
        let mask = self.effective_profile_mask(ext);
        let mut a = Vec::new();
        if mask != 0 { a.push(("CONTEXT_PROFILE_MASK_ARB", mask)); }
        if self.major != 0 {
            a.push(("CONTEXT_MAJOR_VERSION_ARB", self.major));
            a.push(("CONTEXT_MINOR_VERSION_ARB", self.minor));
        }
        a.push(("CONTEXT_FLAGS_ARB", self.flags));
        if ext.create_context_robustness {
            a.push(("CONTEXT_RESET_NOTIFICATION_STRATEGY_ARB", self.reset_strategy));
        } else { self.warnings.push("cannot set reset notification strategy".into()); }
        a.push(("None", 0));
        a
    }
    pub fn initialize(&mut self, active: &mut ActiveContext, shared: &mut SharedGlxContext,
                      ext: &GlxExtensions, created_context: u64, gl_version_ok: bool) -> Success {
        if !ext.create_context { self.warnings.push("GLX_ARB_create_context not available".into()); return Success::Failure; }
        let _ = self.context_attributes(ext);
        if self.fbconfig == 0 {
            let _ = x11_gl_get_attributes(self.params.is_stereo_visual, false, true, 64);
            self.fbconfig = 1;
            self.actions.push("glXChooseFBConfig".into());
        }
        self.context = created_context;
        if self.window == 0 { self.window = 1; self.actions.push("glXCreatePbuffer:1x1".into()); }
        if self.context == 0 { return Success::Failure; }
        if shared.context == 0 { shared.context = self.context; }
        shared.count += 1;
        if self.params.vsync != VSyncMode::Unset { self.set_swap_interval(self.params.vsync as i32, ext); }
        self.actions.push("glXSwapBuffers".into());
        if !gl_version_ok { self.warnings.push("OpenGL version below 3.3".into()); }
        active.set(self.id);
        Success::Success
    }
    pub fn activate(&mut self, active: &mut ActiveContext, ok: bool) -> Success {
        if self.display == 0 { return Success::Failure; }
        active.set(self.id);
        if ok { Success::Success } else { Success::Failure }
    }
    pub fn release(&mut self, active: &mut ActiveContext, ok: bool) -> Success {
        if self.display == 0 { return Success::Failure; }
        active.clear();
        if ok { Success::Success } else { Success::Failure }
    }
    pub fn swap_buffer_release(&mut self) -> Success { self.actions.push("glXSwapBuffers".into()); Success::Success }
    pub fn release_native_handles(&mut self) -> Success { self.window = 0; Success::Success }
    pub fn set_swap_interval(&mut self, interval: i32, ext: &GlxExtensions) -> Success {
        if ext.swap_control { self.swap_interval = interval; self.actions.push("glXSwapIntervalEXT".into()); Success::Success }
        else { Success::Failure }
    }
    pub fn get_swap_interval(&self, ext: &GlxExtensions) -> Option<i32> {
        if ext.swap_control { Some(self.swap_interval) } else { None }
    }
    pub fn destroy(&mut self, shared: &mut SharedGlxContext) {
        if self.context == 0 { return; }
        if self.context != shared.context || shared.count == 1 {
            shared.count -= 1;
            if shared.count == 0 { shared.context = 0; }
            self.actions.push("glXDestroyContext".into());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glx_logic() {
        let ext = GlxExtensions { create_context: true, create_context_profile: false,
            create_context_robustness: false, es_profile: false, es2_profile: false, swap_control: true };
        let mut active = ActiveContext::default();
        let mut shared = SharedGlxContext::default();
        let mut c = ContextGlx::new(1, ContextParams::default(), 0, 5, 0, glx_profile::CORE, 4, 5, 0, 0);
        assert_eq!(c.effective_profile_mask(&ext), 0);
        assert_eq!(c.initialize(&mut active, &mut shared, &ext, 42, true), Success::Success);
        assert_eq!(shared.count, 1);
        assert_eq!(c.set_swap_interval(0, &ext), Success::Success);
        assert_eq!(x11_gl_get_attributes(true, true, true, 64).len(), 15);
        c.destroy(&mut shared); assert_eq!(shared.count, 0);
    }
}

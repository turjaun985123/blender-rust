//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextEGL.cc`.
//!
//! EGL context implementation logic.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextEGL.cc";
pub const ORIGINAL_LINES: u32 = 683;
pub const STATUS: &str = "written-partial: EGL/epoxy calls recorded as actions; display fallback, config/context attribute construction, alpha retry and shared teardown modelled";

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

pub const EGL_OPENGL_FLAGS_DEFAULT: i32 = 0;
pub const EGL_RESET_NOTIFICATION_STRATEGY_DEFAULT: i32 = 0;
pub const EGL_PRESENT_OPAQUE_EXT: i32 = 0x31DF;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum EglApi { OpenGl = 0x30A2, OpenGlEs = 0x30A0, OpenVg = 0x30A1 }
impl EglApi {
    pub fn name(self) -> &'static str { match self { EglApi::OpenGl => "OpenGL", EglApi::OpenGlEs => "OpenGL ES", EglApi::OpenVg => "OpenVG" } }
    pub fn index(self) -> usize { match self { EglApi::OpenGl => 0, EglApi::OpenGlEs => 1, EglApi::OpenVg => 2 } }
}
pub fn egl_error_name(code: i32) -> &'static str {
    match code {
        0x3000 => "EGL_SUCCESS", 0x3001 => "EGL_NOT_INITIALIZED", 0x3002 => "EGL_BAD_ACCESS",
        0x3003 => "EGL_BAD_ALLOC", 0x3004 => "EGL_BAD_ATTRIBUTE", 0x3005 => "EGL_BAD_CONTEXT",
        0x3006 => "EGL_BAD_CONFIG", 0x3007 => "EGL_BAD_CURRENT_SURFACE", 0x3008 => "EGL_BAD_DISPLAY",
        0x3009 => "EGL_BAD_SURFACE", 0x300A => "EGL_BAD_MATCH", 0x300B => "EGL_BAD_PARAMETER",
        0x300C => "EGL_BAD_NATIVE_PIXMAP", 0x300D => "EGL_BAD_NATIVE_WINDOW",
        0x300E => "EGL_CONTEXT_LOST", _ => "EGL_UNKNOWN",
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedEglContexts { pub contexts: [u64; 3], pub counts: [i32; 3] }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextEgl {
    pub id: u64, pub params: ContextParams, pub system: u64, pub native_display: u64,
    pub native_window: u64, pub profile_mask: i32, pub major: i32, pub minor: i32,
    pub flags: i32, pub reset_strategy: i32, pub api: EglApi,
    pub context: u64, pub surface: u64, pub display: u64, pub config: u64,
    pub swap_interval: i32, pub surface_from_native_window: bool, pub actions: Vec<String>,
}
impl ContextEgl {
    pub fn new(id: u64, params: ContextParams, system: u64, native_window: u64, native_display: u64,
               profile_mask: i32, major: i32, minor: i32, flags: i32, reset_strategy: i32, api: EglApi) -> Self {
        Self { id, params, system, native_display, native_window, profile_mask, major, minor,
               flags, reset_strategy, api, context: 0, surface: 0, display: 0, config: 0,
               swap_interval: 1, surface_from_native_window: false, actions: Vec::new() }
    }
    pub fn swap_buffer_acquire(&self) -> Success { Success::Success }
    pub fn bind_api(&mut self, egl_version: i32, ok: bool) -> bool {
        if egl_version >= 12 { self.actions.push(format!("eglBindAPI:{}", self.api.name())); ok } else { false }
    }
    /// Config attribute list (names as stand-ins for EGL enums).
    pub fn config_attributes(&self, egl_version: i32) -> Vec<(&'static str, i32)> {
        let mut a = Vec::new();
        if self.api == EglApi::OpenGlEs && egl_version >= 12 {
            match self.major {
                1 => a.push(("RENDERABLE_TYPE", 0x0001)),
                2 => a.push(("RENDERABLE_TYPE", 0x0004)),
                3 => a.push(("RENDERABLE_TYPE", 0x0040)),
                _ => {}
            }
        } else { a.push(("RENDERABLE_TYPE", 0x0008)); }
        a.push(("RED_SIZE", 8)); a.push(("GREEN_SIZE", 8)); a.push(("BLUE_SIZE", 8));
        if self.native_window == 0 { a.push(("SURFACE_TYPE", 0x0001)); }
        if self.params.use_alpha { a.push(("ALPHA_SIZE", 8)); }
        a.push(("NONE", 0x3038));
        a
    }
    /// Context attribute list given KHR_create_context availability.
    pub fn context_attributes(&self, egl_version: i32, has_khr_create_context: bool) -> Vec<(&'static str, i32)> {
        let mut a = Vec::new();
        if egl_version >= 15 || has_khr_create_context {
            if matches!(self.api, EglApi::OpenGl | EglApi::OpenGlEs) {
                if self.major != 0 { a.push(("CONTEXT_MAJOR_VERSION_KHR", self.major)); }
                if self.minor != 0 { a.push(("CONTEXT_MINOR_VERSION_KHR", self.minor)); }
                a.push(("CONTEXT_FLAGS_KHR", self.flags));
            }
            if self.api == EglApi::OpenGl && self.profile_mask != 0 {
                a.push(("CONTEXT_OPENGL_PROFILE_MASK_KHR", self.profile_mask));
            }
            if self.api == EglApi::OpenGl || egl_version >= 15 {
                a.push(("CONTEXT_OPENGL_RESET_NOTIFICATION_STRATEGY_KHR", self.reset_strategy));
            }
        } else if self.api == EglApi::OpenGlEs && self.major != 0 {
            a.push(("CONTEXT_CLIENT_VERSION", self.major));
        }
        a.push(("NONE", 0x3038));
        a
    }
    pub fn initialize(&mut self, active: &mut ActiveContext, shared: &mut SharedEglContexts,
                      display_ok: bool, headless_ok: bool, config_ok: bool, config_ok_without_alpha: bool,
                      created_context: u64, egl_version: i32) -> Success {
        if self.params.is_stereo_visual { self.actions.push("warn:stereo_es_unsupported".into()); }
        self.params.is_stereo_visual = false;
        if !display_ok && !headless_ok { return Success::Failure; }
        if !display_ok { self.actions.push("eglGetPlatformDisplayEXT:SURFACELESS_MESA".into()); }
        self.display = 1;
        if !self.bind_api(egl_version, true) && egl_version >= 12 { return Success::Failure; }
        if !config_ok {
            if !self.params.use_alpha { return Success::Failure; }
            self.params.use_alpha = false;
            if !config_ok_without_alpha { return Success::Failure; }
        }
        self.config = 1;
        self.surface = 1;
        self.surface_from_native_window = self.native_window != 0;
        self.actions.push(if self.surface_from_native_window { "eglCreateWindowSurface".into() } else { "eglCreatePbufferSurface:1x1".into() });
        self.context = created_context;
        if self.context == 0 { return Success::Failure; }
        let i = self.api.index();
        if shared.contexts[i] == 0 { shared.contexts[i] = self.context; }
        shared.counts[i] += 1;
        if self.params.vsync != VSyncMode::Unset { self.set_swap_interval(self.params.vsync as i32, egl_version, true); }
        self.actions.push("eglSwapBuffers".into());
        active.set(self.id);
        Success::Success
    }
    pub fn activate(&mut self, active: &mut ActiveContext, egl_version: i32, ok: bool) -> Success {
        if self.display == 0 { return Success::Failure; }
        active.set(self.id); self.bind_api(egl_version, true);
        if ok { Success::Success } else { Success::Failure }
    }
    pub fn release(&mut self, active: &mut ActiveContext, egl_version: i32, ok: bool) -> Success {
        if self.display == 0 { return Success::Failure; }
        active.clear(); self.bind_api(egl_version, true);
        if ok { Success::Success } else { Success::Failure }
    }
    pub fn swap_buffer_release(&mut self, ok: bool) -> Success {
        self.actions.push("eglSwapBuffers".into());
        if ok { Success::Success } else { Success::Failure }
    }
    pub fn set_swap_interval(&mut self, interval: i32, egl_version: i32, ok: bool) -> Success {
        if egl_version >= 11 && ok { self.swap_interval = interval; Success::Success } else { Success::Failure }
    }
    pub fn get_swap_interval(&self) -> (Success, i32) { (Success::Success, self.swap_interval) }
    pub fn release_native_handles(&mut self) -> Success { self.surface = 0; Success::Success }
    pub fn destroy(&mut self, shared: &mut SharedEglContexts) {
        if self.display == 0 { return; }
        if self.context != 0 {
            self.actions.push("eglMakeCurrent:none".into());
            let i = self.api.index();
            if self.context != shared.contexts[i] || shared.counts[i] == 1 {
                shared.counts[i] -= 1;
                if shared.counts[i] == 0 { shared.contexts[i] = 0; }
                self.actions.push("eglDestroyContext".into());
            }
        }
        if self.surface != 0 { self.actions.push("eglDestroySurface".into()); self.surface = 0; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn egl_logic() {
        assert_eq!(egl_error_name(0x300E), "EGL_CONTEXT_LOST");
        let mut active = ActiveContext::default();
        let mut shared = SharedEglContexts::default();
        let mut p = ContextParams::default(); p.use_alpha = true; p.is_stereo_visual = true;
        let mut c = ContextEgl::new(1, p, 0, 0, 0, 1, 3, 3, 0, 0, EglApi::OpenGl);
        assert!(c.config_attributes(15).iter().any(|(n, _)| *n == "SURFACE_TYPE"));
        assert_eq!(c.initialize(&mut active, &mut shared, true, false, false, true, 42, 15), Success::Success);
        assert!(!c.params.use_alpha && !c.params.is_stereo_visual);
        assert_eq!(shared.counts[0], 1);
        assert_eq!(c.set_swap_interval(0, 10, true), Success::Failure);
        assert_eq!(c.set_swap_interval(0, 11, true), Success::Success);
        c.destroy(&mut shared); assert_eq!(shared.counts[0], 0);
    }
}

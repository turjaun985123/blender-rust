//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextD3D.cc`.
//!
//! D3D11 device setup and shared OpenGL resource lifecycle.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextD3D.cc";
pub const ORIGINAL_LINES: u32 = 406;
pub const STATUS: &str = "written-partial: actual D3D11/WGL_NV_DX_interop calls recorded as actions; device creation, shared-resource register/blit logic modelled";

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct D3dLib { pub lib_loaded: bool, pub create_device_fn_loaded: bool }
impl D3dLib {
    pub fn setup(&mut self, load_lib_ok: bool, get_proc_ok: bool, actions: &mut Vec<String>) -> Success {
        if !self.lib_loaded {
            actions.push("LoadLibraryA:d3d11.dll".into());
            if !load_lib_ok { return Success::Failure; }
            self.lib_loaded = true;
        }
        if !self.create_device_fn_loaded {
            actions.push("GetProcAddress:D3D11CreateDevice".into());
            if !get_proc_ok { return Success::Failure; }
            self.create_device_fn_loaded = true;
        }
        Success::Success
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedRenderTarget { Renderbuf, Tex2d }
/// GHOST_SharedOpenGLResource state machine (WGL_NV_DX_interop stand-in).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedOpenGlResource {
    pub width: u32, pub height: u32, pub format: u32, pub has_render_target: bool,
    pub has_render_target_tex: bool, pub is_initialized: bool, pub use_gl_texture2d: bool,
    pub registered: bool, pub actions: Vec<String>,
}
impl SharedOpenGlResource {
    pub fn new(width: u32, height: u32, format: u32, has_render_target: bool, texture_created: bool) -> Self {
        // Without a supplied render target a texture (sample/array/mips = 1,
        // SHADER_RESOURCE|RENDER_TARGET) and RTV are created first.
        let ok = has_render_target || texture_created;
        Self { width, height, format, has_render_target: ok, has_render_target_tex: ok,
               is_initialized: false, use_gl_texture2d: false, registered: false, actions: Vec::new() }
    }
    fn reregister(&mut self, target: SharedRenderTarget, register_ok: bool) -> bool {
        if self.registered { self.actions.push("wglDXUnregisterObjectNV".into()); self.registered = false; }
        if !self.has_render_target_tex { return false; }
        if target == SharedRenderTarget::Tex2d { self.actions.push("glTexImage2D:RGBA8".into()); }
        self.actions.push("wglDXRegisterObjectNV:READ_WRITE".into());
        self.registered = register_ok;
        register_ok
    }
    pub fn initialize(&mut self, open_device_ok: bool, renderbuf_register_ok: bool, tex2d_register_ok: bool) -> Success {
        self.actions.push("wglDXOpenDeviceNV".into());
        if !open_device_ok { return Success::Failure; }
        self.actions.push("glGenRenderbuffers".into());
        if !self.reregister(SharedRenderTarget::Renderbuf, renderbuf_register_ok) {
            self.actions.push("glDeleteRenderbuffers".into());
            self.use_gl_texture2d = true;
            self.actions.push("glGenTextures".into());
            self.reregister(SharedRenderTarget::Tex2d, tex2d_register_ok);
        }
        self.actions.push("glGenFramebuffers".into());
        self.actions.push(if self.use_gl_texture2d { "glFramebufferTexture2D".into() } else { "glFramebufferRenderbuffer".into() });
        self.is_initialized = true;
        Success::Success
    }
    pub fn ensure_updated(&mut self, width: u32, height: u32, register_ok: bool) {
        if !self.is_initialized { self.initialize(true, register_ok, register_ok); }
        if self.width != width || self.height != height {
            self.width = width; self.height = height;
            let target = if self.use_gl_texture2d { SharedRenderTarget::Tex2d } else { SharedRenderTarget::Renderbuf };
            self.reregister(target, register_ok);
        }
    }
    pub fn blit(&mut self, width: u32, height: u32, framebuffer_complete: bool) -> Success {
        if !self.has_render_target || !self.has_render_target_tex { return Success::Failure; }
        self.ensure_updated(width, height, true);
        self.actions.push("OMSetRenderTargets".into());
        self.actions.push("wglDXLockObjectsNV".into());
        if !framebuffer_complete { return Success::Failure; }
        self.actions.push(format!("glBlitFramebuffer:{width}x{height}:COLOR:NEAREST"));
        self.actions.push("wglDXUnlockObjectsNV".into());
        Success::Success
    }
    pub fn destroy(&mut self) {
        if self.is_initialized {
            self.actions.push("glDeleteFramebuffers".into());
            if self.use_gl_texture2d { self.actions.push("glDeleteTextures".into()); }
            self.is_initialized = false;
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextD3d {
    pub id: u64, pub params: ContextParams, pub hwnd: u64, pub device: u64, pub device_ctx: u64,
    pub lib: D3dLib, pub actions: Vec<String>,
}
impl ContextD3d {
    pub fn new(id: u64, params: ContextParams, hwnd: u64) -> Self {
        Self { id, params, hwnd, device: 0, device_ctx: 0, lib: D3dLib::default(), actions: Vec::new() }
    }
    pub fn swap_buffer_acquire(&self) -> Success { Success::Success }
    pub fn swap_buffer_release(&self) -> Success { Success::Success }
    pub fn activate(&self, active: &mut ActiveContext) -> Success { active.set(self.id); Success::Failure }
    pub fn release(&self, active: &mut ActiveContext) -> Success { active.clear(); Success::Failure }
    pub fn update(&self) -> Success { Success::Failure }
    pub fn set_swap_interval(&self, _interval: i32) -> Success { Success::Failure }
    pub fn get_swap_interval(&self) -> Option<i32> { None }
    pub fn default_framebuffer(&self) -> u32 { 0 }
    pub fn is_upside_down(&self) -> bool { true }
    pub fn initialize(&mut self, active: &mut ActiveContext, load_lib_ok: bool, get_proc_ok: bool, device: u64, device_ctx: u64) -> Success {
        if self.lib.setup(load_lib_ok, get_proc_ok, &mut self.actions) == Success::Failure { return Success::Failure; }
        self.actions.push("D3D11CreateDevice:HARDWARE:SDK_VERSION".into());
        self.device = device; self.device_ctx = device_ctx;
        active.set(self.id);
        Success::Success
    }
    pub fn release_native_handles(&self) -> Success { Success::Failure }
    pub fn create_shared_resource(&self, width: u32, height: u32, format: u32, has_render_target: bool) -> SharedOpenGlResource {
        SharedOpenGlResource::new(width, height, format, has_render_target, true)
    }
    pub fn dispose_shared_resource(&self, resource: &mut SharedOpenGlResource) { resource.destroy(); }
    pub fn blit_from_opengl(&self, resource: &mut SharedOpenGlResource, width: u32, height: u32) -> Success {
        resource.blit(width, height, true)
    }
    pub fn shared_texture2d(&self, resource: &SharedOpenGlResource) -> u64 {
        if resource.has_render_target_tex { 1 } else { 0 }
    }
    pub fn destroy(&mut self) {
        self.actions.push("device.Release".into());
        self.actions.push("device_ctx.ClearState".into());
        self.actions.push("device_ctx.Release".into());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn d3d_and_shared() {
        let mut active = ActiveContext::default();
        let mut c = ContextD3d::new(1, ContextParams::default(), 9);
        assert!(c.is_upside_down());
        assert_eq!(c.initialize(&mut active, false, true, 1, 1), Success::Failure);
        assert_eq!(c.initialize(&mut active, true, true, 1, 1), Success::Success);
        assert_eq!(c.activate(&mut active), Success::Failure);
        let mut r = c.create_shared_resource(64, 64, 28, false);
        assert_eq!(r.initialize(true, false, true), Success::Success);
        assert!(r.use_gl_texture2d);
        assert_eq!(c.blit_from_opengl(&mut r, 128, 64), Success::Success);
        assert_eq!((r.width, r.height), (128, 64));
    }
}

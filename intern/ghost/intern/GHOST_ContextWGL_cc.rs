//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextWGL.cc`.
//!
//! WGL context implementation logic.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextWGL.cc";
pub const ORIGINAL_LINES: u32 = 737;
pub const STATUS: &str = "written-partial: Win32/WGL/epoxy calls and dummy-context window cloning recorded as actions; pixel-format weighting/choice, attribute lists and shared teardown modelled";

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

pub const WGL_RESET_NOTIFICATION_STRATEGY_DEFAULT: i32 = 0;
pub const MAX_PIXEL_FORMATS: usize = 256;
pub mod pfd_flags { pub const DOUBLEBUFFER: u32 = 1; pub const SUPPORT_OPENGL: u32 = 0x20; pub const DRAW_TO_WINDOW: u32 = 0x4; pub const GENERIC_FORMAT: u32 = 0x40; pub const STEREO: u32 = 2; }
pub mod wgl_profile { pub const CORE: i32 = 1; pub const COMPATIBILITY: i32 = 2; }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelFormatDescriptor { pub flags: u32, pub pixel_type_rgba: bool, pub color_bits: u8, pub alpha_bits: u8 }
/// weight_pixel_format: 0 = unusable.
pub fn weight_pixel_format(pfd: &PixelFormatDescriptor, preferred: &PixelFormatDescriptor) -> i32 {
    if pfd.flags & pfd_flags::SUPPORT_OPENGL == 0 || pfd.flags & pfd_flags::DRAW_TO_WINDOW == 0
        || pfd.flags & pfd_flags::DOUBLEBUFFER == 0 || !pfd.pixel_type_rgba
        || pfd.color_bits > 32 || pfd.flags & pfd_flags::GENERIC_FORMAT != 0 {
        return 0;
    }
    let mut weight = 1 + pfd.color_bits as i32 - 8;
    if preferred.alpha_bits > 0 && pfd.alpha_bits > 0 { weight += 1; }
    weight
}
/// choose_pixel_format_legacy over enumerated formats (1-based ids).
pub fn choose_pixel_format_legacy(formats: &[PixelFormatDescriptor], preferred: &PixelFormatDescriptor, last_resort: i32) -> i32 {
    let (mut best, mut weight) = (0i32, 0i32);
    let (mut stereo_best, mut stereo_weight) = (0i32, 0i32);
    for (i, pfd) in formats.iter().enumerate() {
        let id = i as i32 + 1;
        let w = weight_pixel_format(pfd, preferred);
        if w > weight { weight = w; best = id; }
        if w > stereo_weight && preferred.flags & pfd.flags & pfd_flags::STEREO != 0 {
            stereo_weight = w; stereo_best = id;
        }
    }
    if stereo_best != 0 { best = stereo_best; }
    if best == 0 { best = last_resort; }
    best
}
pub fn make_attrib_list(stereo_visual: bool, need_alpha: bool) -> Vec<(&'static str, i32)> {
    let mut a = vec![("SUPPORT_OPENGL_ARB", 1), ("DRAW_TO_WINDOW_ARB", 1),
        ("DOUBLE_BUFFER_ARB", 1), ("ACCELERATION_ARB", 0x2027)];
    if stereo_visual { a.push(("STEREO_ARB", 1)); }
    a.push(("PIXEL_TYPE_ARB", 0x202B));
    a.push(("COLOR_BITS_ARB", 24));
    if need_alpha { a.push(("ALPHA_BITS_ARB", 8)); }
    a.push(("0", 0));
    a
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WglExtensions { pub pixel_format: bool, pub create_context: bool, pub create_context_profile: bool, pub create_context_robustness: bool, pub swap_control: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedWglContext { pub context: u64, pub count: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OffscreenWindowHandle { pub hwnd: u64, pub hdc: u64, pub used: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextWgl {
    pub id: u64, pub params: ContextParams, pub alpha_background: bool, pub hwnd: u64, pub hdc: u64,
    pub profile_mask: i32, pub major: i32, pub minor: i32, pub flags: i32, pub reset_strategy: i32,
    pub context: u64, pub swap_interval: i32, pub warnings: Vec<String>, pub actions: Vec<String>,
}
impl ContextWgl {
    pub fn new(id: u64, params: ContextParams, alpha_background: bool, hwnd: u64, hdc: u64,
               profile_mask: i32, major: i32, minor: i32, flags: i32, reset_strategy: i32,
               offscreen_pool: &mut Vec<OffscreenWindowHandle>) -> Self {
        let (mut hwnd, mut hdc) = (hwnd, hdc);
        if hwnd == 0 {
            let slot = match offscreen_pool.iter_mut().find(|h| !h.used) {
                Some(h) => h,
                None => { offscreen_pool.push(OffscreenWindowHandle { hwnd: 1, hdc: 1, used: false }); offscreen_pool.last_mut().unwrap() }
            };
            slot.used = true; hwnd = slot.hwnd; hdc = slot.hdc;
        }
        Self { id, params, alpha_background, hwnd, hdc, profile_mask, major, minor, flags,
               reset_strategy, context: 0, swap_interval: 1, warnings: Vec::new(), actions: Vec::new() }
    }
    pub fn swap_buffer_acquire(&self) -> Success { Success::Success }
    pub fn choose_pixel_format_arb_1(&self, stereo: bool, need_alpha: bool, formats: &[i32], alpha_bits: i32) -> i32 {
        let _ = make_attrib_list(stereo, need_alpha);
        let chosen = formats.first().copied().unwrap_or(0);
        if chosen != 0 && need_alpha && alpha_bits == 0 {
            // warning only; format still returned
        }
        chosen
    }
    pub fn choose_pixel_format_arb(&mut self, stereo: bool, need_alpha: bool, stereo_formats: &[i32], plain_formats: &[i32]) -> i32 {
        let mut chosen = self.choose_pixel_format_arb_1(stereo, need_alpha, stereo_formats, 8);
        if chosen == 0 && stereo {
            self.warnings.push("unable to find a stereo pixel format".into());
            chosen = self.choose_pixel_format_arb_1(false, need_alpha, plain_formats, 8);
            self.params.is_stereo_visual = false;
        }
        chosen
    }
    pub fn context_attributes(&mut self, ext: &WglExtensions) -> Vec<(&'static str, i32)> {
        let core = self.profile_mask & wgl_profile::CORE;
        let compat = self.profile_mask & wgl_profile::COMPATIBILITY;
        if !ext.create_context_profile && core != 0 { self.warnings.push("core profile not available".into()); }
        if !ext.create_context_profile && compat != 0 { self.warnings.push("compatibility profile not available".into()); }
        let mut mask = 0;
        if ext.create_context_profile && core != 0 { mask |= core; }
        if ext.create_context_profile && compat != 0 { mask |= compat; }
        if mask != self.profile_mask { self.warnings.push("ignoring untested profile mask bits".into()); }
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
        a.push(("0", 0));
        a
    }
    pub fn initialize(&mut self, active: &mut ActiveContext, shared: &mut SharedWglContext,
                      ext: &WglExtensions, pixel_format: i32, created_context: u64) -> Success {
        self.actions.push("dummy_context:clone_window+legacy_format".into());
        if pixel_format == 0 { return Success::Failure; }
        self.actions.push("SetPixelFormat".into());
        if ext.create_context { let _ = self.context_attributes(ext); }
        self.context = created_context;
        if self.context == 0 { return Success::Failure; }
        shared.count += 1;
        if shared.context == 0 { shared.context = self.context; }
        if self.params.vsync != VSyncMode::Unset { self.set_swap_interval(self.params.vsync as i32, ext, true); }
        self.actions.push("SwapBuffers".into());
        active.set(self.id);
        Success::Success
    }
    pub fn activate(&mut self, active: &mut ActiveContext, ok: bool) -> Success {
        if ok { active.set(self.id); Success::Success } else { Success::Failure }
    }
    pub fn release(&mut self, active: &mut ActiveContext, ok: bool) -> Success {
        // Always passes the device context (nullptr, nullptr errors).
        self.actions.push("wglMakeCurrent:hdc,null".into());
        if ok { active.clear(); Success::Success } else { Success::Failure }
    }
    pub fn swap_buffer_release(&mut self, ok: bool) -> Success {
        self.actions.push("SwapBuffers".into());
        if ok { Success::Success } else { Success::Failure }
    }
    pub fn set_swap_interval(&mut self, interval: i32, ext: &WglExtensions, ok: bool) -> Success {
        if ext.swap_control && ok { self.swap_interval = interval; Success::Success } else { Success::Failure }
    }
    pub fn get_swap_interval(&self, ext: &WglExtensions) -> Option<i32> {
        if ext.swap_control { Some(self.swap_interval) } else { None }
    }
    pub fn release_native_handles(&mut self, shared: &SharedWglContext) -> Success {
        if self.context != shared.context || shared.count == 1 { Success::Success } else { Success::Failure }
    }
    pub fn destroy(&mut self, shared: &mut SharedWglContext, offscreen_pool: &mut Vec<OffscreenWindowHandle>) {
        if self.context != 0 && (self.context != shared.context || shared.count == 1) {
            shared.count -= 1;
            if shared.count == 0 { shared.context = 0; }
            self.actions.push("wglDeleteContext".into());
        }
        for h in offscreen_pool.iter_mut() { if h.hwnd == self.hwnd { h.used = false; } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wgl_logic() {
        let good = PixelFormatDescriptor { flags: pfd_flags::SUPPORT_OPENGL | pfd_flags::DRAW_TO_WINDOW | pfd_flags::DOUBLEBUFFER,
            pixel_type_rgba: true, color_bits: 24, alpha_bits: 8 };
        let preferred = PixelFormatDescriptor { flags: pfd_flags::STEREO, alpha_bits: 8, ..Default::default() };
        assert_eq!(weight_pixel_format(&good, &preferred), 18);
        let mut stereo = good; stereo.flags |= pfd_flags::STEREO; stereo.color_bits = 16;
        assert_eq!(choose_pixel_format_legacy(&[good, stereo], &preferred, 9), 2);
        assert_eq!(choose_pixel_format_legacy(&[], &preferred, 9), 9);
        assert!(make_attrib_list(true, true).iter().any(|(n, v)| *n == "COLOR_BITS_ARB" && *v == 24));
        let mut pool = Vec::new();
        let mut c = ContextWgl::new(1, ContextParams::default(), false, 0, 0, 1, 4, 5, 0, 0, &mut pool);
        assert_eq!(pool.len(), 1); assert!(pool[0].used);
        let ext = WglExtensions { pixel_format: true, create_context: true, create_context_profile: true,
            create_context_robustness: true, swap_control: true };
        let mut active = ActiveContext::default();
        let mut shared = SharedWglContext::default();
        assert_eq!(c.initialize(&mut active, &mut shared, &ext, 3, 42), Success::Success);
        c.destroy(&mut shared, &mut pool);
        assert_eq!(shared.count, 0); assert!(!pool[0].used);
    }
}

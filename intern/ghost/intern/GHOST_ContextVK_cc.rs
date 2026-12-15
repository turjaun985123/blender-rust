//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextVK.cc`.
//!
//! Vulkan context: extension management and swapchain selection/lifecycle logic.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextVK.cc";
pub const ORIGINAL_LINES: u32 = 2086;
pub const STATUS: &str = "written-partial: instance/device enumeration, feature-struct chains, VMA and volk calls recorded/modelled only at selection level; present-mode, surface-format, extent, image-count, composite-alpha, extension and swapchain acquire/release logic modelled";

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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtensionsVk { pub supported: Vec<String>, pub enabled: Vec<String> }
impl ExtensionsVk {
    pub fn is_supported(&self, name: &str) -> bool { self.supported.iter().any(|n| n == name) }
    pub fn is_supported_all(&self, names: &[&str]) -> bool { names.iter().all(|n| self.is_supported(n)) }
    pub fn enable(&mut self, name: &str, optional: bool) -> bool {
        if self.is_supported(name) {
            if !self.is_enabled(name) { self.enabled.push(name.to_string()); }
            true
        } else { let _ = optional; false }
    }
    pub fn enable_all(&mut self, names: &[&str], optional: bool) -> bool {
        let mut failure = false;
        for n in names { failure |= !self.enable(n, optional); }
        !failure
    }
    pub fn disable(&mut self, name: &str) -> bool {
        match self.enabled.iter().position(|n| n == name) {
            Some(i) => { self.enabled.remove(i); true } None => false }
    }
    pub fn is_enabled(&self, name: &str) -> bool { self.enabled.iter().any(|n| n == name) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PresentMode { Immediate = 0, Mailbox = 1, Fifo = 2, FifoRelaxed = 3 }
pub fn present_mode_name(mode: PresentMode) -> &'static str {
    match mode { PresentMode::Fifo => "VK_PRESENT_MODE_FIFO_KHR", PresentMode::Mailbox => "VK_PRESENT_MODE_MAILBOX_KHR",
        PresentMode::Immediate => "VK_PRESENT_MODE_IMMEDIATE_KHR", PresentMode::FifoRelaxed => "VK_PRESENT_MODE_FIFO_RELAXED_KHR" }
}
/// selectPresentMode: vsync-off prefers IMMEDIATE, else MAILBOX, else FIFO.
pub fn select_present_mode(vsync: VSyncMode, available: &[PresentMode]) -> PresentMode {
    if vsync == VSyncMode::Off && available.contains(&PresentMode::Immediate) { return PresentMode::Immediate; }
    if available.contains(&PresentMode::Mailbox) { return PresentMode::Mailbox; }
    PresentMode::Fifo
}
pub mod vk_format { pub const R8G8B8A8_UNORM: u32 = 37; pub const B8G8R8A8_UNORM: u32 = 44; pub const R16G16B16A16_SFLOAT: u32 = 97; }
pub mod vk_color_space { pub const SRGB_NONLINEAR: u32 = 0; pub const EXTENDED_SRGB_LINEAR: u32 = 1000104002; pub const PASS_THROUGH: u32 = 1000217000; }
pub fn format_name(format: u32) -> &'static str {
    match format { vk_format::R8G8B8A8_UNORM => "VK_FORMAT_R8G8B8A8_UNORM",
        vk_format::B8G8R8A8_UNORM => "VK_FORMAT_B8G8R8A8_UNORM",
        vk_format::R16G16B16A16_SFLOAT => "VK_FORMAT_R16G16B16A16_SFLOAT", _ => "VK_FORMAT_UNDEFINED" }
}
/// selectSurfaceFormat preference order; HDR format skipped unless wanted.
/// `hdr_color_space` is EXTENDED_SRGB_LINEAR on Win32/Apple, PASS_THROUGH else.
pub fn select_surface_format(available: &[(u32, u32)], use_hdr: bool, hdr_color_space: u32) -> Option<(u32, u32)> {
    let order = [(vk_format::R16G16B16A16_SFLOAT, hdr_color_space),
                 (vk_format::R8G8B8A8_UNORM, vk_color_space::SRGB_NONLINEAR),
                 (vk_format::B8G8R8A8_UNORM, vk_color_space::SRGB_NONLINEAR)];
    for config in order {
        if !use_hdr && config.0 == vk_format::R16G16B16A16_SFLOAT { continue; }
        if available.contains(&config) { return Some(config); }
    }
    None
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurfaceCapabilities {
    pub min_image_count: u32, pub max_image_count: u32, pub current_extent: [u32; 2],
    pub min_extent: [u32; 2], pub max_extent: [u32; 2], pub supported_usage: u32,
    pub supported_composite_alpha: u32,
}
/// Image count: MAILBOX triple-buffers, others double; clamped to caps
/// (max 0 = unlimited).
pub fn requested_image_count(mode: PresentMode, caps: &SurfaceCapabilities) -> u32 {
    let mut n = if mode == PresentMode::Mailbox { 3 } else { 2 };
    if caps.min_image_count != 0 && n < caps.min_image_count { n = caps.min_image_count; }
    if caps.max_image_count != 0 && n > caps.max_image_count { n = caps.max_image_count; }
    n
}
/// Extent resolution: UINT32_MAX means the WM decides; Wayland size or
/// 1280x720 fallback, then clamped up to the minimum (and scaled min).
pub fn resolve_extent(caps: &SurfaceCapabilities, wayland_size: Option<[i32; 2]>, min_scaled: Option<[u32; 2]>) -> [u32; 2] {
    let mut extent = caps.current_extent;
    if extent[0] == u32::MAX {
        let (mut w, mut h) = (0i32, 0i32);
        if let Some(size) = wayland_size { w = size[0]; h = size[1]; }
        if w == 0 || h == 0 { w = 1280; h = 720; }
        extent = [w as u32, h as u32];
        if caps.min_extent[0] > extent[0] { extent[0] = caps.min_extent[0]; }
        if caps.min_extent[1] > extent[1] { extent[1] = caps.min_extent[1]; }
    }
    if let Some(min_scaled) = min_scaled {
        if min_scaled[0] > extent[0] { extent[0] = min_scaled[0]; }
        if min_scaled[1] > extent[1] { extent[1] = min_scaled[1]; }
    }
    extent
}
pub mod composite_alpha { pub const OPAQUE: u32 = 1; pub const PRE_MULTIPLIED: u32 = 2; pub const POST_MULTIPLIED: u32 = 4; pub const INHERIT: u32 = 8; }
/// Composite-alpha choice; returns (mode, use_alpha_after).
pub fn select_composite_alpha(use_alpha: bool, supported: u32) -> (u32, bool) {
    if use_alpha && supported & composite_alpha::PRE_MULTIPLIED != 0 {
        return (composite_alpha::PRE_MULTIPLIED, true);
    }
    for mode in [composite_alpha::OPAQUE, composite_alpha::INHERIT,
                 composite_alpha::PRE_MULTIPLIED, composite_alpha::POST_MULTIPLIED] {
        if supported & mode != 0 { return (mode, false); }
    }
    (composite_alpha::OPAQUE, false)
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SwapchainState {
    pub swapchain: u64, pub image_count: u64, pub frame_count: usize, pub render_frame: u64,
    pub acquired: Option<u32>, pub extent: [u32; 2], pub extent_min: [u32; 2],
    pub use_hdr: bool, pub discard_swapchains: Vec<u64>, pub actions: Vec<String>,
}
impl SwapchainState {
    pub fn new() -> Self { Self { frame_count: 2, ..Default::default() } }
    /// recreateSwapchain core: zero extent discards and fails; old
    /// swapchain is retired to the discard pile; frame data grows to
    /// the actual image count.
    pub fn recreate(&mut self, extent: [u32; 2], actual_image_count: u32, use_hdr: bool) -> Success {
        self.extent = extent;
        if extent[0] == 0 || extent[1] == 0 {
            if self.swapchain != 0 { self.discard_swapchains.push(self.swapchain); self.swapchain = 0; }
            return Success::Failure;
        }
        let old = self.swapchain;
        self.actions.push(if old == 0 { "present_scaling:STRETCH".into() } else { "present_scaling:ONE_TO_ONE".into() });
        self.actions.push("vkCreateSwapchainKHR:TRANSFER_DST|clipped|exclusive".into());
        self.swapchain = old + 1;
        if actual_image_count as usize > self.frame_count { self.frame_count = actual_image_count as usize; }
        self.image_count = actual_image_count as u64;
        self.use_hdr = use_hdr;
        if old != 0 { self.discard_swapchains.push(old); }
        Success::Success
    }
    pub fn acquire(&mut self, image_index: u32, extent_changed: bool, hdr_toggled: bool) -> Success {
        if self.acquired.is_some() { return Success::Failure; }
        self.render_frame = (self.render_frame + 1) % self.frame_count.max(1) as u64;
        self.actions.push("vkWaitForFences:submission".into());
        if extent_changed || hdr_toggled { self.actions.push("recreate_swapchain".into()); }
        if self.extent[0] == 0 || self.extent[1] == 0 { return Success::Failure; }
        self.acquired = Some(image_index);
        self.actions.push("swap_buffer_acquired_callback".into());
        Success::Success
    }
    pub fn release(&mut self, present_ok: bool, out_of_date: bool) -> Success {
        if self.acquired.is_none() { return Success::Failure; }
        self.actions.push("swap_buffer_draw_callback".into());
        self.actions.push("vkQueuePresentKHR".into());
        self.acquired = None;
        if out_of_date { self.actions.push("recreate_swapchain".into()); }
        if present_ok { Success::Success } else { Success::Failure }
    }
    pub fn destroy(&mut self) {
        if self.swapchain != 0 { self.actions.push("vkDestroySwapchainKHR".into()); self.swapchain = 0; }
        self.image_count = 0;
    }
}
pub fn supports_wayland_color_management(supported: bool) -> Success {
    if supported { Success::Success } else { Success::Failure }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_logic() {
        assert_eq!(select_present_mode(VSyncMode::Off, &[PresentMode::Mailbox, PresentMode::Immediate]), PresentMode::Immediate);
        assert_eq!(select_present_mode(VSyncMode::On, &[PresentMode::Mailbox, PresentMode::Immediate]), PresentMode::Mailbox);
        assert_eq!(select_present_mode(VSyncMode::Unset, &[PresentMode::Fifo]), PresentMode::Fifo);
        let formats = [(vk_format::B8G8R8A8_UNORM, 0), (vk_format::R16G16B16A16_SFLOAT, vk_color_space::PASS_THROUGH)];
        assert_eq!(select_surface_format(&formats, false, vk_color_space::PASS_THROUGH), Some((vk_format::B8G8R8A8_UNORM, 0)));
        assert_eq!(select_surface_format(&formats, true, vk_color_space::PASS_THROUGH).unwrap().0, vk_format::R16G16B16A16_SFLOAT);
        let caps = SurfaceCapabilities { min_image_count: 4, max_image_count: 0,
            current_extent: [u32::MAX, u32::MAX], min_extent: [2000, 100], max_extent: [0, 0],
            supported_usage: 0, supported_composite_alpha: composite_alpha::OPAQUE };
        assert_eq!(requested_image_count(PresentMode::Mailbox, &caps), 4);
        assert_eq!(resolve_extent(&caps, None, None), [2000, 720]);
        assert_eq!(select_composite_alpha(true, composite_alpha::OPAQUE), (composite_alpha::OPAQUE, false));
        let mut ext = ExtensionsVk { supported: vec!["VK_KHR_swapchain".into()], enabled: Vec::new() };
        assert!(ext.enable("VK_KHR_swapchain", false) && ext.is_enabled("VK_KHR_swapchain"));
        assert!(!ext.enable("VK_EXT_nope", true));
        assert!(ext.disable("VK_KHR_swapchain"));
        let mut sw = SwapchainState::new();
        assert_eq!(sw.recreate([0, 600], 3, false), Success::Failure);
        assert_eq!(sw.recreate([800, 600], 3, false), Success::Success);
        assert_eq!(sw.frame_count, 3);
        assert_eq!(sw.acquire(1, false, false), Success::Success);
        assert_eq!(sw.acquire(2, false, false), Success::Failure);
        assert_eq!(sw.release(true, false), Success::Success);
    }
}

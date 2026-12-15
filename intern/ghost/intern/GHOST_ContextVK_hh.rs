//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextVK.hh`.
//!
//! Vulkan context declaration: platform, frames, swapchain images, discard piles, fence piles.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextVK.hh";
pub const ORIGINAL_LINES: u32 = 315;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VulkanPlatformType { Headless = 0, X11 = 1, Wayland = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContextVkWindowInfo { pub size: [i32; 2] }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrameDiscard { pub swapchains: Vec<u64>, pub semaphores: Vec<u64> }
impl FrameDiscard {
    pub fn destroy(&mut self, actions: &mut Vec<String>) {
        for s in self.swapchains.drain(..) { actions.push(format!("vkDestroySwapchainKHR:{s}")); }
        for s in self.semaphores.drain(..) { actions.push(format!("vkDestroySemaphore:{s}")); }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwapchainImage { pub vk_image: u64, pub present_semaphore: u64 }
impl SwapchainImage {
    pub fn destroy(&mut self, actions: &mut Vec<String>) {
        if self.present_semaphore != 0 { actions.push("vkDestroySemaphore:present".into()); self.present_semaphore = 0; }
        self.vk_image = 0;
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame { pub submission_fence: u64, pub acquire_semaphore: u64, pub discard_pile: FrameDiscard }
impl Frame {
    pub fn destroy(&mut self, actions: &mut Vec<String>) {
        self.discard_pile.destroy(actions);
        if self.acquire_semaphore != 0 { actions.push("vkDestroySemaphore:acquire".into()); self.acquire_semaphore = 0; }
        if self.submission_fence != 0 { actions.push("vkDestroyFence:submission".into()); self.submission_fence = 0; }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuDevicePref { pub index: i32, pub vendor_id: u32, pub device_id: u32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdrInfo { pub hdr_enabled: bool, pub wide_gamut_enabled: bool, pub sdr_white_level: f32 }
#[derive(Clone, Debug, PartialEq)]
pub struct ContextVk {
    pub id: u64, pub params: ContextParams, pub platform: VulkanPlatformType,
    pub window: u64, pub display: u64, pub major: i32, pub minor: i32,
    pub preferred_device: GpuDevicePref, pub hdr_info: Option<HdrInfo>,
    pub surface: u64, pub swapchain: u64, pub swapchain_images: Vec<SwapchainImage>,
    pub frame_data: Vec<Frame>, pub render_frame: u64, pub image_count: u64,
    pub render_extent: [u32; 2], pub render_extent_min: [u32; 2],
    pub surface_format: (u32, u32), pub use_hdr_swapchain: bool,
    pub supported_swapchain_usage: u32, pub acquired_image_index: Option<u32>,
    pub has_draw_callback: bool, pub has_acquired_callback: bool,
    pub has_openxr_callbacks: bool, pub fence_pile: Vec<u64>,
    pub present_fences: Vec<(u64, Vec<u64>)>, pub actions: Vec<String>,
}
impl ContextVk {
    pub fn new(id: u64, params: ContextParams, platform: VulkanPlatformType, window: u64, display: u64,
               major: i32, minor: i32, preferred_device: GpuDevicePref, hdr_info: Option<HdrInfo>) -> Self {
        Self { id, params, platform, window, display, major, minor, preferred_device, hdr_info,
            surface: 0, swapchain: 0, swapchain_images: Vec::new(),
            frame_data: vec![Frame::default(), Frame::default()], render_frame: 0, image_count: 0,
            render_extent: [0, 0], render_extent_min: [0, 0], surface_format: (0, 0),
            use_hdr_swapchain: false, supported_swapchain_usage: 0, acquired_image_index: None,
            has_draw_callback: false, has_acquired_callback: false, has_openxr_callbacks: false,
            fence_pile: Vec::new(), present_fences: Vec::new(), actions: Vec::new() }
    }
    pub fn is_upside_down(&self) -> bool { true }
    pub fn set_swap_interval(&self, _interval: i32) -> Success { Success::Failure }
    pub fn get_swap_interval(&self) -> Option<i32> { None }
    pub fn activate(&self, active: &mut ActiveContext) -> Success { active.set(self.id); Success::Success }
    pub fn release(&self, active: &mut ActiveContext) -> Success { active.clear(); Success::Success }
    pub fn platform_surface_extensions(&self) -> Vec<&'static str> {
        match self.platform {
            VulkanPlatformType::Headless => Vec::new(),
            VulkanPlatformType::X11 => vec!["VK_KHR_xlib_surface"],
            VulkanPlatformType::Wayland => vec!["VK_KHR_wayland_surface"],
        }
    }
    pub fn wants_hdr_swapchain(&self, colorspace_ext: bool) -> bool {
        self.hdr_info.map(|h| (h.wide_gamut_enabled || h.hdr_enabled) && colorspace_ext).unwrap_or(false)
    }
    pub fn sdr_scale(&self) -> f32 { self.hdr_info.map(|h| h.sdr_white_level).unwrap_or(1.0) }
    pub fn get_fence(&mut self, created: u64) -> u64 {
        match self.fence_pile.pop() { Some(f) => f, None => { self.actions.push("vkCreateFence".into()); created } }
    }
    pub fn set_present_fence(&mut self, swapchain: u64, fence: u64) {
        // Retire signalled fences of other swapchains into the pile.
        let mut retired = Vec::new();
        for (sc, fences) in self.present_fences.iter_mut() {
            if *sc != swapchain { retired.append(fences); }
        }
        self.fence_pile.append(&mut retired);
        match self.present_fences.iter_mut().find(|(sc, _)| *sc == swapchain) {
            Some((_, fences)) => fences.push(fence),
            None => self.present_fences.push((swapchain, vec![fence])),
        }
    }
    pub fn destroy_swapchain_present_fences(&mut self, swapchain: u64) {
        self.present_fences.retain(|(sc, _)| *sc != swapchain);
        self.actions.push("vkWaitForFences:present".into());
    }
    pub fn set_swap_buffers_callbacks(&mut self) -> Success {
        self.has_draw_callback = true; self.has_acquired_callback = true; self.has_openxr_callbacks = true;
        Success::Success
    }
    pub fn release_native_handles(&mut self) -> Success {
        self.window = 0; self.display = 0; Success::Success
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vk_state() {
        let mut c = ContextVk::new(1, ContextParams::default(), VulkanPlatformType::Wayland, 5, 6, 1, 3,
            GpuDevicePref::default(), Some(HdrInfo { hdr_enabled: true, wide_gamut_enabled: false, sdr_white_level: 1.5 }));
        assert!(c.is_upside_down());
        assert_eq!(c.frame_data.len(), 2);
        assert!(c.wants_hdr_swapchain(true) && !c.wants_hdr_swapchain(false));
        assert_eq!(c.sdr_scale(), 1.5);
        assert_eq!(c.platform_surface_extensions(), vec!["VK_KHR_wayland_surface"]);
        c.set_present_fence(10, 100); c.set_present_fence(11, 101);
        assert_eq!(c.fence_pile, vec![100]);
        assert_eq!(c.get_fence(999), 100);
    }
}

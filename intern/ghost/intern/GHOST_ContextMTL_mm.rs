//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ContextMTL.mm`.
//!
//! Metal context implementation logic.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ContextMTL.mm";
pub const ORIGINAL_LINES: u32 = 438;
pub const STATUS: &str = "written-partial: Objective-C/Metal calls and present shader recorded as actions; layer config, swapchain rotation and shared-queue logic modelled";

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

pub const MAX_COMMAND_BUFFER_COUNT: i32 = 64;
pub const METAL_SWAPCHAIN_SIZE: usize = 3;
pub const METAL_FRAMEBUFFER_PIXEL_FORMAT_EDR: &str = "RGBA16Float";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedMetalQueue { pub queue: u64, pub count: i32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetalLayerConfig {
    pub edge_antialiasing_mask: u32, pub masks_to_bounds: bool, pub opaque: bool,
    pub framebuffer_only: bool, pub presents_with_transaction: bool,
    pub display_sync_enabled: Option<bool>, pub wants_edr: bool,
    pub pixel_format: &'static str, pub colorspace: &'static str,
}
pub fn create_metal_layer_config(vsync: VSyncMode) -> MetalLayerConfig {
    MetalLayerConfig { edge_antialiasing_mask: 0, masks_to_bounds: false, opaque: true,
        framebuffer_only: true, presents_with_transaction: false,
        display_sync_enabled: if vsync == VSyncMode::Unset { None } else { Some(vsync != VSyncMode::Off) },
        wants_edr: true, pixel_format: METAL_FRAMEBUFFER_PIXEL_FORMAT_EDR, colorspace: "ExtendedSRGB" }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwapchainTexture { pub texture: u64, pub index: u32, pub width: u64, pub height: u64 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMtl {
    pub id: u64, pub params: ContextParams, pub metal_view: u64, pub metal_layer: u64,
    pub owns_metal_device: bool, pub textures: [SwapchainTexture; METAL_SWAPCHAIN_SIZE],
    pub current_swapchain_index: usize, pub swap_interval: i32,
    pub has_present_callback: bool, pub has_xr_blit_callback: bool, pub actions: Vec<String>,
}
impl ContextMtl {
    pub fn new(id: u64, params: ContextParams, metal_view: u64, metal_layer: u64, shared: &mut SharedMetalQueue) -> Self {
        let mut textures = [SwapchainTexture::default(); METAL_SWAPCHAIN_SIZE];
        for (i, t) in textures.iter_mut().enumerate() { t.index = i as u32; }
        let owns = metal_view == 0;
        if shared.queue == 0 { shared.queue = 1; }
        shared.count += 1;
        Self { id, params, metal_view, metal_layer: if owns { 1 } else { metal_layer },
               owns_metal_device: owns, textures, current_swapchain_index: 0,
               swap_interval: 60, has_present_callback: false, has_xr_blit_callback: false,
               actions: vec!["metal_init:compile_present_pipeline".into()] }
    }
    pub fn swap_buffer_acquire(&self) -> Success { Success::Success }
    pub fn swap_buffer_release(&mut self) -> Success {
        if self.metal_view != 0 { self.actions.push("metal_swap_buffers".into()); }
        Success::Success
    }
    pub fn set_swap_interval(&mut self, interval: i32) -> Success { self.swap_interval = interval; Success::Success }
    pub fn get_swap_interval(&self) -> (Success, i32) { (Success::Success, self.swap_interval) }
    pub fn activate(&self, active: &mut ActiveContext) -> Success { active.set(self.id); Success::Success }
    pub fn release(&self, active: &mut ActiveContext) -> Success { active.clear(); Success::Success }
    pub fn default_framebuffer(&self) -> u32 { 0 }
    pub fn initialize(&mut self, active: &mut ActiveContext) -> Success {
        if self.metal_view != 0 { self.actions.push("metal_init_framebuffer".into()); }
        active.set(self.id); Success::Success
    }
    pub fn release_native_handles(&mut self) -> Success { self.metal_view = 0; Success::Success }
    pub fn update(&mut self, drawable_width: u64, drawable_height: u64) -> Success {
        if self.metal_view == 0 { return Success::Failure; }
        let slot = &mut self.textures[self.current_swapchain_index];
        if slot.texture == 0 || slot.width != drawable_width || slot.height != drawable_height {
            slot.texture = 1; slot.width = drawable_width; slot.height = drawable_height;
            self.actions.push("metal_recreate_overlay_texture".into());
        }
        Success::Success
    }
    pub fn metal_overlay_texture(&mut self, width: u64, height: u64) -> u64 {
        self.current_swapchain_index = (self.current_swapchain_index + 1) % METAL_SWAPCHAIN_SIZE;
        self.update(width, height);
        self.textures[self.current_swapchain_index].texture
    }
    pub fn register_present_callback(&mut self) { self.has_present_callback = true; }
    pub fn register_xr_blit_callback(&mut self) { self.has_xr_blit_callback = true; }
    pub fn destroy(&mut self, shared: &mut SharedMetalQueue) {
        self.actions.push("metal_free".into());
        if self.owns_metal_device { self.metal_layer = 0; }
        shared.count -= 1;
        if shared.count == 0 { shared.queue = 0; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metal_logic() {
        assert_eq!(create_metal_layer_config(VSyncMode::Off).display_sync_enabled, Some(false));
        assert_eq!(create_metal_layer_config(VSyncMode::Unset).display_sync_enabled, None);
        let mut shared = SharedMetalQueue::default();
        let mut c = ContextMtl::new(1, ContextParams::default(), 5, 6, &mut shared);
        assert_eq!(c.get_swap_interval(), (Success::Success, 60));
        assert_eq!(c.metal_overlay_texture(800, 600), 1);
        assert_eq!(c.current_swapchain_index, 1);
        c.metal_overlay_texture(800, 600); c.metal_overlay_texture(800, 600);
        assert_eq!(c.current_swapchain_index, 0);
        c.destroy(&mut shared); assert_eq!(shared.count, 0);
    }
}

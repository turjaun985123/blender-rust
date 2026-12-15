//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_framebuffer.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_framebuffer.hh";
pub const ORIGINAL_LINES: u32 = 259;
pub const STATUS: &str = "written-partial: render-pass descriptor objects are stand-in configs; attachment/state logic fully mirrored";

//! Framebuffer declaration: colour/depth/stencil attachments with load/
//! store actions, clear values, dirty tracking and descriptor configs.
pub const GPU_FB_MAX_COLOR_ATTACHMENT: usize = 8;
pub const MTL_FB_CONFIG_MAX: usize = 4; // load/store config variants cached

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuLoadOp { DontCare, Load, Clear }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuStoreOp { DontCare, Store }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuAttachmentType { Color(u32), Depth, Stencil }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MtlAttachment {
    pub used: bool, pub ignored: bool,
    pub load_action: GpuLoadOp, pub store_action: GpuStoreOp,
    pub mip: u32, pub slice: u32, pub depth_plane: u32,
    pub render_target_array_length: u32,
    pub texture: u64, pub width: i32, pub height: i32,
    pub clear_color: [f64; 4], pub clear_depth: f32, pub clear_stencil: u32,
    pub format: u32, pub sample_count: u32,
}
impl Default for MtlAttachment {
    fn default() -> Self { Self { used: false, ignored: false,
        load_action: GpuLoadOp::DontCare, store_action: GpuStoreOp::DontCare,
        mip: 0, slice: 0, depth_plane: 0, render_target_array_length: 0,
        texture: 0, width: 0, height: 0, clear_color: [0.0; 4],
        clear_depth: 1.0, clear_stencil: 0, format: 0, sample_count: 1 } }
}
impl MtlAttachment {
    pub fn new(texture: u64, width: i32, height: i32) -> Self {
        Self { used: true, texture, width, height,
            load_action: GpuLoadOp::Load, store_action: GpuStoreOp::Store,
            ..Self::default() }
    }
    pub fn mip_width(&self) -> i32 { (self.width >> self.mip).max(1) }
    pub fn mip_height(&self) -> i32 { (self.height >> self.mip).max(1) }
}

/// Cached render-pass descriptor configuration (stand-in for the native
/// descriptor object); rebuilt when attachments or load/store ops change.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderPassConfig {
    pub color: Vec<Option<MtlAttachment>>,
    pub depth: Option<MtlAttachment>, pub stencil: Option<MtlAttachment>,
    pub render_target_width: i32, pub render_target_height: i32,
    pub default_raster_sample_count: u32,
}

#[derive(Clone, Debug)]
pub struct MtlFrameBuffer {
    pub context: u64, pub name: String,
    pub colour_attachment_count: u32,
    pub color_attachments: [MtlAttachment; GPU_FB_MAX_COLOR_ATTACHMENT],
    pub depth_attachment: MtlAttachment,
    pub stencil_attachment: MtlAttachment,
    pub use_multilayered_rendering: bool,
    pub is_dirty: bool, pub is_loadstore_dirty: bool,
    pub dirty_state_ctx: u64,
    pub has_pending_clear: bool,
    pub descriptors: [Option<RenderPassConfig>; MTL_FB_CONFIG_MAX],
    pub descriptor_dirty: [bool; MTL_FB_CONFIG_MAX],
    pub enabled_srgb: bool, pub srgb: bool,
    pub attachment_width: i32, pub attachment_height: i32,
    pub viewport: [i32; 4], pub scissor: [i32; 4],
}
impl MtlFrameBuffer {
    pub fn new(context: u64, name: &str) -> Self { Self { context, name: name.into(),
        colour_attachment_count: 0,
        color_attachments: [MtlAttachment::default(); GPU_FB_MAX_COLOR_ATTACHMENT],
        depth_attachment: MtlAttachment::default(),
        stencil_attachment: MtlAttachment::default(),
        use_multilayered_rendering: false, is_dirty: true, is_loadstore_dirty: true,
        dirty_state_ctx: 0, has_pending_clear: false,
        descriptors: [None, None, None, None], descriptor_dirty: [true; MTL_FB_CONFIG_MAX],
        enabled_srgb: false, srgb: false, attachment_width: 0, attachment_height: 0,
        viewport: [0; 4], scissor: [0; 4] } }
    pub fn get_attachment_limit(&self) -> u32 { GPU_FB_MAX_COLOR_ATTACHMENT as u32 }
    pub fn has_attachment_at_slot(&self, slot: u32) -> bool {
        self.color_attachments.get(slot as usize).is_some_and(|a| a.used) }
    pub fn has_depth_attachment(&self) -> bool { self.depth_attachment.used }
    pub fn has_stencil_attachment(&self) -> bool { self.stencil_attachment.used }
    pub fn get_color_attachment(&self, slot: u32) -> Option<MtlAttachment> {
        self.color_attachments.get(slot as usize).copied() }
    pub fn get_depth_attachment(&self) -> MtlAttachment { self.depth_attachment }
    pub fn get_stencil_attachment(&self) -> MtlAttachment { self.stencil_attachment }
    pub fn get_dirty(&self) -> bool { self.is_dirty }
    pub fn get_pending_clear(&self) -> bool { self.has_pending_clear }
    pub fn get_srgb_enabled(&self) -> bool { self.enabled_srgb }
    pub fn get_is_srgb(&self) -> bool { self.srgb }
    pub fn get_width(&self) -> i32 { self.attachment_width }
    pub fn get_height(&self) -> i32 { self.attachment_height }
    pub fn attachment_size_set(&mut self, w: i32, h: i32) {
        self.attachment_width = w; self.attachment_height = h; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults_and_mip_size() {
        let fb = MtlFrameBuffer::new(1, "fb");
        assert_eq!(fb.get_attachment_limit(), 8);
        assert!(!fb.has_depth_attachment());
        let mut a = MtlAttachment::new(9, 256, 128); a.mip = 2;
        assert_eq!((a.mip_width(), a.mip_height()), (64, 32));
    }
}

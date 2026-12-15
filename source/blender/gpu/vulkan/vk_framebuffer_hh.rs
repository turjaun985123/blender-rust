//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_framebuffer.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_framebuffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 157;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: attachments modelled by id/format; no dynamic-rendering begin/end calls";

pub const GPU_FB_MAX_COLOR_ATTACHMENT: usize = 8;
pub const GPU_FB_MAX_ATTACHMENT: usize = 9;
pub const GPU_MAX_VIEWPORTS: usize = 16;

/// Attachment slots: color 0..8, then depth/stencil combined slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentType { Color(usize), Depth, Stencil, DepthStencil }

/// Load/store operations (VkAttachmentLoadOp / StoreOp values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadOp { #[default] Load = 0, Clear = 1, DontCare = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StoreOp { #[default] Store = 0, DontCare = 1 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadStore { pub load: LoadOp, pub store: StoreOp }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttachmentState { pub texture: u64, pub mip: u32, pub layer: u32 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewport { pub x: f32, pub y: f32, pub width: f32, pub height: f32, pub min_depth: f32, pub max_depth: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect2d { pub x: i32, pub y: i32, pub width: u32, pub height: u32 }

/// Framebuffer state.
#[derive(Debug)]
pub struct VkFrameBuffer {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub srgb: bool,
    pub enabled_srgb: bool,
    pub is_rendering: bool,
    pub depth_format: u32,
    pub stencil_format: u32,
    pub color_formats: Vec<u32>,
    pub load_stores: [LoadStore; GPU_FB_MAX_ATTACHMENT],
    pub attachment_states: [AttachmentState; GPU_FB_MAX_ATTACHMENT],
    pub rendering_attachments: u32,
    pub clear_color: [f64; 4],
    pub clear_depth: f32,
    pub clear_stencil: u32,
}
impl VkFrameBuffer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(), width: 0, height: 0, srgb: false, enabled_srgb: false,
            is_rendering: false, depth_format: 0, stencil_format: 0,
            color_formats: Vec::new(),
            load_stores: [LoadStore::default(); GPU_FB_MAX_ATTACHMENT],
            attachment_states: [AttachmentState::default(); GPU_FB_MAX_ATTACHMENT],
            rendering_attachments: 0, clear_color: [0.0; 4], clear_depth: 1.0, clear_stencil: 0,
        }
    }
    fn slot(ty: AttachmentType) -> usize {
        match ty {
            AttachmentType::Color(i) => i.min(GPU_FB_MAX_COLOR_ATTACHMENT - 1),
            _ => GPU_FB_MAX_COLOR_ATTACHMENT,
        }
    }
    pub fn bind(&mut self, enabled_srgb: bool) {
        self.enabled_srgb = enabled_srgb && self.srgb;
    }
    pub fn check(&self) -> Result<(), String> {
        if self.width == 0 || self.height == 0 {
            return Err("framebuffer has zero size".to_string());
        }
        if self.color_formats.is_empty() && self.depth_format == 0 {
            return Err("framebuffer has no attachments".to_string());
        }
        Ok(())
    }
    pub fn attachment_set(&mut self, ty: AttachmentType, texture: u64, format: u32, mip: u32, layer: u32) {
        let slot = Self::slot(ty);
        self.attachment_states[slot] = AttachmentState { texture, mip, layer };
        match ty {
            AttachmentType::Color(i) => {
                if self.color_formats.len() <= i { self.color_formats.resize(i + 1, 0); }
                self.color_formats[i] = format;
            }
            AttachmentType::Depth | AttachmentType::DepthStencil => self.depth_format = format,
            AttachmentType::Stencil => self.stencil_format = format,
        }
        self.update_size();
    }
    pub fn attachment_set_loadstore_op(&mut self, ty: AttachmentType, ls: LoadStore) {
        self.load_stores[Self::slot(ty)] = ls;
    }
    pub fn update_size(&mut self) {
        // Size follows the first attachment in the real backend; here the
        // caller sets width/height explicitly and this validates presence.
        self.rendering_attachments = self.attachment_states.iter()
            .filter(|s| s.texture != 0).count() as u32;
    }
    pub fn set_size(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }
    pub fn update_srgb(&mut self, srgb: bool) {
        self.srgb = srgb;
        self.enabled_srgb = self.enabled_srgb && srgb;
    }
    pub fn depth_attachment_format_get(&self) -> u32 { self.depth_format }
    pub fn stencil_attachment_format_get(&self) -> u32 { self.stencil_format }
    pub fn color_attachment_formats_get(&self) -> &[u32] { &self.color_formats }
    pub fn viewport_size(&self) -> u32 { 1 }
    pub fn vk_viewports_append(&self, out: &mut Vec<Viewport>) {
        out.push(Viewport {
            x: 0.0, y: self.height as f32, width: self.width as f32,
            height: -(self.height as f32), min_depth: 0.0, max_depth: 1.0,
        });
    }
    pub fn vk_render_areas_append(&self, out: &mut Vec<Rect2d>) {
        out.push(Rect2d { x: 0, y: 0, width: self.width, height: self.height });
    }
    pub fn render_area_update(&self, area: &mut Rect2d) {
        *area = Rect2d { x: 0, y: 0, width: self.width, height: self.height };
    }
    pub fn rendering_ensure(&mut self) { self.is_rendering = true; }
    pub fn rendering_end(&mut self) { self.is_rendering = false; }
    pub fn rendering_reset(&mut self) { self.is_rendering = false; }
    pub fn clear(&mut self, color: bool, depth: bool, stencil: bool,
                 clear_color: [f64; 4], clear_depth: f32, clear_stencil: u32) {
        if color { self.clear_color = clear_color; }
        if depth { self.clear_depth = clear_depth; }
        if stencil { self.clear_stencil = clear_stencil; }
        for ls in &mut self.load_stores { ls.load = LoadOp::Clear; }
    }
    pub fn clear_multi(&mut self, colors: &[[f64; 4]]) {
        if let Some(first) = colors.first() { self.clear_color = *first; }
    }
    pub fn color_attachments_resource_size(&self) -> usize {
        self.color_formats.len() * (self.width as usize) * (self.height as usize) * 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attachments_and_viewport() {
        let mut fb = VkFrameBuffer::new("main");
        fb.set_size(1920, 1080);
        fb.attachment_set(AttachmentType::Color(0), 11, 44, 0, 0);
        fb.attachment_set(AttachmentType::DepthStencil, 12, 130, 0, 0);
        assert!(fb.check().is_ok());
        assert_eq!(fb.rendering_attachments, 2);
        let mut vps = Vec::new();
        fb.vk_viewports_append(&mut vps);
        assert_eq!(vps[0].height, -1080.0);
        fb.rendering_ensure();
        assert!(fb.is_rendering);
        fb.rendering_end();
        assert!(!fb.is_rendering);
    }
}

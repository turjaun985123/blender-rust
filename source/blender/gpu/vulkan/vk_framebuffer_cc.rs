//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_framebuffer.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_framebuffer.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 843;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: clear/blit/readback modelled as recorded operations; no command-buffer recording";

/// Load/store op mapping helpers (VkAttachmentLoadOp/StoreOp values).
pub fn to_vk_attachment_load_op(clear: bool, dont_care: bool) -> u32 {
    if clear { 1 } else if dont_care { 2 } else { 0 }
}
pub fn to_vk_attachment_store_op(dont_care: bool) -> u32 {
    if dont_care { 1 } else { 0 }
}

/// Aspect flags (VkImageAspectFlagBits values).
pub mod aspect {
    pub const COLOR: u32 = 0x1;
    pub const DEPTH: u32 = 0x2;
    pub const STENCIL: u32 = 0x4;
}
pub fn blit_aspect(color: bool, depth: bool, stencil: bool) -> u32 {
    (if color { aspect::COLOR } else { 0 })
        | (if depth { aspect::DEPTH } else { 0 })
        | (if stencil { aspect::STENCIL } else { 0 })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClearAttachment {
    pub aspect_mask: u32,
    pub color_attachment: u32,
    pub clear_color: [f32; 4],
    pub clear_depth: f32,
    pub clear_stencil: u32,
}

/// Build clear-attachment records for color targets.
pub fn build_clear_attachments_color(colors: &[[f64; 4]]) -> Vec<ClearAttachment> {
    colors.iter().enumerate().map(|(i, c)| ClearAttachment {
        aspect_mask: aspect::COLOR,
        color_attachment: i as u32,
        clear_color: [c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32],
        clear_depth: 1.0,
        clear_stencil: 0,
    }).collect()
}
pub fn build_clear_attachments_depth_stencil(
    depth: Option<f32>, stencil: Option<u32>,
) -> Vec<ClearAttachment> {
    let mask = blit_aspect(false, depth.is_some(), stencil.is_some());
    if mask == 0 { return Vec::new(); }
    vec![ClearAttachment {
        aspect_mask: mask, color_attachment: 0, clear_color: [0.0; 4],
        clear_depth: depth.unwrap_or(1.0), clear_stencil: stencil.unwrap_or(0),
    }]
}

/// Recorded framebuffer operations for one rendering scope.
#[derive(Debug, Default)]
pub struct FrameBufferOps {
    pub rendering: bool,
    pub begin_count: u64,
    pub end_count: u64,
    pub clears: Vec<ClearAttachment>,
    pub blits: Vec<(u32, i32, i32, i32, i32)>,
    pub reads: Vec<(u32, i32)>,
    pub subpass_transitions: u64,
}
impl FrameBufferOps {
    pub fn begin_rendering(&mut self) {
        if !self.rendering { self.rendering = true; self.begin_count += 1; }
    }
    pub fn end_rendering(&mut self) {
        if self.rendering { self.rendering = false; self.end_count += 1; }
    }
    pub fn clear(&mut self, attachments: Vec<ClearAttachment>) {
        self.clears.extend(attachments);
    }
    pub fn blit_to(&mut self, planes_aspect: u32, src_slot: i32, dst_slot: i32, dx: i32, dy: i32) {
        self.blits.push((planes_aspect, src_slot, dst_slot, dx, dy));
    }
    pub fn read(&mut self, planes_aspect: u32, slot: i32) {
        self.reads.push((planes_aspect, slot));
    }
    pub fn subpass_transition(&mut self) { self.subpass_transitions += 1; }
    pub fn set_load_store(&mut self, clear: bool) -> (u32, u32) {
        (to_vk_attachment_load_op(clear, false), to_vk_attachment_store_op(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_records() {
        let colors = build_clear_attachments_color(&[[1.0, 0.0, 0.0, 1.0]]);
        assert_eq!(colors[0].aspect_mask, aspect::COLOR);
        let ds = build_clear_attachments_depth_stencil(Some(0.5), Some(3));
        assert_eq!(ds[0].aspect_mask, aspect::DEPTH | aspect::STENCIL);
        assert!(build_clear_attachments_depth_stencil(None, None).is_empty());
        let mut ops = FrameBufferOps::default();
        ops.begin_rendering(); ops.begin_rendering(); ops.end_rendering();
        assert_eq!((ops.begin_count, ops.end_count), (1, 1));
    }
}

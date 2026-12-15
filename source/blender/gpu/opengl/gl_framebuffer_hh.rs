//! Rust mirror of `source/blender/gpu/opengl/gl_framebuffer.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_framebuffer.hh";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_NONE: GlEnum = 0;
pub const GL_DEPTH_ATTACHMENT: GlEnum = 0x8D00;
pub const GL_STENCIL_ATTACHMENT: GlEnum = 0x8D20;
pub const GL_DEPTH_STENCIL_ATTACHMENT: GlEnum = 0x821A;
pub const GL_COLOR_ATTACHMENT0: GlEnum = 0x8CE0;
pub const GL_DEPTH_BUFFER_BIT: u32 = 0x0000_0100;
pub const GL_STENCIL_BUFFER_BIT: u32 = 0x0000_0400;
pub const GL_COLOR_BUFFER_BIT: u32 = 0x0000_4000;
/// Depth + depth-stencil + 8 color slots.
pub const FB_MAX_ATTACHMENT: usize = 10;
pub const FB_MAX_COLOR_ATTACHMENT: usize = 8;
pub const MAX_VIEWPORTS: usize = 16;

/// `GPUAttachmentType` in upstream order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(i32)]
pub enum AttachmentType {
    #[default]
    Depth = 0,
    DepthStencil = 1,
    Color0 = 2, Color1 = 3, Color2 = 4, Color3 = 5,
    Color4 = 6, Color5 = 7, Color6 = 8, Color7 = 9,
    Max = 10,
}
impl AttachmentType {
    pub fn from_index(i: usize) -> Option<Self> {
        Some(match i {
            0 => Self::Depth, 1 => Self::DepthStencil,
            2 => Self::Color0, 3 => Self::Color1, 4 => Self::Color2, 5 => Self::Color3,
            6 => Self::Color4, 7 => Self::Color5, 8 => Self::Color6, 9 => Self::Color7,
            _ => return None,
        })
    }
    pub fn color_slot(self) -> Option<usize> {
        let i = self as i32 - AttachmentType::Color0 as i32;
        if (0..8).contains(&i) { Some(i as usize) } else { None }
    }
    pub fn is_depth(self) -> bool { matches!(self, Self::Depth | Self::DepthStencil) }
}
/// Mirror of `to_gl(GPUAttachmentType)`.
pub fn attachment_to_gl(t: AttachmentType) -> GlEnum {
    match t {
        AttachmentType::Depth => GL_DEPTH_ATTACHMENT,
        AttachmentType::DepthStencil => GL_DEPTH_STENCIL_ATTACHMENT,
        AttachmentType::Color0 => GL_COLOR_ATTACHMENT0,
        AttachmentType::Color1 => GL_COLOR_ATTACHMENT0 + 1,
        AttachmentType::Color2 => GL_COLOR_ATTACHMENT0 + 2,
        AttachmentType::Color3 => GL_COLOR_ATTACHMENT0 + 3,
        AttachmentType::Color4 => GL_COLOR_ATTACHMENT0 + 4,
        AttachmentType::Color5 => GL_COLOR_ATTACHMENT0 + 5,
        AttachmentType::Color6 => GL_COLOR_ATTACHMENT0 + 6,
        AttachmentType::Color7 => GL_COLOR_ATTACHMENT0 + 7,
        AttachmentType::Max => { debug_assert!(false); GL_COLOR_ATTACHMENT0 }
    }
}

/// `GPUFrameBufferBits`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameBufferBits(pub u32);
impl FrameBufferBits {
    pub const DEPTH: Self = Self(1 << 0);
    pub const STENCIL: Self = Self(1 << 1);
    pub const COLOR: Self = Self(1 << 2);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 != 0 }
    pub fn without(self, other: Self) -> Self { Self(self.0 & !other.0) }
}
impl std::ops::BitOr for FrameBufferBits {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
/// Mirror of `to_gl(GPUFrameBufferBits)`.
pub fn bits_to_gl(bits: FrameBufferBits) -> u32 {
    let mut mask = 0;
    if bits.contains(FrameBufferBits::DEPTH) { mask |= GL_DEPTH_BUFFER_BIT; }
    if bits.contains(FrameBufferBits::STENCIL) { mask |= GL_STENCIL_BUFFER_BIT; }
    if bits.contains(FrameBufferBits::COLOR) { mask |= GL_COLOR_BUFFER_BIT; }
    mask
}

/// One attachment slot (`GPUAttachment` stand-in).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attachment {
    pub tex_id: GlUint,
    pub mip: i32,
    pub layer: i32,
    pub is_cube: bool,
    pub is_array: bool,
    pub is_srgb: bool,
    pub mip_size: [i32; 2],
}
impl Attachment {
    pub const NONE: Self = Self { tex_id: 0, mip: 0, layer: -1, is_cube: false,
                                  is_array: false, is_srgb: false, mip_size: [0, 0] };
    pub fn has_tex(&self) -> bool { self.tex_id != 0 }
}

/// Declaration mirror of `GLFrameBuffer`; behaviour in the `.cc` mirror.
#[derive(Clone, Debug)]
pub struct GlFrameBufferDecl {
    pub fbo_id: GlUint,
    pub context_id: i32,
    pub gl_attachments: [GlEnum; FB_MAX_COLOR_ATTACHMENT],
    pub tmp_detached: [Attachment; FB_MAX_ATTACHMENT],
    pub attachments: [Attachment; FB_MAX_ATTACHMENT],
    /// Internal (window) framebuffers are immutable.
    pub immutable: bool,
    /// First color target is sRGB.
    pub srgb: bool,
    /// Bound with `GL_FRAMEBUFFER_SRGB` enabled.
    pub enabled_srgb: bool,
    pub width: i32,
    pub height: i32,
    pub name: String,
}
impl GlFrameBufferDecl {
    pub fn new(name: &str) -> Self {
        Self { fbo_id: 0, context_id: -1, gl_attachments: [0; FB_MAX_COLOR_ATTACHMENT],
               tmp_detached: [Attachment::NONE; FB_MAX_ATTACHMENT],
               attachments: [Attachment::NONE; FB_MAX_ATTACHMENT],
               immutable: false, srgb: false, enabled_srgb: false,
               width: 0, height: 0, name: name.into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attachment_and_bits_conversion() {
        assert_eq!(attachment_to_gl(AttachmentType::Color3), 0x8CE3);
        assert_eq!(attachment_to_gl(AttachmentType::DepthStencil), 0x821A);
        assert_eq!(AttachmentType::Color7.color_slot(), Some(7));
        assert_eq!(bits_to_gl(FrameBufferBits::COLOR | FrameBufferBits::DEPTH), 0x4100);
        assert_eq!(FB_MAX_ATTACHMENT - 2, FB_MAX_COLOR_ATTACHMENT);
    }
}

//! Private framebuffer interface: attachment slots, viewport/scissor state,
//! load-store configuration and the backend hooks (bind, check, clear,
//! read, blit, subpass transition).
//!
//! Textures are stand-in handles; backend work is recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_framebuffer_private.hh";
pub const ORIGINAL_LINES: u32 = 281;
pub const STATUS: &str = "written-partial: backend framebuffer objects are recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureHandle(pub u32);

pub const MAX_COLOR_ATTACHMENTS: usize = 8;
pub const MAX_ATTACHMENTS: usize = MAX_COLOR_ATTACHMENTS + 2;
pub const MAX_VIEWPORTS: usize = 16;
pub const DEBUG_NAME_LEN: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentType { Depth, DepthStencil, Color(usize) }
impl AttachmentType {
    pub fn index(self) -> usize {
        match self { Self::Depth => 0, Self::DepthStencil => 1,
            Self::Color(slot) => 2 + slot }
    }
    pub fn from_index(index: usize) -> Option<Self> {
        match index { 0 => Some(Self::Depth), 1 => Some(Self::DepthStencil),
            2..=9 => Some(Self::Color(index - 2)), _ => None }
    }
    pub fn is_color(self) -> bool { matches!(self, Self::Color(_)) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attachment {
    pub tex: Option<TextureHandle>,
    pub mip: i32,
    pub layer: i32,
    pub cubeface: i32,
}
impl Attachment {
    pub fn texture(tex: TextureHandle) -> Self {
        Self { tex: Some(tex), mip: 0, layer: -1, cubeface: -1 }
    }
    pub fn mip(tex: TextureHandle, mip: i32) -> Self {
        Self { tex: Some(tex), mip, layer: -1, cubeface: -1 }
    }
    pub fn layer_mip(tex: TextureHandle, layer: i32, mip: i32) -> Self {
        Self { tex: Some(tex), mip, layer, cubeface: -1 }
    }
    pub fn cubeface_mip(tex: TextureHandle, face: i32, mip: i32) -> Self {
        Self { tex: Some(tex), mip, layer: -1, cubeface: face }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadStore { Load, Clear, DontCare, Store, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentState { Undefined, ColorRead, ColorWrite, DepthRead, DepthWrite, Present }

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Bind { srgb: bool },
    Check,
    Clear { color: bool, depth: bool, stencil: bool },
    ClearMulti(usize),
    ClearAttachment(AttachmentType),
    SetLoadStore { attachment: AttachmentType, op: LoadStore },
    Read { slot: i32 },
    Blit { src_slot: i32, dst_slot: i32 },
    SubpassTransition,
}

pub trait FrameBufferBackend {
    fn bind(&mut self, srgb: bool);
    fn check(&mut self) -> Result<(), String>;
    fn clear(&mut self, color: bool, depth: bool, stencil: bool,
             clear_color: [f64; 4], clear_depth: f32, clear_stencil: u32);
    fn clear_multi(&mut self, colors: &[[f64; 4]]);
    fn clear_attachment(&mut self, attachment: AttachmentType, value: [f64; 4]);
    fn attachment_set_loadstore(&mut self, attachment: AttachmentType, op: LoadStore);
    fn read(&mut self, slot: i32, area: [i32; 4], channels: i32) -> Vec<u8>;
    fn blit_to(&mut self, src_slot: i32, dst_slot: i32, offset: [i32; 2]);
    fn subpass_transition_impl(&mut self, depth: AttachmentState,
                               colors: &[AttachmentState]);
}

#[derive(Debug)]
pub struct FrameBuffer {
    attachments: [Attachment; MAX_ATTACHMENTS],
    pub dirty_attachments: bool,
    width: i32,
    height: i32,
    name: String,
    viewports: [[i32; 4]; MAX_VIEWPORTS],
    scissor: [i32; 4],
    pub multi_viewport: bool,
    pub scissor_test: bool,
    pub dirty_state: bool,
    use_explicit_load_store: bool,
    color_bits: u16,
    pub py_ref: Option<u64>,
    pub actions: Vec<Action>,
}
impl FrameBuffer {
    pub fn new(name: &str) -> Self {
        Self { attachments: [Attachment::default(); MAX_ATTACHMENTS],
            dirty_attachments: true, width: 0, height: 0,
            name: name.chars().take(DEBUG_NAME_LEN - 1).collect(),
            viewports: [[0; 4]; MAX_VIEWPORTS], scissor: [0; 4],
            multi_viewport: false, scissor_test: false, dirty_state: true,
            use_explicit_load_store: false, color_bits: 0, py_ref: None,
            actions: Vec::new() }
    }
    pub fn name_get(&self) -> &str { &self.name }
    fn set_color_bit(&mut self, attachment: AttachmentType, value: bool) {
        if let AttachmentType::Color(slot) = attachment {
            if value { self.color_bits |= 1 << slot; }
            else { self.color_bits &= !(1 << slot); }
        }
    }
    pub fn color_attachments_bitset(&self) -> u16 { self.color_bits }
    pub fn attachment(&self, attachment: AttachmentType) -> Attachment {
        self.attachments[attachment.index()]
    }
    pub fn attachment_set(&mut self, attachment: AttachmentType, new: Attachment) {
        // Depth and depth-stencil are mutually exclusive.
        if attachment == AttachmentType::Depth && new.tex.is_some() {
            self.attachments[AttachmentType::DepthStencil.index()] = Attachment::default();
        }
        if attachment == AttachmentType::DepthStencil && new.tex.is_some() {
            self.attachments[AttachmentType::Depth.index()] = Attachment::default();
        }
        self.attachments[attachment.index()] = new;
        self.set_color_bit(attachment, new.tex.is_some());
        self.dirty_attachments = true;
    }
    pub fn attachment_remove(&mut self, attachment: AttachmentType) {
        self.attachment_set(attachment, Attachment::default());
    }
    pub fn depth_attachment(&self) -> Attachment {
        let depth = self.attachments[AttachmentType::Depth.index()];
        if depth.tex.is_some() { depth }
        else { self.attachments[AttachmentType::DepthStencil.index()] }
    }
    pub fn depth_tex(&self) -> Option<TextureHandle> { self.depth_attachment().tex }
    pub fn color_tex(&self, slot: usize) -> Option<TextureHandle> {
        if slot >= MAX_COLOR_ATTACHMENTS { return None; }
        self.attachments[AttachmentType::Color(slot).index()].tex
    }
    pub fn size_set(&mut self, width: i32, height: i32) {
        self.width = width; self.height = height; self.dirty_state = true;
    }
    pub fn default_size_set(&mut self, width: i32, height: i32) {
        self.width = width; self.height = height;
        self.dirty_attachments = true; self.dirty_state = true;
    }
    pub fn size_get(&self) -> [i32; 2] { [self.width, self.height] }
    pub fn viewport_set(&mut self, viewport: [i32; 4]) {
        if self.viewports[0] != viewport {
            self.viewports[0] = viewport;
            self.dirty_state = true;
        }
        self.multi_viewport = false;
    }
    pub fn viewport_multi_set(&mut self, viewports: &[[i32; 4]]) {
        for (dst, src) in self.viewports.iter_mut().zip(viewports.iter()) {
            if dst != src { *dst = *src; self.dirty_state = true; }
        }
        self.multi_viewport = true;
    }
    pub fn viewport_get(&self) -> [i32; 4] { self.viewports[0] }
    pub fn viewport_reset(&mut self) {
        self.viewport_set([0, 0, self.width, self.height]);
    }
    pub fn scissor_set(&mut self, scissor: [i32; 4]) {
        if self.scissor != scissor { self.scissor = scissor; self.dirty_state = true; }
    }
    pub fn scissor_get(&self) -> [i32; 4] { self.scissor }
    pub fn scissor_reset(&mut self) { self.scissor_set([0, 0, self.width, self.height]); }
    pub fn scissor_test_set(&mut self, test: bool) {
        self.scissor_test = test; self.dirty_state = true;
    }
    pub fn set_use_explicit_loadstore(&mut self, value: bool) {
        self.use_explicit_load_store = value;
    }
    pub fn get_use_explicit_loadstore(&self) -> bool { self.use_explicit_load_store }
    pub fn load_store_config(&mut self, actions: &[LoadStore]) {
        // First entry is depth, the rest are color slots in order.
        for (i, op) in actions.iter().enumerate() {
            let attachment = if i == 0 { AttachmentType::Depth }
                else { AttachmentType::Color(i - 1) };
            if attachment.index() < MAX_ATTACHMENTS {
                self.actions.push(Action::SetLoadStore { attachment, op: *op });
            }
        }
        self.use_explicit_load_store = true;
    }
    pub fn subpass_transition(&mut self, _depth: AttachmentState,
                              _colors: &[AttachmentState]) {
        self.actions.push(Action::SubpassTransition);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attachments_and_bits() {
        let mut fb = FrameBuffer::new("main");
        fb.attachment_set(AttachmentType::Color(0), Attachment::texture(TextureHandle(1)));
        fb.attachment_set(AttachmentType::Color(2), Attachment::mip(TextureHandle(2), 1));
        assert_eq!(fb.color_attachments_bitset(), 0b101);
        fb.attachment_remove(AttachmentType::Color(0));
        assert_eq!(fb.color_attachments_bitset(), 0b100);
        fb.attachment_set(AttachmentType::Depth, Attachment::texture(TextureHandle(3)));
        fb.attachment_set(AttachmentType::DepthStencil, Attachment::texture(TextureHandle(4)));
        assert_eq!(fb.depth_tex(), Some(TextureHandle(4)));
    }
    #[test]
    fn viewport_reset_uses_size() {
        let mut fb = FrameBuffer::new("x");
        fb.size_set(800, 600);
        fb.viewport_reset();
        assert_eq!(fb.viewport_get(), [0, 0, 800, 600]);
    }
}

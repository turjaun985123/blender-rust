//! Rust port of upstream Blender file `source/blender/gpu/GPU_framebuffer.hh`.
//! Upstream commit: 7d892b4e. Framebuffer attachments, load/store actions, viewport/clear state, stack and offscreen descriptor.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_framebuffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 731;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend framebuffer objects, readback/blit execution and offscreen rendering omitted";

pub const MAX_VIEWPORTS: usize = 16;
/// Attachment slots: color slots plus depth/stencil handled by index
/// convention of the caller; the mirror keeps a generous fixed array.
pub const MAX_ATTACHMENTS: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameBufferId(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameBufferBits(pub u32);
impl FrameBufferBits {
    pub const NONE: Self = Self(0);
    pub const COLOR: Self = Self(1 << 0);
    pub const DEPTH: Self = Self(1 << 1);
    pub const STENCIL: Self = Self(1 << 2);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
impl std::ops::BitOr for FrameBufferBits {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for FrameBufferBits {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum LoadOp { #[default] Clear = 0, Load = 1, DontCare = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum StoreOp { #[default] Store = 0, DontCare = 1 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum AttachmentState { #[default] Ignore = 0, Write = 1, Read = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum BackBuffer { #[default] Left = 0, Right = 1 }

/// One attachment slot configuration. `layer == -1` means whole
/// texture; `mip == -1` (with no texture) means "leave as-is".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub texture: Option<TextureId>,
    pub layer: i32,
    pub mip: i32,
}
impl Attachment {
    pub const NONE: Self = Self { texture: None, layer: -1, mip: 0 };
    pub const LEAVE: Self = Self { texture: None, layer: -1, mip: -1 };
    pub fn texture(tex: TextureId) -> Self { Self { texture: Some(tex), layer: -1, mip: 0 } }
    pub fn texture_mip(tex: TextureId, mip: i32) -> Self {
        Self { texture: Some(tex), layer: -1, mip }
    }
    pub fn texture_layer(tex: TextureId, layer: i32) -> Self {
        Self { texture: Some(tex), layer, mip: 0 }
    }
    pub fn texture_layer_mip(tex: TextureId, layer: i32, mip: i32) -> Self {
        Self { texture: Some(tex), layer, mip }
    }
    /// Cube faces are addressed through the layer field upstream.
    pub fn texture_cubeface(tex: TextureId, face: i32) -> Self {
        Self::texture_layer(tex, face)
    }
    pub fn texture_cubeface_mip(tex: TextureId, face: i32, mip: i32) -> Self {
        Self::texture_layer_mip(tex, face, mip)
    }
    pub fn is_leave(self) -> bool { self.texture.is_none() && self.mip == -1 }
    pub fn is_none(self) -> bool { self.texture.is_none() && self.mip == 0 }
}
impl Default for Attachment {
    fn default() -> Self { Self::NONE }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoadStore {
    pub load_action: LoadOp,
    pub store_action: StoreOp,
    pub clear_value: [f64; 4],
}
impl LoadStore {
    pub const NULL: Self = Self {
        load_action: LoadOp::DontCare,
        store_action: StoreOp::DontCare,
        clear_value: [0.0; 4],
    };
    pub fn clear(color: [f64; 4]) -> Self {
        Self { load_action: LoadOp::Clear, store_action: StoreOp::Store, clear_value: color }
    }
}
impl Default for LoadStore {
    fn default() -> Self { Self::NULL }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FrameBufferAction {
    Create { id: FrameBufferId, name: String },
    Free(FrameBufferId),
    BindBackBuffer(BackBuffer),
    Bind { id: FrameBufferId, srgb: bool },
    BindLoadStore { id: FrameBufferId, actions: Vec<LoadStore> },
    Restore,
    SubpassTransition { id: FrameBufferId, states: Vec<AttachmentState> },
    Config { id: FrameBufferId, config: Vec<Attachment> },
    Attach { id: FrameBufferId, texture: TextureId, slot: i32, layer: i32, mip: i32 },
    Detach { id: FrameBufferId, texture: TextureId },
    Clear { id: FrameBufferId, bits: FrameBufferBits, color: [f64; 4],
            depth: f32, stencil: u32 },
    MultiClear { id: FrameBufferId, colors: Vec<[f64; 4]> },
    ClearColorGlobal([f32; 4]),
    ClearDepthGlobal(f32),
    Push(FrameBufferId),
    Pop(Option<FrameBufferId>),
    ReadDepth { id: FrameBufferId, rect: [i32; 4] },
    ReadColor { id: FrameBufferId, rect: [i32; 4], channels: i32, slot: i32 },
    ReadFrontColor { rect: [i32; 4], channels: i32 },
    Blit { read: FrameBufferId, read_slot: i32, write: FrameBufferId,
           write_slot: i32, bits: FrameBufferBits },
}

/// One framebuffer's CPU state.
#[derive(Clone, Debug)]
pub struct FrameBuffer {
    pub id: FrameBufferId,
    pub name: String,
    pub attachments: [Attachment; MAX_ATTACHMENTS],
    pub default_size: [i32; 2],
    pub viewport: [i32; 4],
    pub multi_viewports: Option<[[i32; 4]; MAX_VIEWPORTS]>,
    pub py_reference: Option<u64>,
}
impl FrameBuffer {
    pub fn new(id: FrameBufferId, name: impl Into<String>) -> Self {
        Self {
            id, name: name.into(),
            attachments: [Attachment::NONE; MAX_ATTACHMENTS],
            default_size: [0, 0], viewport: [0, 0, 0, 0],
            multi_viewports: None, py_reference: None,
        }
    }
    /// Extent from the first attached texture size if known, else the
    /// default size. Texture sizes are caller-supplied stand-ins.
    pub fn extent(&self, texture_sizes: &dyn Fn(TextureId) -> Option<[i32; 2]>) -> [i32; 2] {
        for att in &self.attachments {
            if let Some(tex) = att.texture {
                if let Some(size) = texture_sizes(tex) { return size; }
            }
        }
        self.default_size
    }
    pub fn check_valid(&self) -> Result<(), String> {
        let any = self.attachments.iter().any(|a| a.texture.is_some());
        if !any && self.default_size == [0, 0] {
            return Err(format!("framebuffer '{}' has no attachments", self.name));
        }
        Ok(())
    }
    pub fn viewport_set(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.viewport = [x, y, w, h];
    }
    pub fn viewport_reset(&mut self, extent: [i32; 2]) {
        self.viewport = [0, 0, extent[0], extent[1]];
    }
}

/// Registry + bind stack mirroring the free-function API.
#[derive(Clone, Debug, Default)]
pub struct FrameBufferState {
    pub buffers: Vec<FrameBuffer>,
    pub active: Option<FrameBufferId>,
    pub back: Option<FrameBufferId>,
    pub stack: Vec<FrameBufferId>,
    next_id: u32,
    pub actions: Vec<FrameBufferAction>,
}
impl FrameBufferState {
    pub fn new() -> Self { Self { next_id: 1, ..Self::default() } }
    pub fn create(&mut self, name: &str) -> FrameBufferId {
        let id = FrameBufferId(self.next_id);
        self.next_id += 1;
        self.buffers.push(FrameBuffer::new(id, name));
        self.actions.push(FrameBufferAction::Create { id, name: name.to_string() });
        id
    }
    /// Create-on-first-use helper (the ensure-config macro's first half).
    pub fn ensure(&mut self, slot: &mut Option<FrameBufferId>, name: &str) -> FrameBufferId {
        match slot {
            Some(id) => *id,
            None => { let id = self.create(name); *slot = Some(id); id }
        }
    }
    pub fn get(&self, id: FrameBufferId) -> Option<&FrameBuffer> {
        self.buffers.iter().find(|b| b.id == id)
    }
    pub fn get_mut(&mut self, id: FrameBufferId) -> Option<&mut FrameBuffer> {
        self.buffers.iter_mut().find(|b| b.id == id)
    }
    pub fn free(&mut self, id: FrameBufferId) {
        self.buffers.retain(|b| b.id != id);
        if self.active == Some(id) { self.active = None; }
        self.actions.push(FrameBufferAction::Free(id));
    }
    pub fn free_safe(&mut self, slot: &mut Option<FrameBufferId>) {
        if let Some(id) = slot.take() { self.free(id); }
    }
    pub fn active_get(&self) -> Option<FrameBufferId> { self.active }
    pub fn back_get(&self) -> Option<FrameBufferId> { self.back }
    pub fn backbuffer_bind(&mut self, which: BackBuffer) {
        self.actions.push(FrameBufferAction::BindBackBuffer(which));
    }
    pub fn bind(&mut self, id: FrameBufferId) { self.bind_ex(id, true); }
    pub fn bind_no_srgb(&mut self, id: FrameBufferId) { self.bind_ex(id, false); }
    fn bind_ex(&mut self, id: FrameBufferId, srgb: bool) {
        self.active = Some(id);
        self.actions.push(FrameBufferAction::Bind { id, srgb });
    }
    pub fn restore(&mut self) {
        self.active = self.back;
        self.actions.push(FrameBufferAction::Restore);
    }
    pub fn bind_loadstore(&mut self, id: FrameBufferId, actions: &[LoadStore]) {
        self.active = Some(id);
        self.actions.push(FrameBufferAction::BindLoadStore {
            id, actions: actions.to_vec() });
    }
    pub fn subpass_transition(&mut self, id: FrameBufferId, states: &[AttachmentState]) {
        self.actions.push(FrameBufferAction::SubpassTransition {
            id, states: states.to_vec() });
    }
    pub fn config_array(&mut self, id: FrameBufferId, config: &[Attachment]) {
        if let Some(fb) = self.get_mut(id) {
            for (slot, att) in config.iter().enumerate().take(MAX_ATTACHMENTS) {
                if !att.is_leave() { fb.attachments[slot] = *att; }
            }
        }
        self.actions.push(FrameBufferAction::Config { id, config: config.to_vec() });
    }
    pub fn texture_attach(&mut self, id: FrameBufferId, tex: TextureId, slot: i32, mip: i32) {
        self.attach(id, tex, slot, -1, mip);
    }
    pub fn texture_layer_attach(&mut self, id: FrameBufferId, tex: TextureId,
                                slot: i32, layer: i32, mip: i32) {
        self.attach(id, tex, slot, layer, mip);
    }
    pub fn texture_cubeface_attach(&mut self, id: FrameBufferId, tex: TextureId,
                                   slot: i32, face: i32, mip: i32) {
        self.attach(id, tex, slot, face, mip);
    }
    fn attach(&mut self, id: FrameBufferId, tex: TextureId, slot: i32, layer: i32, mip: i32) {
        if let Some(fb) = self.get_mut(id) {
            if let Ok(s) = usize::try_from(slot) {
                if s < MAX_ATTACHMENTS {
                    fb.attachments[s] = Attachment { texture: Some(tex), layer, mip };
                }
            }
        }
        self.actions.push(FrameBufferAction::Attach { id, texture: tex, slot, layer, mip });
    }
    pub fn texture_detach(&mut self, id: FrameBufferId, tex: TextureId) {
        if let Some(fb) = self.get_mut(id) {
            for att in &mut fb.attachments {
                if att.texture == Some(tex) { *att = Attachment::NONE; }
            }
        }
        self.actions.push(FrameBufferAction::Detach { id, texture: tex });
    }
    pub fn check_valid(&self, id: FrameBufferId) -> Result<(), String> {
        match self.get(id) {
            Some(fb) => fb.check_valid(),
            None => Err("unknown framebuffer".to_string()),
        }
    }
    pub fn default_size(&mut self, id: FrameBufferId, w: i32, h: i32) {
        if let Some(fb) = self.get_mut(id) { fb.default_size = [w, h]; }
    }
    pub fn multi_viewports_set(&mut self, id: FrameBufferId,
                               rects: [[i32; 4]; MAX_VIEWPORTS]) {
        if let Some(fb) = self.get_mut(id) { fb.multi_viewports = Some(rects); }
    }
    pub fn clear(&mut self, id: FrameBufferId, bits: FrameBufferBits,
                 color: [f64; 4], depth: f32, stencil: u32) {
        self.actions.push(FrameBufferAction::Clear { id, bits, color, depth, stencil });
    }
    pub fn clear_color(&mut self, id: FrameBufferId, color: [f64; 4]) {
        self.clear(id, FrameBufferBits::COLOR, color, 0.0, 0);
    }
    pub fn clear_depth(&mut self, id: FrameBufferId, depth: f32) {
        self.clear(id, FrameBufferBits::DEPTH, [0.0; 4], depth, 0);
    }
    pub fn clear_stencil(&mut self, id: FrameBufferId, stencil: u32) {
        self.clear(id, FrameBufferBits::STENCIL, [0.0; 4], 0.0, stencil);
    }
    pub fn clear_color_depth(&mut self, id: FrameBufferId, color: [f64; 4], depth: f32) {
        self.clear(id, FrameBufferBits::COLOR | FrameBufferBits::DEPTH, color, depth, 0);
    }
    pub fn clear_depth_stencil(&mut self, id: FrameBufferId, depth: f32, stencil: u32) {
        self.clear(id, FrameBufferBits::DEPTH | FrameBufferBits::STENCIL,
                   [0.0; 4], depth, stencil);
    }
    pub fn clear_color_depth_stencil(&mut self, id: FrameBufferId, color: [f64; 4],
                                     depth: f32, stencil: u32) {
        self.clear(id, FrameBufferBits::COLOR | FrameBufferBits::DEPTH
                   | FrameBufferBits::STENCIL, color, depth, stencil);
    }
    pub fn multi_clear(&mut self, id: FrameBufferId, colors: &[[f64; 4]]) {
        self.actions.push(FrameBufferAction::MultiClear { id, colors: colors.to_vec() });
    }
    pub fn clear_color_global(&mut self, rgba: [f32; 4]) {
        self.actions.push(FrameBufferAction::ClearColorGlobal(rgba));
    }
    pub fn clear_depth_global(&mut self, depth: f32) {
        self.actions.push(FrameBufferAction::ClearDepthGlobal(depth));
    }
    pub fn name_get(&self, id: FrameBufferId) -> Option<&str> {
        self.get(id).map(|fb| fb.name.as_str())
    }
    pub fn py_reference_set(&mut self, id: FrameBufferId, reference: Option<u64>) {
        if let Some(fb) = self.get_mut(id) { fb.py_reference = reference; }
    }
    pub fn py_reference_get(&self, id: FrameBufferId) -> Option<u64> {
        self.get(id).and_then(|fb| fb.py_reference)
    }
    pub fn push(&mut self, id: FrameBufferId) {
        if let Some(active) = self.active { self.stack.push(active); }
        self.active = Some(id);
        self.actions.push(FrameBufferAction::Push(id));
    }
    pub fn pop(&mut self) -> Option<FrameBufferId> {
        let prev = self.stack.pop();
        self.active = prev;
        self.actions.push(FrameBufferAction::Pop(prev));
        prev
    }
    pub fn stack_level_get(&self) -> u32 { self.stack.len() as u32 }
    pub fn bound(&self, id: FrameBufferId) -> bool { self.active == Some(id) }
    pub fn read_depth(&mut self, id: FrameBufferId, rect: [i32; 4]) {
        self.actions.push(FrameBufferAction::ReadDepth { id, rect });
    }
    pub fn read_color(&mut self, id: FrameBufferId, rect: [i32; 4],
                      channels: i32, slot: i32) {
        self.actions.push(FrameBufferAction::ReadColor { id, rect, channels, slot });
    }
    pub fn frontbuffer_read_color(&mut self, rect: [i32; 4], channels: i32) {
        self.actions.push(FrameBufferAction::ReadFrontColor { rect, channels });
    }
    pub fn blit(&mut self, read: FrameBufferId, read_slot: i32,
                write: FrameBufferId, write_slot: i32, bits: FrameBufferBits) {
        self.actions.push(FrameBufferAction::Blit {
            read, read_slot, write, write_slot, bits });
    }
}

/// Offscreen render target descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OffScreen {
    pub width: i32,
    pub height: i32,
    pub with_depth_buffer: bool,
    pub format: u8,
    pub usage: u32,
    pub color_texture: Option<TextureId>,
    pub depth_texture: Option<TextureId>,
    pub framebuffer: Option<FrameBufferId>,
    pub bound_saved: bool,
}
impl OffScreen {
    pub fn create(width: i32, height: i32, with_depth_buffer: bool,
                  format: u8, usage: u32, clear: bool) -> Result<Self, String> {
        if width <= 0 || height <= 0 {
            return Err("offscreen size must be positive".to_string());
        }
        let _ = clear;
        Ok(Self { width, height, with_depth_buffer, format, usage,
                  color_texture: None, depth_texture: None,
                  framebuffer: None, bound_saved: false })
    }
    pub fn bind(&mut self, save: bool) { self.bound_saved = save; }
    pub fn unbind(&mut self, _restore: bool) { self.bound_saved = false; }
    pub fn width(&self) -> i32 { self.width }
    pub fn height(&self) -> i32 { self.height }
    pub fn format(&self) -> u8 { self.format }
    /// (framebuffer, color, depth) triple for viewport use.
    pub fn viewport_data(&self)
        -> (Option<FrameBufferId>, Option<TextureId>, Option<TextureId>) {
        (self.framebuffer, self.color_texture, self.depth_texture)
    }
    pub fn read_region_valid(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        x >= 0 && y >= 0 && w > 0 && h > 0
            && x + w <= self.width && y + h <= self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_stack_and_clear() {
        let mut s = FrameBufferState::new();
        let fb = s.create("test");
        s.config_array(fb, &[Attachment::texture(TextureId(7)), Attachment::LEAVE]);
        assert_eq!(s.get(fb).unwrap().attachments[0].texture, Some(TextureId(7)));
        assert!(s.check_valid(fb).is_ok());
        s.bind(fb);
        assert!(s.bound(fb));
        let other = s.create("other");
        s.push(other);
        assert_eq!(s.stack_level_get(), 1);
        assert_eq!(s.pop(), Some(fb));
        s.clear_color_depth(fb, [1.0, 0.0, 0.0, 1.0], 1.0);
        assert!(matches!(s.actions.last(),
            Some(FrameBufferAction::Clear { bits, .. })
            if bits.contains(FrameBufferBits::COLOR | FrameBufferBits::DEPTH)));
    }
}

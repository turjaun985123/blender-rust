//! Framebuffer management: creation, binding (with load/store and subpass
//! transitions), the bind stack, texture attachment, clearing, readback,
//! blitting, and offscreen render targets.
//!
//! Textures and backend framebuffers are stand-in handles; native work is
//! recorded as actions. Pixel readback has a CPU mirror over stored texels.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_framebuffer.cc";
pub const ORIGINAL_LINES: u32 = 897;
pub const STATUS: &str = "written-partial: backend bind/clear/read/blit are recorded as actions with a CPU pixel mirror";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameBufferHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureHandle(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat { Rgba8, Rgba16F, Rgba32F, Depth24, Depth24Stencil8, R8 }
impl TextureFormat {
    pub fn bytes_per_pixel(self) -> u32 {
        match self { Self::Rgba8 | Self::Depth24 | Self::Depth24Stencil8 => 4,
            Self::Rgba16F => 8, Self::Rgba32F => 16, Self::R8 => 1 }
    }
    pub fn components(self) -> u32 {
        match self { Self::R8 => 1, Self::Depth24 => 1,
            Self::Depth24Stencil8 => 2, _ => 4 }
    }
    pub fn has_stencil(self) -> bool { self == Self::Depth24Stencil8 }
    pub fn is_depth(self) -> bool {
        matches!(self, Self::Depth24 | Self::Depth24Stencil8)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadStore { Load, Clear, DontCare, Store, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentState { Undefined, ColorRead, ColorWrite, DepthRead, DepthWrite, Present }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackBuffer { Left, Right }

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Create { name: String }, Free(FrameBufferHandle),
    Bind { fb: FrameBufferHandle, srgb: bool },
    BindLoadStore { fb: FrameBufferHandle },
    SubpassTransition { fb: FrameBufferHandle },
    Restore,
    Attach { fb: FrameBufferHandle, tex: TextureHandle, slot: i32 },
    Detach { fb: FrameBufferHandle, tex: TextureHandle },
    Clear { fb: FrameBufferHandle, color: bool, depth: bool, stencil: bool },
    ClearMulti { fb: FrameBufferHandle, count: usize },
    Read { fb: FrameBufferHandle, area: [i32; 4] },
    Blit { src: FrameBufferHandle, dst: FrameBufferHandle },
    DrawToScreen { x: i32, y: i32 },
}

#[derive(Clone, Debug)]
struct TextureInfo {
    format: TextureFormat, width: i32, height: i32, is_array: bool, layers: i32,
}
#[derive(Clone, Debug, Default)]
struct Attachment { tex: Option<TextureHandle>, mip: i32, layer: i32, face: i32 }

#[derive(Debug)]
struct FrameBufferState {
    name: String,
    attachments: Vec<Attachment>, // depth, depth-stencil, then 8 color
    width: i32, height: i32,
    viewport: [i32; 4],
    viewports: Vec<[i32; 4]>,
    py_ref: Option<u64>,
    pixels: Vec<[f64; 4]>, // CPU mirror of color slot 0
}
impl FrameBufferState {
    fn new(name: &str) -> Self {
        Self { name: name.into(), attachments: vec![Attachment::default(); 10],
            width: 0, height: 0, viewport: [0; 4], viewports: Vec::new(),
            py_ref: None, pixels: Vec::new() }
    }
}

#[derive(Debug, Default)]
pub struct FrameBufferManager {
    fbs: HashMap<FrameBufferHandle, FrameBufferState>,
    textures: HashMap<TextureHandle, TextureInfo>,
    next_fb: u32,
    active: Option<FrameBufferHandle>,
    back: Option<FrameBufferHandle>,
    stack: Vec<FrameBufferHandle>,
    pub actions: Vec<Action>,
}
impl FrameBufferManager {
    pub fn new() -> Self { Self { next_fb: 1, ..Default::default() } }
    pub fn register_texture(&mut self, tex: TextureHandle, format: TextureFormat,
                            width: i32, height: i32) {
        self.textures.insert(tex, TextureInfo {
            format, width, height, is_array: false, layers: 1 });
    }
    pub fn create(&mut self, name: &str) -> FrameBufferHandle {
        let handle = FrameBufferHandle(self.next_fb);
        self.next_fb += 1;
        self.fbs.insert(handle, FrameBufferState::new(name));
        self.actions.push(Action::Create { name: name.into() });
        handle
    }
    pub fn free(&mut self, fb: FrameBufferHandle) {
        if self.fbs.remove(&fb).is_some() {
            if self.active == Some(fb) { self.active = None; }
            self.stack.retain(|h| *h != fb);
            self.actions.push(Action::Free(fb));
        }
    }
    pub fn name(&self, fb: FrameBufferHandle) -> Option<&str> {
        self.fbs.get(&fb).map(|s| s.name.as_str())
    }
    pub fn bind(&mut self, fb: FrameBufferHandle) { self.bind_srgb(fb, true); }
    pub fn bind_no_srgb(&mut self, fb: FrameBufferHandle) { self.bind_srgb(fb, false); }
    fn bind_srgb(&mut self, fb: FrameBufferHandle, srgb: bool) {
        if self.fbs.contains_key(&fb) {
            self.active = Some(fb);
            self.actions.push(Action::Bind { fb, srgb });
        }
    }
    pub fn bind_loadstore(&mut self, fb: FrameBufferHandle, _actions: &[LoadStore]) {
        if self.fbs.contains_key(&fb) {
            self.active = Some(fb);
            self.actions.push(Action::BindLoadStore { fb });
        }
    }
    pub fn subpass_transition(&mut self, fb: FrameBufferHandle,
                              _depth: AttachmentState, _colors: &[AttachmentState]) {
        if self.fbs.contains_key(&fb) {
            self.actions.push(Action::SubpassTransition { fb });
        }
    }
    pub fn backbuffer_bind(&mut self, _which: BackBuffer) {
        if let Some(back) = self.back { self.bind(back); }
    }
    pub fn set_back(&mut self, fb: FrameBufferHandle) { self.back = Some(fb); }
    pub fn restore(&mut self) {
        self.active = self.back;
        self.actions.push(Action::Restore);
    }
    pub fn active_get(&self) -> Option<FrameBufferHandle> { self.active }
    pub fn back_get(&self) -> Option<FrameBufferHandle> { self.back }
    pub fn bound(&self, fb: FrameBufferHandle) -> bool { self.active == Some(fb) }
    pub fn push(&mut self, fb: FrameBufferHandle) {
        if let Some(active) = self.active { self.stack.push(active); }
        self.bind(fb);
    }
    pub fn pop(&mut self) -> Option<FrameBufferHandle> {
        let previous = self.stack.pop()?;
        self.bind(previous);
        Some(previous)
    }
    pub fn stack_level(&self) -> usize { self.stack.len() }

    fn slot_index(slot: i32) -> Option<usize> {
        if slot < 0 { Some(0) } else if slot < 8 { Some(2 + slot as usize) } else { None }
    }
    pub fn texture_attach(&mut self, fb: FrameBufferHandle, tex: TextureHandle,
                          slot: i32, mip: i32) -> bool {
        self.attach_ex(fb, tex, slot, mip, -1, -1)
    }
    pub fn texture_layer_attach(&mut self, fb: FrameBufferHandle, tex: TextureHandle,
                                slot: i32, layer: i32, mip: i32) -> bool {
        self.attach_ex(fb, tex, slot, mip, layer, -1)
    }
    pub fn texture_cubeface_attach(&mut self, fb: FrameBufferHandle, tex: TextureHandle,
                                   slot: i32, face: i32, mip: i32) -> bool {
        self.attach_ex(fb, tex, slot, mip, -1, face)
    }
    fn attach_ex(&mut self, fb: FrameBufferHandle, tex: TextureHandle, slot: i32,
                 mip: i32, layer: i32, face: i32) -> bool {
        let Some(index) = Self::slot_index(slot) else { return false };
        let Some(info) = self.textures.get(&tex).cloned() else { return false };
        let Some(state) = self.fbs.get_mut(&fb) else { return false };
        state.attachments[index] = Attachment { tex: Some(tex), mip, layer, face };
        state.width = (info.width >> mip.max(0)).max(1);
        state.height = (info.height >> mip.max(0)).max(1);
        state.viewport = [0, 0, state.width, state.height];
        if index == 2 {
            state.pixels = vec![[0.0; 4]; (state.width * state.height) as usize];
        }
        self.actions.push(Action::Attach { fb, tex, slot });
        true
    }
    pub fn texture_detach(&mut self, fb: FrameBufferHandle, tex: TextureHandle) {
        if let Some(state) = self.fbs.get_mut(&fb) {
            for attachment in &mut state.attachments {
                if attachment.tex == Some(tex) { *attachment = Attachment::default(); }
            }
            self.actions.push(Action::Detach { fb, tex });
        }
    }
    pub fn config_array(&mut self, fb: FrameBufferHandle, config: &[Option<TextureHandle>]) {
        // First entry is depth, remaining entries are color slots.
        for (i, tex) in config.iter().enumerate() {
            if let Some(tex) = tex {
                let slot = if i == 0 { -1 } else { i as i32 - 1 };
                self.texture_attach(fb, *tex, slot, 0);
            }
        }
    }
    pub fn default_size(&mut self, fb: FrameBufferHandle, width: i32, height: i32) {
        if let Some(state) = self.fbs.get_mut(&fb) {
            state.width = width; state.height = height;
            state.viewport = [0, 0, width, height];
            state.pixels = vec![[0.0; 4]; (width.max(0) * height.max(0)) as usize];
        }
    }
    pub fn extent(&self, fb: FrameBufferHandle) -> [i32; 2] {
        self.fbs.get(&fb).map(|s| [s.width, s.height]).unwrap_or([0, 0])
    }
    pub fn viewport_set(&mut self, fb: FrameBufferHandle, viewport: [i32; 4]) {
        if let Some(state) = self.fbs.get_mut(&fb) { state.viewport = viewport; }
    }
    pub fn multi_viewports_set(&mut self, fb: FrameBufferHandle, viewports: &[[i32; 4]]) {
        if let Some(state) = self.fbs.get_mut(&fb) {
            state.viewports = viewports.to_vec();
            if let Some(first) = viewports.first() { state.viewport = *first; }
        }
    }
    pub fn viewport_get(&self, fb: FrameBufferHandle) -> [i32; 4] {
        self.fbs.get(&fb).map(|s| s.viewport).unwrap_or([0; 4])
    }
    pub fn viewport_reset(&mut self, fb: FrameBufferHandle) {
        if let Some(state) = self.fbs.get_mut(&fb) {
            state.viewport = [0, 0, state.width, state.height];
        }
    }
    pub fn bits_per_pixel(&self, fb: FrameBufferHandle) -> u32 {
        let Some(state) = self.fbs.get(&fb) else { return 0 };
        state.attachments.iter()
            .filter_map(|a| a.tex)
            .filter_map(|tex| self.textures.get(&tex))
            .map(|info| info.format.bytes_per_pixel() * 8)
            .sum()
    }
    pub fn check_valid(&self, fb: FrameBufferHandle) -> Result<(), String> {
        let Some(state) = self.fbs.get(&fb) else { return Err("no such framebuffer".into()) };
        let mut size: Option<[i32; 2]> = None;
        for attachment in &state.attachments {
            if let Some(tex) = attachment.tex {
                let Some(info) = self.textures.get(&tex) else {
                    return Err("attachment texture is unknown".into());
                };
                let extent = [(info.width >> attachment.mip.max(0)).max(1),
                              (info.height >> attachment.mip.max(0)).max(1)];
                if let Some(expected) = size {
                    if expected != extent {
                        return Err("attachment sizes differ".into());
                    }
                } else { size = Some(extent); }
            }
        }
        Ok(())
    }
    pub fn clear(&mut self, fb: FrameBufferHandle, color: bool, depth: bool, stencil: bool,
                 clear_color: [f64; 4], _clear_depth: f32, _clear_stencil: u32) {
        if let Some(state) = self.fbs.get_mut(&fb) {
            if color {
                for pixel in &mut state.pixels { *pixel = clear_color; }
            }
            self.actions.push(Action::Clear { fb, color, depth, stencil });
        }
    }
    pub fn clear_color(&mut self, fb: FrameBufferHandle, color: [f64; 4]) {
        self.clear(fb, true, false, false, color, 0.0, 0);
    }
    pub fn clear_depth(&mut self, fb: FrameBufferHandle, depth: f32) {
        self.clear(fb, false, true, false, [0.0; 4], depth, 0);
    }
    pub fn clear_color_depth(&mut self, fb: FrameBufferHandle, color: [f64; 4], depth: f32) {
        self.clear(fb, true, true, false, color, depth, 0);
    }
    pub fn clear_stencil(&mut self, fb: FrameBufferHandle, stencil: u32) {
        self.clear(fb, false, false, true, [0.0; 4], 0.0, stencil);
    }
    pub fn multi_clear(&mut self, fb: FrameBufferHandle, colors: &[[f64; 4]]) {
        if let Some(first) = colors.first() { self.clear_color(fb, *first); }
        self.actions.push(Action::ClearMulti { fb, count: colors.len() });
    }
    pub fn read_color(&mut self, fb: FrameBufferHandle, x: i32, y: i32,
                      width: i32, height: i32) -> Vec<[f64; 4]> {
        self.actions.push(Action::Read { fb, area: [x, y, width, height] });
        let Some(state) = self.fbs.get(&fb) else { return Vec::new() };
        let mut out = Vec::new();
        for row in 0..height {
            for col in 0..width {
                let px = x + col;
                let py = y + row;
                if px >= 0 && py >= 0 && px < state.width && py < state.height {
                    out.push(state.pixels[(py * state.width + px) as usize]);
                } else { out.push([0.0; 4]); }
            }
        }
        out
    }
    pub fn blit(&mut self, src: FrameBufferHandle, dst: FrameBufferHandle) {
        let extent = self.extent(src);
        let pixels = self.read_color(src, 0, 0, extent[0], extent[1]);
        if let Some(state) = self.fbs.get_mut(&dst) {
            if state.pixels.len() == pixels.len() { state.pixels = pixels; }
        }
        self.actions.push(Action::Blit { src, dst });
    }
    pub fn py_reference_set(&mut self, fb: FrameBufferHandle, reference: Option<u64>) {
        if let Some(state) = self.fbs.get_mut(&fb) { state.py_ref = reference; }
    }
    pub fn py_reference_get(&self, fb: FrameBufferHandle) -> Option<u64> {
        self.fbs.get(&fb).and_then(|s| s.py_ref)
    }
}

#[derive(Debug, Clone)]
pub struct OffScreen {
    pub fb: FrameBufferHandle,
    pub color: TextureHandle,
    pub depth: Option<TextureHandle>,
    pub format: TextureFormat,
    pub width: i32,
    pub height: i32,
}
impl FrameBufferManager {
    pub fn offscreen_create(&mut self, width: i32, height: i32, format: TextureFormat,
                            with_depth: bool, color_tex: TextureHandle,
                            depth_tex: TextureHandle) -> OffScreen {
        self.register_texture(color_tex, format, width, height);
        let fb = self.create("offscreen");
        self.texture_attach(fb, color_tex, 0, 0);
        let depth = if with_depth {
            self.register_texture(depth_tex, TextureFormat::Depth24Stencil8, width, height);
            self.texture_attach(fb, depth_tex, -1, 0);
            Some(depth_tex)
        } else { None };
        OffScreen { fb, color: color_tex, depth, format, width, height }
    }
    pub fn offscreen_free(&mut self, offscreen: &OffScreen) { self.free(offscreen.fb); }
    pub fn offscreen_bind(&mut self, offscreen: &OffScreen, save: bool) {
        if save { self.push(offscreen.fb); } else { self.bind(offscreen.fb); }
    }
    pub fn offscreen_unbind(&mut self, restore: bool) {
        if restore { self.pop(); } else { self.restore(); }
    }
    pub fn offscreen_draw_to_screen(&mut self, _offscreen: &OffScreen, x: i32, y: i32) {
        self.actions.push(Action::DrawToScreen { x, y });
    }
    pub fn offscreen_read_color(&mut self, offscreen: &OffScreen) -> Vec<[f64; 4]> {
        self.read_color(offscreen.fb, 0, 0, offscreen.width, offscreen.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attach_clear_read() {
        let mut mgr = FrameBufferManager::new();
        let ofs = mgr.offscreen_create(2, 2, TextureFormat::Rgba8, true,
            TextureHandle(1), TextureHandle(2));
        assert!(mgr.check_valid(ofs.fb).is_ok());
        assert_eq!(mgr.bits_per_pixel(ofs.fb), 64);
        mgr.clear_color(ofs.fb, [1.0, 0.0, 0.0, 1.0]);
        let pixels = mgr.offscreen_read_color(&ofs);
        assert_eq!(pixels.len(), 4);
        assert_eq!(pixels[0], [1.0, 0.0, 0.0, 1.0]);
    }
    #[test]
    fn stack_push_pop() {
        let mut mgr = FrameBufferManager::new();
        let a = mgr.create("a");
        let b = mgr.create("b");
        mgr.bind(a);
        mgr.push(b);
        assert!(mgr.bound(b));
        assert_eq!(mgr.pop(), Some(a));
        assert!(mgr.bound(a));
    }
}

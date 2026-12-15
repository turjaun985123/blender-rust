//! Rust port of upstream Blender file `source/blender/gpu/dummy/dummy_framebuffer.hh`.
//! Upstream commit: 7d892b4e. No-op framebuffer that always validates.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/dummy/dummy_framebuffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub enum DummyFrameBufferAction {
    Bind { srgb: bool },
    Check,
    Clear { bits: u32, color: [f64; 4], depth: f32, stencil: u32 },
    ClearMulti { colors: Vec<[f64; 4]> },
    ClearAttachment { attachment_type: i32, color: [f64; 4] },
    AttachmentSetLoadStore { attachment_type: i32 },
    SubpassTransition { state_count: usize },
    Read { bits: u32, rect: [i32; 4] },
    BlitTo { bits: u32 },
}

#[derive(Clone, Debug)]
pub struct DummyFrameBuffer {
    pub name: String,
    pub actions: Vec<DummyFrameBufferAction>,
}
impl DummyFrameBuffer {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), actions: Vec::new() }
    }
    pub fn bind(&mut self, srgb: bool) {
        self.actions.push(DummyFrameBufferAction::Bind { srgb });
    }
    /// Always valid; the error buffer is left untouched.
    pub fn check(&mut self, _err_out: &mut [u8; 256]) -> bool {
        self.actions.push(DummyFrameBufferAction::Check);
        true
    }
    pub fn clear(&mut self, bits: u32, color: [f64; 4], depth: f32,
                 stencil: u32) {
        self.actions.push(DummyFrameBufferAction::Clear {
            bits, color, depth, stencil });
    }
    pub fn clear_multi(&mut self, colors: &[[f64; 4]]) {
        self.actions.push(DummyFrameBufferAction::ClearMulti {
            colors: colors.to_vec() });
    }
    pub fn clear_attachment(&mut self, attachment_type: i32, color: [f64; 4]) {
        self.actions.push(DummyFrameBufferAction::ClearAttachment {
            attachment_type, color });
    }
    pub fn attachment_set_loadstore_op(&mut self, attachment_type: i32) {
        self.actions.push(DummyFrameBufferAction::AttachmentSetLoadStore {
            attachment_type });
    }
    pub fn subpass_transition(&mut self, states: &[u8]) {
        self.actions.push(DummyFrameBufferAction::SubpassTransition {
            state_count: states.len() });
    }
    pub fn read(&mut self, bits: u32, _data_format: i32, rect: [i32; 4],
                _channels: i32, _slot: i32) {
        self.actions.push(DummyFrameBufferAction::Read { bits, rect });
    }
    pub fn blit_to(&mut self, bits: u32, _read_slot: i32, _write_slot: i32) {
        self.actions.push(DummyFrameBufferAction::BlitTo { bits });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn always_valid() {
        let mut fb = DummyFrameBuffer::new("DummyFramebuffer");
        let mut err = [0u8; 256];
        assert!(fb.check(&mut err));
        fb.bind(true);
        fb.clear(1, [0.0; 4], 1.0, 0);
        assert_eq!(fb.actions.len(), 3);
    }
}

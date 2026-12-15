//! Rust mirror of `source/blender/gpu/opengl/gl_immediate.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_immediate.hh";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

pub type GlUint = u32;
/// `DEFAULT_INTERNAL_BUFFER_SIZE`: 4 MiB streaming buffer.
pub const DEFAULT_INTERNAL_BUFFER_SIZE: usize = 4 * 1024 * 1024;

/// One of the two internal buffers. Two exist (strict / non-strict vertex
/// count) to avoid a huge driver slowdown (see #70922 upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImmediateBuffer {
    pub vbo_id: GlUint,
    pub buffer_offset: usize,
    pub buffer_size: usize,
}

/// Declaration mirror of `GLImmediate`; behaviour in the `.cc` mirror.
#[derive(Clone, Debug, Default)]
pub struct GlImmediateDecl {
    pub buffer: ImmediateBuffer,
    pub buffer_strict: ImmediateBuffer,
    pub bytes_mapped: usize,
    pub vao_id: GlUint,
    /// From the `Immediate` base: exact vertex count known up front.
    pub strict_vertex_len: bool,
}
impl GlImmediateDecl {
    pub fn active(&self) -> &ImmediateBuffer {
        if self.strict_vertex_len { &self.buffer_strict } else { &self.buffer }
    }
    pub fn active_mut(&mut self) -> &mut ImmediateBuffer {
        if self.strict_vertex_len { &mut self.buffer_strict } else { &mut self.buffer }
    }
    pub fn vbo_id(&self) -> GlUint { self.active().vbo_id }
    pub fn buffer_offset(&self) -> usize { self.active().buffer_offset }
    pub fn buffer_size(&self) -> usize { self.active().buffer_size }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_selects_strict_buffer() {
        let mut d = GlImmediateDecl::default();
        d.buffer.vbo_id = 1;
        d.buffer_strict.vbo_id = 2;
        assert_eq!(d.vbo_id(), 1);
        d.strict_vertex_len = true;
        assert_eq!(d.vbo_id(), 2);
        assert_eq!(DEFAULT_INTERNAL_BUFFER_SIZE, 4_194_304);
    }
}

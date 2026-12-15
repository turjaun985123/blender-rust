//! Rust mirror of `source/blender/gpu/opengl/gl_index_buffer.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_index_buffer.hh";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_UNSIGNED_SHORT: GlEnum = 0x1403;
pub const GL_UNSIGNED_INT: GlEnum = 0x1405;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuIndexBufType { #[default] U16, U32 }
impl GpuIndexBufType {
    pub fn byte_size(self) -> usize { match self { Self::U16 => 2, Self::U32 => 4 } }
    /// Primitive-restart sentinel for this index width.
    pub fn restart_index(self) -> GlUint {
        match self { Self::U16 => 0xFFFF, Self::U32 => 0xFFFF_FFFF }
    }
}
/// Mirror of `to_gl(GPUIndexBufType)`.
pub fn to_gl(t: GpuIndexBufType) -> GlEnum {
    match t { GpuIndexBufType::U32 => GL_UNSIGNED_INT, GpuIndexBufType::U16 => GL_UNSIGNED_SHORT }
}

/// One `IndexBufCopyRange`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexBufCopyRange {
    pub source_first_index: u32,
    pub dest_first_index: u32,
    pub index_len: u32,
}

/// Declaration mirror of `GLIndexBuf` (base-class state included as
/// stand-ins); behaviour in the `.cc` mirror.
#[derive(Clone, Debug, Default)]
pub struct GlIndexBufDecl {
    pub ibo_id: GlUint,
    pub index_type: GpuIndexBufType,
    pub index_start: u32,
    pub index_len: u32,
    pub is_subrange: bool,
    pub has_cpu_data: bool,
}
impl GlIndexBufDecl {
    /// `offset_ptr`: byte offset of `index_start + additional` indices,
    /// as passed to `glDrawElements` in place of a pointer.
    pub fn offset_ptr(&self, additional_vertex_offset: u32) -> usize {
        (additional_vertex_offset + self.index_start) as usize * self.index_type.byte_size()
    }
    pub fn restart_index(&self) -> GlUint { self.index_type.restart_index() }
    pub fn size_get(&self) -> usize { self.index_len as usize * self.index_type.byte_size() }
    /// `strip_restart_indices` is a no-op on OpenGL (fixed-index restart).
    pub fn strip_restart_indices(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets_and_restart() {
        let mut b = GlIndexBufDecl::default();
        b.index_start = 3;
        assert_eq!(b.offset_ptr(2), 10);
        assert_eq!(b.restart_index(), 0xFFFF);
        b.index_type = GpuIndexBufType::U32;
        assert_eq!(b.offset_ptr(2), 20);
        assert_eq!(b.restart_index(), 0xFFFF_FFFF);
        assert_eq!(to_gl(GpuIndexBufType::U32), GL_UNSIGNED_INT);
    }
}

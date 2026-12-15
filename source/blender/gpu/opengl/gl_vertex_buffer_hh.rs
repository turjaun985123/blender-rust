//! Rust mirror of `source/blender/gpu/opengl/gl_vertex_buffer.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_vertex_buffer.hh";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_STREAM_DRAW: GlEnum = 0x88E0;
pub const GL_DYNAMIC_DRAW: GlEnum = 0x88E8;
pub const GL_STATIC_DRAW: GlEnum = 0x88E4;
pub const GL_BYTE: GlEnum = 0x1400;
pub const GL_UNSIGNED_BYTE: GlEnum = 0x1401;
pub const GL_SHORT: GlEnum = 0x1402;
pub const GL_UNSIGNED_SHORT: GlEnum = 0x1403;
pub const GL_INT: GlEnum = 0x1404;
pub const GL_UNSIGNED_INT: GlEnum = 0x1405;
pub const GL_FLOAT: GlEnum = 0x1406;
pub const GL_INT_2_10_10_10_REV: GlEnum = 0x8D9F;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuUsageType { #[default] Stream, Dynamic, Static, DeviceOnly }
/// Mirror of `to_gl(GPUUsageType)`.
pub fn usage_to_gl(t: GpuUsageType) -> GlEnum {
    match t {
        GpuUsageType::Stream => GL_STREAM_DRAW,
        GpuUsageType::Dynamic => GL_DYNAMIC_DRAW,
        GpuUsageType::Static | GpuUsageType::DeviceOnly => GL_STATIC_DRAW,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuVertCompType {
    #[default] I8, U8, I16, U16, I32, U32, F32, I10,
}
/// Mirror of `to_gl(GPUVertCompType)`.
pub fn comp_type_to_gl(t: GpuVertCompType) -> GlEnum {
    match t {
        GpuVertCompType::I8 => GL_BYTE,
        GpuVertCompType::U8 => GL_UNSIGNED_BYTE,
        GpuVertCompType::I16 => GL_SHORT,
        GpuVertCompType::U16 => GL_UNSIGNED_SHORT,
        GpuVertCompType::I32 => GL_INT,
        GpuVertCompType::U32 => GL_UNSIGNED_INT,
        GpuVertCompType::F32 => GL_FLOAT,
        GpuVertCompType::I10 => GL_INT_2_10_10_10_REV,
    }
}

/// One `VertBufCopyRange`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertBufCopyRange {
    pub source_first_vertex: u32,
    pub dest_first_vertex: u32,
    pub vertex_len: u32,
}

/// Declaration mirror of `GLVertBuf`; behaviour in the `.cc` mirror.
#[derive(Clone, Debug, Default)]
pub struct GlVertBufDecl {
    /// Immutable after first upload.
    pub vbo_id: GlUint,
    /// Buffer-texture view, created on first use.
    pub buffer_texture: Option<GlUint>,
    /// Wrapped handle: not owned, must not be freed.
    pub is_wrapper: bool,
    /// Size on the GPU.
    pub vbo_size: usize,
    pub usage: GpuUsageType,
    pub vertex_len: u32,
    pub stride: u32,
}
impl GlVertBufDecl {
    pub fn size_used(&self) -> usize { self.vertex_len as usize * self.stride as usize }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversions() {
        assert_eq!(usage_to_gl(GpuUsageType::DeviceOnly), GL_STATIC_DRAW);
        assert_eq!(usage_to_gl(GpuUsageType::Stream), 0x88E0);
        assert_eq!(comp_type_to_gl(GpuVertCompType::I10), 0x8D9F);
        assert_eq!(comp_type_to_gl(GpuVertCompType::F32), GL_FLOAT);
    }
}

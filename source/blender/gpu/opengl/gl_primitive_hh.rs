//! Rust mirror of `source/blender/gpu/opengl/gl_primitive.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_primitive.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

/// OpenGL enum value (`GLenum`).
pub type GlEnum = u32;
pub const GL_POINTS: GlEnum = 0x0000;
pub const GL_LINES: GlEnum = 0x0001;
pub const GL_LINE_LOOP: GlEnum = 0x0002;
pub const GL_LINE_STRIP: GlEnum = 0x0003;
pub const GL_TRIANGLES: GlEnum = 0x0004;
pub const GL_TRIANGLE_STRIP: GlEnum = 0x0005;
pub const GL_TRIANGLE_FAN: GlEnum = 0x0006;
pub const GL_LINES_ADJACENCY: GlEnum = 0x000A;
pub const GL_LINE_STRIP_ADJACENCY: GlEnum = 0x000B;
pub const GL_TRIANGLES_ADJACENCY: GlEnum = 0x000C;

/// Blender primitive kinds (`GPUPrimType`), in upstream declaration order
/// as far as this header distinguishes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuPrimType {
    #[default]
    None,
    Points,
    Lines,
    LineStrip,
    LineLoop,
    Tris,
    TriStrip,
    TriFan,
    LinesAdj,
    LineStripAdj,
    TrisAdj,
}
impl GpuPrimType {
    /// Vertices consumed by one primitive, where fixed; strips/fans/loops
    /// are open-ended and return `None`.
    pub fn fixed_vertex_count(self) -> Option<u32> {
        match self {
            Self::Points => Some(1),
            Self::Lines => Some(2),
            Self::Tris => Some(3),
            Self::LinesAdj => Some(4),
            Self::TrisAdj => Some(6),
            _ => None,
        }
    }
    pub fn is_adjacency(self) -> bool {
        matches!(self, Self::LinesAdj | Self::LineStripAdj | Self::TrisAdj)
    }
}

/// Mirror of the header's `to_gl(GPUPrimType)`. Upstream asserts the type
/// is not `GPU_PRIM_NONE` and falls through to `GL_POINTS` by default;
/// both behaviours are kept (debug assert + default arm).
pub fn to_gl(prim_type: GpuPrimType) -> GlEnum {
    debug_assert!(prim_type != GpuPrimType::None);
    match prim_type {
        GpuPrimType::Lines => GL_LINES,
        GpuPrimType::LineStrip => GL_LINE_STRIP,
        GpuPrimType::LineLoop => GL_LINE_LOOP,
        GpuPrimType::Tris => GL_TRIANGLES,
        GpuPrimType::TriStrip => GL_TRIANGLE_STRIP,
        GpuPrimType::TriFan => GL_TRIANGLE_FAN,
        GpuPrimType::LinesAdj => GL_LINES_ADJACENCY,
        GpuPrimType::LineStripAdj => GL_LINE_STRIP_ADJACENCY,
        GpuPrimType::TrisAdj => GL_TRIANGLES_ADJACENCY,
        GpuPrimType::None | GpuPrimType::Points => GL_POINTS,
    }
}

/// Inverse mapping, for completeness of the stand-in layer.
pub fn from_gl(gl: GlEnum) -> Option<GpuPrimType> {
    Some(match gl {
        GL_POINTS => GpuPrimType::Points,
        GL_LINES => GpuPrimType::Lines,
        GL_LINE_STRIP => GpuPrimType::LineStrip,
        GL_LINE_LOOP => GpuPrimType::LineLoop,
        GL_TRIANGLES => GpuPrimType::Tris,
        GL_TRIANGLE_STRIP => GpuPrimType::TriStrip,
        GL_TRIANGLE_FAN => GpuPrimType::TriFan,
        GL_LINES_ADJACENCY => GpuPrimType::LinesAdj,
        GL_LINE_STRIP_ADJACENCY => GpuPrimType::LineStripAdj,
        GL_TRIANGLES_ADJACENCY => GpuPrimType::TrisAdj,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_is_bijective_over_real_prims() {
        for p in [GpuPrimType::Points, GpuPrimType::Lines, GpuPrimType::LineStrip,
                  GpuPrimType::LineLoop, GpuPrimType::Tris, GpuPrimType::TriStrip,
                  GpuPrimType::TriFan, GpuPrimType::LinesAdj,
                  GpuPrimType::LineStripAdj, GpuPrimType::TrisAdj] {
            assert_eq!(from_gl(to_gl(p)), Some(p));
        }
        assert_eq!(to_gl(GpuPrimType::Tris), 0x0004);
        assert_eq!(GpuPrimType::TrisAdj.fixed_vertex_count(), Some(6));
        assert!(GpuPrimType::LinesAdj.is_adjacency());
    }
}

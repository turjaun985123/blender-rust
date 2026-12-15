//! Rust port of upstream Blender file `source/blender/gpu/GPU_primitive.hh`.
//! Upstream commit: 7d892b4e. Primitive types, classes, primitive counting and restart compatibility.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_primitive.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 124;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum PrimType {
    #[default]
    Points = 0, Lines, Tris, LineStrip, LineLoop, TriStrip, TriFan,
    LinesAdj, TrisAdj, LineStripAdj, None,
}
impl PrimType {
    pub fn class(self) -> PrimClass {
        match self {
            Self::Points => PrimClass::POINT,
            Self::Lines | Self::LineStrip | Self::LineLoop
            | Self::LinesAdj | Self::LineStripAdj => PrimClass::LINE,
            Self::Tris | Self::TriStrip | Self::TriFan | Self::TrisAdj => {
                PrimClass::SURFACE
            }
            Self::None => PrimClass::NONE,
        }
    }
    /// Restart indices only make sense for strip/loop topologies.
    pub fn is_restart_compatible(self) -> bool {
        matches!(self, Self::LineStrip | Self::LineLoop | Self::TriStrip
                 | Self::TriFan | Self::LineStripAdj)
    }
    /// Vertices per primitive where fixed; `None` for strips/fans.
    pub fn vertices_per_primitive(self) -> Option<u32> {
        match self {
            Self::Points => Some(1),
            Self::Lines => Some(2),
            Self::Tris => Some(3),
            Self::LinesAdj => Some(4),
            Self::TrisAdj => Some(6),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrimClass(pub u32);
impl PrimClass {
    pub const NONE: Self = Self(0);
    pub const POINT: Self = Self(1 << 0);
    pub const LINE: Self = Self(1 << 1);
    pub const SURFACE: Self = Self(1 << 2);
    pub const ANY: Self = Self(Self::POINT.0 | Self::LINE.0 | Self::SURFACE.0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl std::ops::BitOr for PrimClass {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

/// Number of primitives formed by `vertex_len` vertices. Mirrors the
/// upstream arithmetic, including saturating behaviour for degenerate
/// strips (upstream asserts; the mirror returns 0 instead of wrapping).
pub fn prim_count_from_type(vertex_len: u32, prim_type: PrimType) -> u32 {
    if vertex_len == 0 { return 0; }
    match prim_type {
        PrimType::Points => vertex_len,
        PrimType::Lines => vertex_len / 2,
        PrimType::LineStrip => vertex_len.saturating_sub(1),
        PrimType::LineLoop => vertex_len,
        PrimType::LinesAdj => vertex_len / 4,
        PrimType::LineStripAdj => vertex_len.saturating_sub(2),
        PrimType::Tris => vertex_len / 3,
        PrimType::TriStrip | PrimType::TriFan => vertex_len.saturating_sub(2),
        PrimType::TrisAdj => vertex_len / 6,
        PrimType::None => 0,
    }
}
pub fn is_restart_compatible(prim_type: PrimType) -> bool {
    prim_type.is_restart_compatible()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() {
        assert_eq!(prim_count_from_type(0, PrimType::Tris), 0);
        assert_eq!(prim_count_from_type(9, PrimType::Tris), 3);
        assert_eq!(prim_count_from_type(5, PrimType::TriStrip), 3);
        assert_eq!(prim_count_from_type(5, PrimType::LineLoop), 5);
        assert_eq!(prim_count_from_type(12, PrimType::TrisAdj), 2);
        assert!(is_restart_compatible(PrimType::TriFan));
        assert!(!is_restart_compatible(PrimType::Tris));
        assert_eq!(PrimType::LinesAdj.class(), PrimClass::LINE);
    }
}

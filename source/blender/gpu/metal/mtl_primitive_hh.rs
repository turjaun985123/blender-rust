//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_primitive.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_primitive.hh";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

//! Primitive-type translation between the GPU abstraction and Metal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPrimType { None, Points, Lines, LineStrip, LineLoop, LinesAdj,
    LineStripAdj, Tris, TriStrip, TriFan, TrisAdj }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlPrimitiveType { Point, Line, LineStrip, Triangle, TriangleStrip }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlPrimitiveTopologyClass { Unspecified, Point, Line, Triangle }

pub fn mtl_prim_type_to_topology_class(p: MtlPrimitiveType) -> MtlPrimitiveTopologyClass {
    use MtlPrimitiveType as M; use MtlPrimitiveTopologyClass as C;
    match p { M::Point => C::Point, M::Line | M::LineStrip => C::Line,
        M::Triangle | M::TriangleStrip => C::Triangle }
}
pub fn gpu_prim_type_to_metal(p: GpuPrimType) -> MtlPrimitiveType {
    use GpuPrimType as G; use MtlPrimitiveType as M;
    match p { G::Points | G::None => M::Point, G::Lines | G::LinesAdj => M::Line,
        G::LineStrip | G::LineStripAdj | G::LineLoop => M::LineStrip,
        G::Tris | G::TriFan | G::TrisAdj => M::Triangle, G::TriStrip => M::TriangleStrip }
}
/// Only line loops and triangle fans need index-buffer emulation.
pub fn mtl_needs_topology_emulation(p: GpuPrimType) -> bool {
    debug_assert!(p != GpuPrimType::None);
    matches!(p, GpuPrimType::LineLoop | GpuPrimType::TriFan)
}
pub fn mtl_vertex_count_fits_primitive_type(count: u32, p: MtlPrimitiveType) -> bool {
    use MtlPrimitiveType as M;
    if count == 0 { return false; }
    match p { M::LineStrip => count > 1, M::Line => count % 2 == 0,
        M::Point => count > 0, M::Triangle => count % 3 == 0,
        M::TriangleStrip => count > 2 }
}
/// Adjacency primitives lose their adjacency vertices on Metal.
pub fn gpu_prim_has_adjacency(p: GpuPrimType) -> bool {
    matches!(p, GpuPrimType::LinesAdj | GpuPrimType::LineStripAdj | GpuPrimType::TrisAdj)
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn translations() {
        assert_eq!(gpu_prim_type_to_metal(GpuPrimType::TriFan), MtlPrimitiveType::Triangle);
        assert_eq!(gpu_prim_type_to_metal(GpuPrimType::LineLoop), MtlPrimitiveType::LineStrip);
        assert_eq!(mtl_prim_type_to_topology_class(MtlPrimitiveType::LineStrip),
            MtlPrimitiveTopologyClass::Line);
        assert!(mtl_needs_topology_emulation(GpuPrimType::TriFan));
        assert!(!mtl_needs_topology_emulation(GpuPrimType::Tris));
    }
    #[test] fn counts() {
        assert!(!mtl_vertex_count_fits_primitive_type(0, MtlPrimitiveType::Point));
        assert!(mtl_vertex_count_fits_primitive_type(6, MtlPrimitiveType::Triangle));
        assert!(!mtl_vertex_count_fits_primitive_type(5, MtlPrimitiveType::Triangle));
        assert!(!mtl_vertex_count_fits_primitive_type(2, MtlPrimitiveType::TriangleStrip));
        assert!(mtl_vertex_count_fits_primitive_type(3, MtlPrimitiveType::TriangleStrip));
    }
}

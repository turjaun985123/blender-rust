//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_index_buffer.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_index_buffer.hh";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written";

//! Index buffer declaration: primary buffer, optional optimized buffer
//! (triangle-strip/fan emulation), SSBO wrapper and restart stripping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPrimType { None, Points, Lines, LineStrip, LineLoop, LinesAdj,
    LineStripAdj, Tris, TriStrip, TriFan, TrisAdj }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuIndexBufType { U16, U32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlIndexType { UInt16, UInt32 }
impl MtlIndexType { pub fn byte_size(self) -> u64 {
    match self { Self::UInt16 => 2, Self::UInt32 => 4 } } }
pub const RESTART_INDEX_U32: u32 = 0xFFFF_FFFF;
pub const RESTART_INDEX_U16: u32 = 0xFFFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexBufCopyRange { pub src_start: u32, pub dst_start: u32, pub len: u32 }

#[derive(Clone, Debug)]
pub struct MtlIndexBuf {
    pub ibo: u64, pub alloc_size: u64,
    pub ssbo_wrapper: u64,
    pub point_restarts_stripped: bool,
    pub optimized_primitive_type: GpuPrimType,
    pub optimized_ibo: u64,
    pub emulated_v_count: u32,
    pub can_optimize: bool,
    pub index_type: GpuIndexBufType,
    pub index_count: u32,
    pub prim_type: GpuPrimType,
    pub data: Vec<u32>, // CPU mirror of uploaded indices
}
impl MtlIndexBuf {
    pub fn new(index_type: GpuIndexBufType, index_count: u32) -> Self { Self {
        ibo: 0, alloc_size: 0, ssbo_wrapper: 0, point_restarts_stripped: false,
        optimized_primitive_type: GpuPrimType::None, optimized_ibo: 0,
        emulated_v_count: 0, can_optimize: true, index_type, index_count,
        prim_type: GpuPrimType::Tris, data: vec![0; index_count as usize] } }
    pub fn gpu_index_type_to_metal(t: GpuIndexBufType) -> MtlIndexType {
        if t == GpuIndexBufType::U16 { MtlIndexType::UInt16 } else { MtlIndexType::UInt32 }
    }
    pub fn restart_index(&self) -> u32 {
        match self.index_type { GpuIndexBufType::U16 => RESTART_INDEX_U16,
                                GpuIndexBufType::U32 => RESTART_INDEX_U32 }
    }
    pub fn flag_can_optimize(&mut self, can: bool) { self.can_optimize = can; }
    pub fn byte_size(&self) -> u64 {
        self.index_count as u64 * Self::gpu_index_type_to_metal(self.index_type).byte_size() }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn type_mapping() {
        assert_eq!(MtlIndexBuf::gpu_index_type_to_metal(GpuIndexBufType::U16),
            MtlIndexType::UInt16);
        let b = MtlIndexBuf::new(GpuIndexBufType::U32, 12);
        assert_eq!(b.byte_size(), 48); assert_eq!(b.restart_index(), u32::MAX);
    }
}

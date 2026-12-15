//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_query.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_query.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

//! Occlusion query pool declaration: type, issued count, visibility mode
//! and the result buffers (one stand-in handle per chunk).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuQueryType { Occlusion, TimeElapsed }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlVisibilityResultMode { Disabled, Boolean, Counting }
impl MtlVisibilityResultMode {
    pub fn from_query_type(t: GpuQueryType) -> Self {
        match t { GpuQueryType::Occlusion => Self::Counting,
                  GpuQueryType::TimeElapsed => Self::Boolean }
    }
}
pub const QUERIES_PER_BUFFER: u32 = 1024;
pub const RESULT_BYTES_PER_QUERY: u64 = 8; // visibility results are u64

#[derive(Clone, Debug)]
pub struct MtlQueryPool {
    pub query_issued: u32,
    pub query_type: GpuQueryType,
    pub initialized: bool,
    pub mtl_type: MtlVisibilityResultMode,
    pub buffers: Vec<u64>,
}
impl MtlQueryPool {
    pub fn new() -> Self { Self { query_issued: 0, query_type: GpuQueryType::Occlusion,
        initialized: false, mtl_type: MtlVisibilityResultMode::Disabled, buffers: Vec::new() } }
    pub fn buffer_count_for(queries: u32) -> u32 {
        queries.div_ceil(QUERIES_PER_BUFFER)
    }
    pub fn result_offset(query_index: u32) -> u64 {
        (query_index % QUERIES_PER_BUFFER) as u64 * RESULT_BYTES_PER_QUERY
    }
}
impl Default for MtlQueryPool { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn chunking() {
        assert_eq!(MtlQueryPool::buffer_count_for(0), 0);
        assert_eq!(MtlQueryPool::buffer_count_for(1025), 2);
        assert_eq!(MtlQueryPool::result_offset(1024), 0);
        assert_eq!(MtlVisibilityResultMode::from_query_type(GpuQueryType::Occlusion),
            MtlVisibilityResultMode::Counting);
    }
}

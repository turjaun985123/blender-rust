//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_query.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_query.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Query types (VkQueryType values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QueryType {
    #[default] Occlusion = 0,
    PipelineStatistics = 1,
    Timestamp = 2,
}

/// Occlusion/timestamp query pool, chunked into sub-pools.
#[derive(Debug)]
pub struct VkQueryPool {
    pub query_chunk_len: u32,
    pub pools: Vec<u64>,
    pub query_type: QueryType,
    pub queries_issued: u32,
    pub results: Vec<u32>,
    next_handle: u64,
}
impl Default for VkQueryPool {
    fn default() -> Self {
        Self {
            query_chunk_len: 256, pools: Vec::new(), query_type: QueryType::Occlusion,
            queries_issued: 0, results: Vec::new(), next_handle: 1,
        }
    }
}
impl VkQueryPool {
    pub fn init(&mut self, query_type: QueryType) {
        self.query_type = query_type;
        self.queries_issued = 0;
        self.results.clear();
    }
    fn ensure_pool(&mut self) {
        let needed = (self.queries_issued / self.query_chunk_len) as usize + 1;
        while self.pools.len() < needed {
            self.pools.push(self.next_handle);
            self.next_handle += 1;
        }
    }
    pub fn query_index_in_pool(&self) -> u32 {
        self.queries_issued % self.query_chunk_len
    }
    /// Begin a query; returns (pool handle, index in pool).
    pub fn begin_query(&mut self) -> (u64, u32) {
        self.ensure_pool();
        let pool = *self.pools.last().unwrap_or(&0);
        (pool, self.query_index_in_pool())
    }
    pub fn end_query(&mut self, result: u32) {
        self.results.push(result);
        self.queries_issued += 1;
    }
    pub fn get_occlusion_result(&self, out: &mut [u32]) {
        let n = out.len().min(self.results.len());
        out[..n].copy_from_slice(&self.results[..n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunking() {
        let mut pool = VkQueryPool::default();
        pool.init(QueryType::Occlusion);
        for i in 0..300u32 {
            pool.begin_query();
            pool.end_query(i);
        }
        assert_eq!(pool.pools.len(), 2);
        assert_eq!(pool.query_index_in_pool(), 44);
        let mut out = [0u32; 3];
        pool.get_occlusion_result(&mut out);
        assert_eq!(out, [0, 1, 2]);
    }
}

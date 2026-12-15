//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_query.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_query.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 121;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: query pool creation/results modelled; no vkCmdBeginQuery or result fetch";

pub const QUERY_CHUNK_LEN: u32 = 256;

/// Implementation-side query pool with result availability.
#[derive(Debug, Default)]
pub struct QueryPoolImpl {
    pub pools: Vec<u64>,
    pub query_type: u32,
    pub queries_issued: u32,
    pub results: Vec<u64>,
    pub available: Vec<bool>,
    next_handle: u64,
}
impl QueryPoolImpl {
    pub fn new() -> Self { Self { next_handle: 1, ..Self::default() } }
    pub fn init(&mut self, query_type: u32) {
        self.query_type = query_type;
        self.queries_issued = 0;
        self.results.clear();
        self.available.clear();
    }
    pub fn begin_query(&mut self) -> (u64, u32) {
        let pool_index = (self.queries_issued / QUERY_CHUNK_LEN) as usize;
        while self.pools.len() <= pool_index {
            self.pools.push(self.next_handle);
            self.next_handle += 1;
        }
        (self.pools[pool_index], self.queries_issued % QUERY_CHUNK_LEN)
    }
    pub fn end_query(&mut self) {
        self.results.push(0);
        self.available.push(false);
        self.queries_issued += 1;
    }
    pub fn set_result(&mut self, index: usize, value: u64) {
        if index < self.results.len() {
            self.results[index] = value;
            self.available[index] = true;
        }
    }
    pub fn get_occlusion_result(&self, out: &mut [u32]) -> usize {
        let mut written = 0;
        for (i, slot) in out.iter_mut().enumerate() {
            if i >= self.results.len() { break; }
            *slot = self.results[i].min(u32::MAX as u64) as u32;
            written += 1;
        }
        written
    }
    pub fn deinit(&mut self) {
        self.pools.clear();
        self.results.clear();
        self.available.clear();
        self.queries_issued = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn results() {
        let mut pool = QueryPoolImpl::new();
        pool.init(0);
        pool.begin_query(); pool.end_query();
        pool.begin_query(); pool.end_query();
        pool.set_result(1, 12345);
        let mut out = [0u32; 2];
        assert_eq!(pool.get_occlusion_result(&mut out), 2);
        assert_eq!(out, [0, 12345]);
    }
}

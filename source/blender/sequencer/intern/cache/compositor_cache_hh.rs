//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/compositor_cache.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: StaticCacheManager/GPU secondary context as state.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/compositor_cache.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResultPrecision { #[default] Half, Full }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuSecondaryContextData {
    pub ghost_context_id: Option<u64>,
    pub is_main_thread: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StaticCacheManager {
    pub entries: usize,
    pub freed_count: usize,
}
impl StaticCacheManager {
    pub fn free(&mut self) {
        self.entries = 0;
        self.freed_count += 1;
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompositorCache {
    pub cache_manager: StaticCacheManager,
    pub last_evaluation_used_gpu: bool,
    pub last_evaluation_precision: ResultPrecision,
    pub secondary_gpu_context: GpuSecondaryContextData,
}
impl CompositorCache {
    pub fn get_cache_manager(&mut self) -> &mut StaticCacheManager {
        &mut self.cache_manager
    }
    pub fn recreate_if_needed(&mut self, gpu: bool, precision: ResultPrecision,
                              gpu_context: GpuSecondaryContextData) {
        self.secondary_gpu_context = if gpu { gpu_context }
                                     else { GpuSecondaryContextData::default() };
        if self.last_evaluation_used_gpu == gpu
            && self.last_evaluation_precision == precision {
            return;
        }
        self.cache_manager.free();
        self.last_evaluation_used_gpu = gpu;
        self.last_evaluation_precision = precision;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recreate_only_on_change() {
        let mut cache = CompositorCache::default();
        cache.cache_manager.entries = 3;
        cache.recreate_if_needed(false, ResultPrecision::Half, Default::default());
        assert_eq!(cache.cache_manager.entries, 3);
        cache.recreate_if_needed(true, ResultPrecision::Half, Default::default());
        assert_eq!(cache.cache_manager.entries, 0);
    }
}

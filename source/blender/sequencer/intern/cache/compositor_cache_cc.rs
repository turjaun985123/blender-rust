//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/compositor_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: GPU context activation on destruction modelled as state flags.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/compositor_cache.cc";
pub const ORIGINAL_LINES: u32 = 60;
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
    pub context_activations: usize,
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
    pub destroyed: bool,
}
impl CompositorCache {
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
    /// Destructor: re-activate the evaluation GPU context (main or
    /// secondary) before freeing cached GPU resources.
    pub fn destroy(&mut self, is_main_thread: bool) {
        if self.last_evaluation_used_gpu {
            debug_assert!(is_main_thread
                          || self.secondary_gpu_context.ghost_context_id.is_some());
            self.cache_manager.context_activations += 1;
        }
        self.cache_manager.free();
        self.destroyed = true;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn destroy_activates_context() {
        let mut cache = CompositorCache::default();
        cache.recreate_if_needed(true, ResultPrecision::Full,
            GpuSecondaryContextData { ghost_context_id: Some(1), is_main_thread: false });
        cache.destroy(false);
        assert!(cache.destroyed);
        assert_eq!(cache.cache_manager.context_activations, 1);
    }
}

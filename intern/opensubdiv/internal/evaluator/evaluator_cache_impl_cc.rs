//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/evaluator_cache_impl.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/evaluator_cache_impl.cc";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: GpuEvalOutput::EvaluatorCache type is a stand-in; GPU-only creation logic ported";

//! Cache impl: only the GPU evaluator gets a cache; CPU returns nullptr.
//! Destructor deletes the GPU evaluator cache.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivEvaluator { Cpu = 0, Gpu = 1 }

#[derive(Clone, Debug, Default)]
pub struct GpuEvaluatorCache { pub num_cached_evaluators: usize }

#[derive(Debug, Default)]
pub struct OpenSubdivEvaluatorCacheImpl {
    pub eval_cache: Option<Box<GpuEvaluatorCache>>,
}
impl OpenSubdivEvaluatorCacheImpl {
    pub fn new() -> Self { Self::default() }
    // ~OpenSubdiv_EvaluatorCacheImpl deletes eval_cache: Drop does that.
}

pub fn open_subdiv_create_evaluator_cache_internal(
    evaluator_type: OpenSubdivEvaluator) -> Option<Box<OpenSubdivEvaluatorCacheImpl>> {
    if evaluator_type != OpenSubdivEvaluator::Gpu {
        return None;
    }
    let mut cache = Box::new(OpenSubdivEvaluatorCacheImpl::new());
    cache.eval_cache = Some(Box::new(GpuEvaluatorCache::default()));
    Some(cache)
}

pub fn open_subdiv_delete_evaluator_cache_internal(
    cache: Option<Box<OpenSubdivEvaluatorCacheImpl>>) {
    drop(cache); // delete nullptr is a no-op upstream too
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gpu_only() {
        assert!(open_subdiv_create_evaluator_cache_internal(OpenSubdivEvaluator::Cpu).is_none());
        let cache = open_subdiv_create_evaluator_cache_internal(OpenSubdivEvaluator::Gpu);
        assert!(cache.unwrap().eval_cache.is_some());
        open_subdiv_delete_evaluator_cache_internal(None);
    }
}

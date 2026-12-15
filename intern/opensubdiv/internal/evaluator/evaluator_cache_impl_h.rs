//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/evaluator_cache_impl.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/evaluator_cache_impl.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

//! OpenSubdiv_EvaluatorCacheImpl declaration: opaque eval_cache pointer
//! (GpuEvalOutput::EvaluatorCache) with guarded allocation.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivEvaluator { Cpu = 0, Gpu = 1 }

/// GpuEvalOutput::EvaluatorCache stand-in.
#[derive(Clone, Debug, Default)]
pub struct GpuEvaluatorCache { pub num_cached_evaluators: usize }

#[derive(Debug, Default)]
pub struct OpenSubdivEvaluatorCacheImpl {
    /// void* eval_cache upstream.
    pub eval_cache: Option<Box<GpuEvaluatorCache>>,
}
impl OpenSubdivEvaluatorCacheImpl {
    pub fn new() -> Self { Self::default() }
    pub const ALLOC_TAG: &'static str = "OpenSubdiv_EvaluatorCacheImpl";
}

pub fn open_subdiv_create_evaluator_cache_internal(
    evaluator_type: OpenSubdivEvaluator) -> Option<Box<OpenSubdivEvaluatorCacheImpl>> {
    // Definition mirrors evaluator_cache_impl_cc: GPU evaluator only.
    if evaluator_type != OpenSubdivEvaluator::Gpu { return None; }
    let mut cache = Box::new(OpenSubdivEvaluatorCacheImpl::new());
    cache.eval_cache = Some(Box::new(GpuEvaluatorCache::default()));
    Some(cache)
}
pub fn open_subdiv_delete_evaluator_cache_internal(
    cache: Option<Box<OpenSubdivEvaluatorCacheImpl>>) { drop(cache); }

#[cfg(test)]
mod tests {
    #[test]
    fn alloc_tag() {
        assert_eq!(super::OpenSubdivEvaluatorCacheImpl::ALLOC_TAG,
                   "OpenSubdiv_EvaluatorCacheImpl");
    }
}

//! Rust port of upstream Blender file `intern/opensubdiv/stub/opensubdiv_evaluator_stub.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/stub/opensubdiv_evaluator_stub.cc";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

//! Evaluator stub when WITH_OPENSUBDIV is off: no cache, no GLSL source.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivEvaluator { Cpu = 0, Gpu = 1 }

#[derive(Debug, Default)]
pub struct OpenSubdivEvaluatorCache { pub impl_is_none: bool }

pub fn open_subdiv_create_evaluator_cache(
    _evaluator_type: OpenSubdivEvaluator) -> Option<Box<OpenSubdivEvaluatorCache>> {
    None // nullptr upstream
}
pub fn open_subdiv_delete_evaluator_cache(_cache: Option<Box<OpenSubdivEvaluatorCache>>) {}
/// Not thread-safe upstream; stub returns nullptr.
pub fn open_subdiv_get_glsl_patch_basis_source() -> Option<&'static str> { None }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stub_returns_none() {
        assert!(open_subdiv_create_evaluator_cache(OpenSubdivEvaluator::Gpu).is_none());
        assert!(open_subdiv_get_glsl_patch_basis_source().is_none());
        open_subdiv_delete_evaluator_cache(None);
    }
}

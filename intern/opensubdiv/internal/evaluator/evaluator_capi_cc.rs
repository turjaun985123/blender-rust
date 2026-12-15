//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/evaluator_capi.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/evaluator_capi.cc";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written-partial: OpenSubdiv MTLPatchShaderSource/GLSLPatchShaderSource::GetPatchBasisShaderSource and MEM_new/MEM_delete are stand-ins; prefix defines and cache wrapping ported";

//! Evaluator-cache C-API and GLSL patch-basis source assembly.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivEvaluator { Cpu = 0, Gpu = 1 }

#[derive(Debug, Default)]
pub struct OpenSubdivEvaluatorCacheImpl { pub has_gpu_eval_cache: bool }
#[derive(Debug, Default)]
pub struct OpenSubdivEvaluatorCache {
    pub impl_: Option<Box<OpenSubdivEvaluatorCacheImpl>>,
}

fn create_cache_internal(t: OpenSubdivEvaluator)
    -> Option<Box<OpenSubdivEvaluatorCacheImpl>> {
    if t != OpenSubdivEvaluator::Gpu { return None; }
    Some(Box::new(OpenSubdivEvaluatorCacheImpl { has_gpu_eval_cache: true }))
}

pub fn open_subdiv_create_evaluator_cache(
    evaluator_type: OpenSubdivEvaluator) -> Box<OpenSubdivEvaluatorCache> {
    // MEM_new<OpenSubdiv_EvaluatorCache>(__func__) upstream; note the
    // wrapper is returned even when impl is nullptr (CPU evaluator).
    Box::new(OpenSubdivEvaluatorCache { impl_: create_cache_internal(evaluator_type) })
}

pub fn open_subdiv_delete_evaluator_cache(cache: Option<Box<OpenSubdivEvaluatorCache>>) {
    // nullptr check, delete impl, MEM_delete wrapper: Drop covers all.
    drop(cache);
}

/// Backend the patch-basis source is assembled for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend { Metal, OpenGl, Vulkan, None }

pub const GLSL_PATCH_BASIS_PREFIX: &str = concat!(
    "#define OsdPatchParam_host_shared_ OsdPatchParam\n",
    "#define OsdPatchArray_host_shared_ OsdPatchArray\n",
    "#define OsdPatchCoord_host_shared_ OsdPatchCoord\n",
);

/// Assembles prefix + library source. `library_source` stands in for
/// MTLPatchShaderSource (Metal) / GLSLPatchShaderSource (GL/Vulkan);
/// upstream caches it in a static string, built once when empty.
pub fn assemble_glsl_patch_basis_source(backend: Backend,
                                        library_source: Option<&str>) -> String {
    let mut source = GLSL_PATCH_BASIS_PREFIX.to_string();
    match backend {
        Backend::Metal | Backend::OpenGl | Backend::Vulkan => {
            if let Some(lib) = library_source { source.push_str(lib); }
        }
        Backend::None => {}
    }
    source
}

pub fn open_subdiv_get_glsl_patch_basis_source(backend: Backend,
                                               library_source: Option<&str>) -> String {
    assemble_glsl_patch_basis_source(backend, library_source)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_wrapper_always_returned() {
        assert!(open_subdiv_create_evaluator_cache(OpenSubdivEvaluator::Cpu).impl_.is_none());
        assert!(open_subdiv_create_evaluator_cache(OpenSubdivEvaluator::Gpu).impl_.is_some());
        open_subdiv_delete_evaluator_cache(None);
    }
    #[test]
    fn source_assembly() {
        let s = assemble_glsl_patch_basis_source(Backend::Vulkan, Some("// lib"));
        assert!(s.starts_with("#define OsdPatchParam_host_shared_"));
        assert!(s.ends_with("// lib"));
        assert_eq!(assemble_glsl_patch_basis_source(Backend::None, Some("// lib")),
                   GLSL_PATCH_BASIS_PREFIX);
    }
}

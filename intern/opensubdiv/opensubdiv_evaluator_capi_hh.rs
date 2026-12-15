//! Rust port of upstream Blender file `intern/opensubdiv/opensubdiv_evaluator_capi.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/opensubdiv_evaluator_capi.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

//! Evaluator-cache C-API declarations.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivEvaluator { Cpu = 0, Gpu = 1 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenSubdivEvaluatorSettings {
    /// Number of smoothly interpolated vertex data channels.
    pub num_vertex_data: i32,
}

/// Opaque cache implementation (OpenSubdiv_EvaluatorCacheImpl upstream);
/// only created for the GPU evaluator.
#[derive(Debug, Default)]
pub struct OpenSubdivEvaluatorCacheImpl {
    pub has_gpu_eval_cache: bool,
}

#[derive(Debug, Default)]
pub struct OpenSubdivEvaluatorCache {
    pub impl_: Option<Box<OpenSubdivEvaluatorCacheImpl>>,
}

/// Prefix defines prepended to the library patch-basis GLSL source
/// (verified verbatim names from evaluator_capi.cc).
pub const GLSL_PATCH_BASIS_PREFIX: &str = concat!(
    "#define OsdPatchParam_host_shared_ OsdPatchParam\n",
    "#define OsdPatchArray_host_shared_ OsdPatchArray\n",
    "#define OsdPatchCoord_host_shared_ OsdPatchCoord\n",
);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefix_names() {
        assert!(GLSL_PATCH_BASIS_PREFIX.contains("OsdPatchCoord_host_shared_"));
        assert_eq!(OpenSubdivEvaluatorSettings::default().num_vertex_data, 0);
    }
}

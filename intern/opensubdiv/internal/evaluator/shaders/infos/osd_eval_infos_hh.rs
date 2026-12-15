//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/shaders/infos/osd_eval_infos.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/shaders/infos/osd_eval_infos.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

//! Runtime shader create-infos for the two compute shaders. The bulk of
//! the original is the Pixar Apache-2.0 license header; the infos only
//! declare GLOBAL_INVOCATION_ID as a placeholder to avoid warnings
//! (real bindings are added programmatically in gpu_compute_evaluator.cc).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderCreateInfo {
    pub name: &'static str,
    pub builtins: &'static [&'static str],
}

pub const OSD_EVAL_PATCHES_COMP: ShaderCreateInfo = ShaderCreateInfo {
    name: "osd_eval_patches_comp",
    builtins: &["GLOBAL_INVOCATION_ID"],
};
pub const OSD_EVAL_STENCILS_COMP: ShaderCreateInfo = ShaderCreateInfo {
    name: "osd_eval_stencils_comp",
    builtins: &["GLOBAL_INVOCATION_ID"],
};
pub const ALL_INFOS: &[ShaderCreateInfo] =
    &[OSD_EVAL_PATCHES_COMP, OSD_EVAL_STENCILS_COMP];

/// Guarded by `#ifdef GPU_SHADER` upstream (gpu_shader_compat.hh).
pub const GPU_SHADER_GUARD_INCLUDE: &str = "gpu_shader_compat.hh";

pub fn info_by_name(name: &str) -> Option<&'static ShaderCreateInfo> {
    ALL_INFOS.iter().find(|i| i.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn infos() {
        assert_eq!(ALL_INFOS.len(), 2);
        assert!(info_by_name("osd_eval_patches_comp").is_some());
        assert!(info_by_name("nope").is_none());
    }
}

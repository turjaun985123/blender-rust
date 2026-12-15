//! Rust port of upstream Blender file `intern/opensubdiv/CMakeLists.txt` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written";

//! Build description as data: include dirs, sources, libraries, and the
//! WITH_OPENSUBDIV / backend / GLSL generation branches of the original.

pub const INCLUDE_DIRS: &[&str] = &[".", "../../source/blender/gpu/intern"];
pub const INCLUDE_SYS_DIRS: &[&str] = &[];
pub const BASE_SOURCES: &[&str] = &[
    "opensubdiv_capi.hh", "opensubdiv_capi_type.hh", "opensubdiv_converter_capi.hh",
    "opensubdiv_evaluator_capi.hh", "opensubdiv_evaluator.hh", "opensubdiv_topology_refiner.hh",
];
pub const BASE_LIBS: &[&str] = &["bf::blenlib", "bf::intern::guardedalloc", "bf::gpu"];
pub const OPENSUBDIV_SOURCES: &[&str] = &[
    "internal/base/memory.h", "internal/base/opensubdiv_capi.cc",
    "internal/base/type_convert.cc", "internal/base/type_convert.h",
    "internal/base/util.cc", "internal/base/util.h",
    "internal/evaluator/eval_output.cc", "internal/evaluator/eval_output.h",
    "internal/evaluator/eval_output_cpu.cc", "internal/evaluator/eval_output_cpu.h",
    "internal/evaluator/eval_output_gpu.cc", "internal/evaluator/eval_output_gpu.h",
    "internal/evaluator/evaluator_cache_impl.cc", "internal/evaluator/evaluator_cache_impl.h",
    "internal/evaluator/evaluator_capi.cc", "internal/evaluator/evaluator_impl.cc",
    "internal/evaluator/gpu_compute_evaluator.cc", "internal/evaluator/gpu_compute_evaluator.h",
    "internal/evaluator/gpu_patch_table.cc", "internal/evaluator/gpu_patch_table.hh",
    "internal/evaluator/gpu_vertex_buffer_wrapper.hh", "internal/evaluator/patch_map.cc",
    "internal/evaluator/patch_map.h",
    "internal/topology/topology_refiner_factory.cc",
    "internal/topology/topology_refiner_impl.cc",
    "internal/topology/topology_refiner_impl_compare.cc",
];
pub const OPENSUBDIV_LIBS: &[&str] =
    &["bf::dependencies::optional::opensubdiv", "bf::dependencies::epoxy", "bf_osd_shaders"];
pub const STUB_SOURCES: &[&str] =
    &["stub/opensubdiv_stub.cc", "stub/opensubdiv_evaluator_stub.cc"];
pub const GLSL_SOURCES: &[&str] = &[
    "internal/evaluator/shaders/infos/osd_eval_infos.hh",
    "internal/evaluator/shaders/osd_eval_stencils_comp.glsl",
    "internal/evaluator/shaders/osd_eval_patches_comp.glsl",
];
pub const GLSL_INCLUDE_DIRS: &[&str] = &[
    "../../source/blender/draw/intern/shaders",
    "internal/evaluator/shaders", "internal/evaluator/shaders/infos",
];
pub const LIBRARY_NAME: &str = "bf_intern_opensubdiv";
pub const SHADER_LIBRARY_NAME: &str = "bf_osd_shaders";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_opensubdiv: bool,
    pub with_metal_backend: bool,
    pub with_opengl_backend: bool,
    pub with_vulkan_backend: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildPlan {
    pub sources: Vec<&'static str>,
    pub libs: Vec<&'static str>,
    pub defines: Vec<&'static str>,
    pub glsl_sources: Vec<&'static str>,
}

/// Mirrors OPENSUBDIV_DEFINE_COMPONENT: a true component adds `-D<name>`.
pub fn component_define(name: &'static str, enabled: bool) -> Option<&'static str> {
    if enabled { Some(name) } else { None }
}

pub fn build_plan(opts: BuildOptions) -> BuildPlan {
    let mut sources: Vec<&'static str> = BASE_SOURCES.to_vec();
    let mut libs: Vec<&'static str> = BASE_LIBS.to_vec();
    let mut defines = Vec::new();
    let mut glsl_sources = Vec::new();
    if opts.with_opensubdiv {
        sources.extend_from_slice(OPENSUBDIV_SOURCES);
        libs.extend_from_slice(OPENSUBDIV_LIBS);
        for (name, on) in [
            ("WITH_METAL_BACKEND", opts.with_metal_backend),
            ("WITH_OPENGL_BACKEND", opts.with_opengl_backend),
            ("WITH_VULKAN_BACKEND", opts.with_vulkan_backend),
        ] {
            if let Some(d) = component_define(name, on) { defines.push(d); }
        }
        glsl_sources.extend_from_slice(GLSL_SOURCES);
        // Generated lists appended to SRC in the original.
        sources.extend_from_slice(&[
            "glsl_osd_source_list.h", "glsl_osd_metadata_list.hh", "glsl_osd_infos_list.hh",
        ]);
    } else {
        sources.extend_from_slice(STUB_SOURCES);
    }
    BuildPlan { sources, libs, defines, glsl_sources }
}

/// `SHADER_SOURCE(<name_with_underscores>_tmp, "<file>", "<path>")` line.
pub fn glsl_source_line(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    let underscored = file.replace('.', "_");
    format!("SHADER_SOURCE({underscored}_tmp, \"{file}\", \"{path}\")\n")
}
pub fn glsl_metadata_line(path: &str) -> String { format!("#include \"{path}.hh\"\n") }
pub fn glsl_infos_line(path: &str) -> String { format!("#include \"{path}.info\"\n") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stub_branch_has_no_opensubdiv_sources() {
        let p = build_plan(BuildOptions::default());
        assert!(p.sources.contains(&"stub/opensubdiv_stub.cc"));
        assert!(p.glsl_sources.is_empty());
        assert_eq!(p.libs.len(), 3);
    }
    #[test]
    fn full_branch() {
        let p = build_plan(BuildOptions { with_opensubdiv: true, with_vulkan_backend: true, ..Default::default() });
        assert_eq!(p.defines, vec!["WITH_VULKAN_BACKEND"]);
        assert_eq!(p.glsl_sources.len(), 3);
        assert!(glsl_source_line(GLSL_SOURCES[1]).contains("osd_eval_stencils_comp_glsl_tmp"));
    }
}

//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/CMakeLists.txt` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written";

/// Build description of bf_imbuf_opencolorio as data (no CMake execution).
pub const LIBRARY: &str = "bf_imbuf_opencolorio";
pub const ALIAS: &str = "bf::imbuf::opencolorio";
pub const SHADER_LIBRARY: &str = "bf_imbuf_opencolorio_shaders";
pub const INCLUDE_DIRS: &[&str] = &[".", "../../gpu/intern"];
pub const SOURCES: &[&str] = &[
    "intern/config.cc","intern/cpu_processor_cache.hh","intern/description.cc",
    "intern/description.hh","intern/gpu_shader_binder.cc",
    "intern/gpu_shader_binder_internal.hh","intern/ocio_shader_shared.hh",
    "intern/opencolorio.hh","intern/source_processor.cc","intern/source_processor.hh",
    "intern/version.cc","intern/view_specific_look.cc","intern/view_specific_look.hh",
    "intern/white_point.cc","intern/white_point.hh",
    "intern/libocio/error_handling.cc","intern/libocio/error_handling.hh",
    "intern/libocio/libocio_colorspace.cc","intern/libocio/libocio_colorspace.hh",
    "intern/libocio/libocio_config.cc","intern/libocio/libocio_config.hh",
    "intern/libocio/libocio_cpu_processor.cc","intern/libocio/libocio_cpu_processor.hh",
    "intern/libocio/libocio_display.cc","intern/libocio/libocio_display.hh",
    "intern/libocio/libocio_display_processor.cc",
    "intern/libocio/libocio_display_processor.hh",
    "intern/libocio/libocio_fallback_config.cc",
    "intern/libocio/libocio_gpu_shader_binder.cc",
    "intern/libocio/libocio_gpu_shader_binder.hh",
    "intern/libocio/libocio_look.cc","intern/libocio/libocio_look.hh",
    "intern/libocio/libocio_processor.cc","intern/libocio/libocio_processor.hh",
    "intern/libocio/libocio_scope.cc","intern/libocio/libocio_view.cc",
    "intern/libocio/libocio_view.hh",
    "OCIO_api.hh","OCIO_colorspace.hh","OCIO_config.hh","OCIO_cpu_processor.hh",
    "OCIO_display.hh","OCIO_gpu_shader_binder.hh","OCIO_look.hh","OCIO_matrix.hh",
    "OCIO_packed_image.hh","OCIO_role_names.hh","OCIO_scope.hh","OCIO_version.hh",
    "OCIO_view.hh",
];
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::blenlib","bf::blenkernel","bf::dna","bf::gpu","bf::intern::guardedalloc",
    "bf::intern::clog","bf::dependencies::opencolorio",
];
pub const GLSL_SOURCES: &[&str] = &[
    "shaders/gpu_shader_display_transform_vert.glsl",
    "shaders/gpu_shader_display_transform_frag.glsl",
    "shaders/gpu_shader_display_transform_lib.glsl",
    "shaders/gpu_shader_display_transform_fallback_lib.glsl",
    "intern/ocio_shader_shared.hh",
];
pub const GLSL_INCLUDE_DIRS: &[&str] = &[
    "../../gpu","../../gpu/shaders","../../gpu/shaders/common",
    "../../gpu/shaders/compat","intern","shaders",
];
pub const TEST_SOURCES: &[&str] = &[
    "intern/description_test.cc","intern/libocio/libocio_fallback_config_test.cc",
    "intern/source_processor_test.cc","intern/view_specific_look_test.cc",
];
/// Generated-list file names produced from the GLSL sources.
pub fn generated_lists() -> [&'static str; 3] {
    ["glsl_ocio_source_list.h","glsl_ocio_metadata_list.hh","glsl_ocio_infos_list.hh"]
}
/// SHADER_SOURCE entry name for one GLSL file (dots to underscores, `_tmp`).
pub fn shader_source_symbol(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    format!("{}_tmp", name.replace('.', "_"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lists() {
        assert_eq!(SOURCES.len(), 48);
        assert_eq!(GLSL_SOURCES.len(), 5);
        assert_eq!(shader_source_symbol(GLSL_SOURCES[0]),
                   "gpu_shader_display_transform_vert_glsl_tmp");
    }
}

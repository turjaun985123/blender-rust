//! Shader test build lists from the CMake file.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

pub const INC_GLSL: &[&str] = &[".", "..", "../..", "../../intern", "../../shaders/common", "../../shaders/compat", "../../shaders"];
pub const SRC_GLSL_VERT: &[&str] = &["gpu_framebuffer_layer_viewport_test.glsl", "gpu_framebuffer_subpass_input_test.glsl", "gpu_texture_test.glsl"];
pub const SRC_GLSL_FRAG: &[&str] = &["gpu_framebuffer_layer_viewport_test.glsl", "gpu_framebuffer_subpass_input_test.glsl", "gpu_specialization_test.glsl", "gpu_texture_test.glsl"];
pub const SRC_GLSL_COMP: &[&str] = &["gpu_buffer_texture_test.glsl", "gpu_compute_1d_test.glsl", "gpu_compute_2d_test.glsl", "gpu_compute_dummy_test.glsl", "gpu_compute_ibo_test.glsl", "gpu_compute_ssbo_test.glsl", "gpu_compute_vbo_test.glsl", "gpu_push_constants_test.glsl", "gpu_ray_query_test.glsl", "gpu_ray_query_raster_test.glsl", "gpu_ray_query_custom_index_test.glsl", "gpu_specialization_test.glsl", "gpu_texture_atomic_test.glsl"];
pub const SRC_BSL: &[&str] = &["bsl_shader_linting.cc"];
pub const WITH_GPU_SHADER_CPP_COMPILATION_TARGETS: &[(&str, &str)] = &[
    ("gpu_test_cpp_shaders_vert", "GPU_VERTEX_SHADER"),
    ("gpu_test_cpp_shaders_frag", "GPU_FRAGMENT_SHADER"),
    ("gpu_test_cpp_shaders_comp", "GPU_COMPUTE_SHADER"),
    ("gpu_test_cpp_shaders_bsl", ""),
];
pub fn all_shader_sources() -> Vec<&'static str> {
    let mut all: Vec<&'static str> = Vec::new();
    for src in SRC_GLSL_VERT.iter().chain(SRC_GLSL_FRAG).chain(SRC_GLSL_COMP).chain(SRC_BSL) {
        if !all.contains(src) { all.push(src); }
    }
    all
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lists_match_cmake() {
        assert_eq!(SRC_GLSL_VERT.len(), 3);
        assert_eq!(SRC_GLSL_FRAG.len(), 4);
        assert_eq!(SRC_GLSL_COMP.len(), 13);
        assert_eq!(SRC_BSL, &["bsl_shader_linting.cc"]);
    }
}

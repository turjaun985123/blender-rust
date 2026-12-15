//! Rust port of upstream Blender file `intern/cycles/test/CMakeLists.txt` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

//! Build description ported as data: sources, libraries, conditions.
pub const INCLUDE_DIRS: &[&str] = &[".."];
pub const LIBRARIES: &[&str] = &[
    "cycles_kernel", "cycles_integrator", "cycles_scene", "cycles_session",
    "cycles_bvh", "cycles_graph", "cycles_subd", "cycles_device", "cycles_util",
];
/// cycles_external_libraries_append(LIB) adds platform externals at build time.
pub const EXTERNAL_LIBRARIES_APPENDED: bool = true;
pub const SOURCES: &[&str] = &[
    "integrator_adaptive_sampling_test.cpp", "integrator_render_scheduler_test.cpp",
    "integrator_tile_test.cpp", "kernel_camera_projection_test.cpp",
    "render_graph_finalize_test.cpp", "util_aligned_malloc_test.cpp",
    "util_boundbox_test.cpp", "util_cache_limiter_test.cpp",
    "util_colorspace_test.cpp", "util_half_test.cpp", "util_ies_test.cpp",
    "util_math_test.cpp", "util_math_fast_test.cpp", "util_math_float3_test.cpp",
    "util_math_float4_test.cpp", "util_math_float3x3_test.cpp",
    "util_math_quaternion_test.cpp", "util_rgbe_test.cpp", "util_md5_test.cpp",
    "util_path_test.cpp", "util_simd_test.cpp", "util_string_test.cpp",
    "util_task_limiter_test.cpp", "util_task_test.cpp", "util_time_test.cpp",
    "util_transform_test.cpp", "util_types_base_test.cpp",
    "util_types_spherical_harmonics_test.cpp",
];
/// Added only when not Apple and the compiler has AVX2; both get
/// CYCLES_AVX2_F16C_FLAGS (Rosetta cannot run them reliably).
pub const AVX2_SOURCES: &[&str] = &["util_float8_avx2_test.cpp", "util_half_avx2_test.cpp"];
pub const AVX2_COMPILE_FLAGS_VAR: &str = "CYCLES_AVX2_F16C_FLAGS";
pub fn sources(is_apple: bool, cxx_has_avx2: bool) -> Vec<&'static str> {
    let mut v: Vec<_> = SOURCES.to_vec();
    if !is_apple && cxx_has_avx2 { v.extend_from_slice(AVX2_SOURCES); }
    v
}
/// With WITH_GTESTS: strict flags removed, suite built by
/// blender_add_test_suite_executable(cycles ...).
pub const TEST_SUITE_NAME: &str = "cycles";
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lists() {
        assert_eq!(SOURCES.len(), 28);
        assert_eq!(sources(false, true).len(), 30);
        assert_eq!(sources(true, true).len(), 28);
        assert!(LIBRARIES.contains(&"cycles_util"));
    }
}

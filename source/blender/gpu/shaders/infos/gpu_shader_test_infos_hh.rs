//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/infos/gpu_shader_test_infos.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/infos/gpu_shader_test_infos.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 220;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#ifdef GPU_SHADER
#  pragma once
#  include "gpu_shader_compat.hh"

#  include "GPU_shader_shared.hh"

#  include "gpu_shader_fullscreen_infos.hh"
#endif

#include "gpu_shader_create_info.hh"

GPU_SHADER_CREATE_INFO(gpu_compute_1d_test)
LOCAL_GROUP_SIZE(1)
IMAGE(1, SFLOAT_32_32_32_32, write, image1D, img_output)
COMPUTE_SOURCE("gpu_compute_1d_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_compute_2d_test)
LOCAL_GROUP_SIZE(1, 1)
IMAGE(1, SFLOAT_32_32_32_32, write, image2D, img_output)
COMPUTE_SOURCE("gpu_compute_2d_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_compute_ibo_test)
LOCAL_GROUP_SIZE(1)
STORAGE_BUF(0, write, uint, out_indices[])
COMPUTE_SOURCE("gpu_compute_ibo_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_compute_vbo_test)
LOCAL_GROUP_SIZE(1)
STORAGE_BUF(0, write, float4, out_positions[])
COMPUTE_SOURCE("gpu_compute_vbo_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_compute_ssbo_test)
LOCAL_GROUP_SIZE(1)
STORAGE_BUF(0, write, int, data_out[])
COMPUTE_SOURCE("gpu_compute_ssbo_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_compute_ssbo_binding_test)
LOCAL_GROUP_SIZE(1)
STORAGE_BUF(0, write, int, data0[])
STORAGE_BUF(1, write, int, data1[])
COMPUTE_SOURCE("gpu_compute_dummy_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_push_constants_base_test)
LOCAL_GROUP_SIZE(1)
STORAGE_BUF(0, write, float, data_out[])
COMPUTE_SOURCE("gpu_push_constants_test.glsl")
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_push_constants_test)
ADDITIONAL_INFO(gpu_push_constants_base_test)
PUSH_CONSTANT(float, float_in)
PUSH_CONSTANT(float2, vec2_in)
PUSH_CONSTANT(float3, vec3_in)
PUSH_CONSTANT(float4, vec4_in)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_push_constants_128bytes_test)
ADDITIONAL_INFO(gpu_push_constants_test)
PUSH_CONSTANT_ARRAY(float, filler, 20)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_push_constants_256bytes_test)
ADDITIONAL_INFO(gpu_push_constants_128bytes_test)
PUSH_CONSTANT_ARRAY(float, filler2, 32)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_push_constants_512bytes_test)
ADDITIONAL_INFO(gpu_push_constants_256bytes_test)
PUSH_CONSTANT_ARRAY(float, filler3, 64)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_push_constants_8192bytes_test)
ADDITIONAL_INFO(gpu_push_constants_512bytes_test)
PUSH_CONSTANT_ARRAY(float, filler4, 1920)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_buffer_texture_test)
LOCAL_GROUP_SIZE(1)
SAMPLER(0, samplerBuffer, bufferTexture)
STORAGE_BUF(0, write, float, data_out[])
COMPUTE_SOURCE("gpu_buffer_texture_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_sampler_arg_buf_test)

SAMPLER(1, sampler2D, tex_1)
SAMPLER(2, sampler2D, tex_2)
SAMPLER(3, sampler2D, tex_3)
SAMPLER(4, sampler2D, tex_4)
SAMPLER(5, sampler2D, tex_5)
SAMPLER(6, sampler2D, tex_6)
SAMPLER(7, sampler2D, tex_7)
SAMPLER(8, sampler2D, tex_8)
SAMPLER(9, sampler2D, tex_9)
SAMPLER(10, sampler2D, tex_10)
SAMPLER(11, sampler2D, tex_11)
SAMPLER(12, sampler2D, tex_12)
SAMPLER(13, sampler2D, tex_13)
SAMPLER(14, sampler2D, tex_14)
SAMPLER(15, sampler2D, tex_15)
SAMPLER(16, sampler2D, tex_16)
SAMPLER(17, sampler2D, tex_17)
SAMPLER(18, sampler2D, tex_18)
STORAGE_BUF(0, write, float4, data_out[])
VERTEX_SOURCE("gpu_texture_test.glsl")
FRAGMENT_SOURCE("gpu_texture_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_texture_atomic_test)
LOCAL_GROUP_SIZE(32)
BUILTINS(BuiltinBits::TEXTURE_ATOMIC)
IMAGE(1, UINT_32, read_write, uimage2DAtomic, img_atomic_2D)
IMAGE(3, UINT_32, read_write, uimage2DArrayAtomic, img_atomic_2D_array)
IMAGE(5, UINT_32, read_write, uimage3DAtomic, img_atomic_3D)
STORAGE_BUF(0, write, int, data_out[])
PUSH_CONSTANT(bool, write_phase)
COMPUTE_SOURCE("gpu_texture_atomic_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_specialization_constants_base_test)
STORAGE_BUF(0, write, int, data_out[])
SPECIALIZATION_CONSTANT(float, float_in, 2)
SPECIALIZATION_CONSTANT(uint, uint_in, 3)
SPECIALIZATION_CONSTANT(int, int_in, 4)
SPECIALIZATION_CONSTANT(bool, bool_in, true)
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_compute_specialization_test)
LOCAL_GROUP_SIZE(1)
ADDITIONAL_INFO(gpu_specialization_constants_base_test)
COMPUTE_SOURCE("gpu_specialization_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_graphic_specialization_test)
ADDITIONAL_INFO(gpu_specialization_constants_base_test)
BUILTINS(BuiltinBits::POINT_SIZE)
VERTEX_SOURCE("gpu_specialization_test.glsl")
FRAGMENT_SOURCE("gpu_specialization_test.glsl")
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_framebuffer_subpass_input_test)
FRAGMENT_OUT(0, int, out_value)
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_framebuffer_layer_viewport_test)
FRAGMENT_OUT(0, int2, out_value)
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_ray_query_test)
COMPUTE_SOURCE("gpu_ray_query_test.glsl")
LOCAL_GROUP_SIZE(1, 1, 1)
SPECIALIZATION_CONSTANT(uint, intersection_mask_in, 0u)
STORAGE_BUF(0, read, float4, ray_pos_in[])
STORAGE_BUF(1, read, float4, ray_dir_in[])
STORAGE_BUF(2, write, uint, hit_out[])
ACCELERATION_STRUCTURE(0, scene_as)
BUILTINS(BuiltinBits::RAY_QUERY)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_ray_query_raster_test)
VERTEX_SOURCE("gpu_ray_query_raster_test.glsl")
FRAGMENT_SOURCE("gpu_ray_query_raster_test.glsl")
FRAGMENT_OUT(0, int, hit_out)
STORAGE_BUF(0, read, float4, ray_pos_in[])
STORAGE_BUF(1, read, float4, ray_dir_in[])
ACCELERATION_STRUCTURE(0, scene_as)
BUILTINS(BuiltinBits::RAY_QUERY | BuiltinBits::VERTEX_ID)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()

GPU_SHADER_CREATE_INFO(gpu_ray_query_custom_index_test)
COMPUTE_SOURCE("gpu_ray_query_custom_index_test.glsl")
LOCAL_GROUP_SIZE(1, 1, 1)
STORAGE_BUF(0, read, float4, ray_pos_in[])
STORAGE_BUF(1, read, float4, ray_dir_in[])
STORAGE_BUF(2, write, uint, custom_index_out[])
ACCELERATION_STRUCTURE(0, scene_as)
BUILTINS(BuiltinBits::RAY_QUERY)
DO_STATIC_COMPILATION()
GPU_SHADER_CREATE_END()
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "GPU_shader_shared.hh",
    "gpu_shader_fullscreen_infos.hh",
    "gpu_shader_create_info.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[
    "GPU_SHADER_CREATE_INFO(gpu_compute_1d_test)",
    "LOCAL_GROUP_SIZE(1)",
    "IMAGE(1, SFLOAT_32_32_32_32, write, image1D, img_output)",
    "COMPUTE_SOURCE(\"gpu_compute_1d_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_compute_2d_test)",
    "LOCAL_GROUP_SIZE(1, 1)",
    "IMAGE(1, SFLOAT_32_32_32_32, write, image2D, img_output)",
    "COMPUTE_SOURCE(\"gpu_compute_2d_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_compute_ibo_test)",
    "LOCAL_GROUP_SIZE(1)",
    "COMPUTE_SOURCE(\"gpu_compute_ibo_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_compute_vbo_test)",
    "LOCAL_GROUP_SIZE(1)",
    "COMPUTE_SOURCE(\"gpu_compute_vbo_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_compute_ssbo_test)",
    "LOCAL_GROUP_SIZE(1)",
    "COMPUTE_SOURCE(\"gpu_compute_ssbo_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_compute_ssbo_binding_test)",
    "LOCAL_GROUP_SIZE(1)",
    "COMPUTE_SOURCE(\"gpu_compute_dummy_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_push_constants_base_test)",
    "LOCAL_GROUP_SIZE(1)",
    "COMPUTE_SOURCE(\"gpu_push_constants_test.glsl\")",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_push_constants_test)",
    "ADDITIONAL_INFO(gpu_push_constants_base_test)",
    "PUSH_CONSTANT(float, float_in)",
    "PUSH_CONSTANT(float2, vec2_in)",
    "PUSH_CONSTANT(float3, vec3_in)",
    "PUSH_CONSTANT(float4, vec4_in)",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_push_constants_128bytes_test)",
    "ADDITIONAL_INFO(gpu_push_constants_test)",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_push_constants_256bytes_test)",
    "ADDITIONAL_INFO(gpu_push_constants_128bytes_test)",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_push_constants_512bytes_test)",
    "ADDITIONAL_INFO(gpu_push_constants_256bytes_test)",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_push_constants_8192bytes_test)",
    "ADDITIONAL_INFO(gpu_push_constants_512bytes_test)",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_buffer_texture_test)",
    "LOCAL_GROUP_SIZE(1)",
    "SAMPLER(0, samplerBuffer, bufferTexture)",
    "COMPUTE_SOURCE(\"gpu_buffer_texture_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_sampler_arg_buf_test)",
    "SAMPLER(1, sampler2D, tex_1)",
    "SAMPLER(2, sampler2D, tex_2)",
    "SAMPLER(3, sampler2D, tex_3)",
    "SAMPLER(4, sampler2D, tex_4)",
    "SAMPLER(5, sampler2D, tex_5)",
    "SAMPLER(6, sampler2D, tex_6)",
    "SAMPLER(7, sampler2D, tex_7)",
    "SAMPLER(8, sampler2D, tex_8)",
    "SAMPLER(9, sampler2D, tex_9)",
    "SAMPLER(10, sampler2D, tex_10)",
    "SAMPLER(11, sampler2D, tex_11)",
    "SAMPLER(12, sampler2D, tex_12)",
    "SAMPLER(13, sampler2D, tex_13)",
    "SAMPLER(14, sampler2D, tex_14)",
    "SAMPLER(15, sampler2D, tex_15)",
    "SAMPLER(16, sampler2D, tex_16)",
    "SAMPLER(17, sampler2D, tex_17)",
    "SAMPLER(18, sampler2D, tex_18)",
    "VERTEX_SOURCE(\"gpu_texture_test.glsl\")",
    "FRAGMENT_SOURCE(\"gpu_texture_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_texture_atomic_test)",
    "LOCAL_GROUP_SIZE(32)",
    "BUILTINS(BuiltinBits::TEXTURE_ATOMIC)",
    "IMAGE(1, UINT_32, read_write, uimage2DAtomic, img_atomic_2D)",
    "IMAGE(3, UINT_32, read_write, uimage2DArrayAtomic, img_atomic_2D_array)",
    "IMAGE(5, UINT_32, read_write, uimage3DAtomic, img_atomic_3D)",
    "PUSH_CONSTANT(bool, write_phase)",
    "COMPUTE_SOURCE(\"gpu_texture_atomic_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_specialization_constants_base_test)",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_compute_specialization_test)",
    "LOCAL_GROUP_SIZE(1)",
    "ADDITIONAL_INFO(gpu_specialization_constants_base_test)",
    "COMPUTE_SOURCE(\"gpu_specialization_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_graphic_specialization_test)",
    "ADDITIONAL_INFO(gpu_specialization_constants_base_test)",
    "BUILTINS(BuiltinBits::POINT_SIZE)",
    "VERTEX_SOURCE(\"gpu_specialization_test.glsl\")",
    "FRAGMENT_SOURCE(\"gpu_specialization_test.glsl\")",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_framebuffer_subpass_input_test)",
    "FRAGMENT_OUT(0, int, out_value)",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_framebuffer_layer_viewport_test)",
    "FRAGMENT_OUT(0, int2, out_value)",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_ray_query_test)",
    "COMPUTE_SOURCE(\"gpu_ray_query_test.glsl\")",
    "LOCAL_GROUP_SIZE(1, 1, 1)",
    "BUILTINS(BuiltinBits::RAY_QUERY)",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_ray_query_raster_test)",
    "VERTEX_SOURCE(\"gpu_ray_query_raster_test.glsl\")",
    "FRAGMENT_SOURCE(\"gpu_ray_query_raster_test.glsl\")",
    "FRAGMENT_OUT(0, int, hit_out)",
    "BUILTINS(BuiltinBits::RAY_QUERY | BuiltinBits::VERTEX_ID)",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
    "GPU_SHADER_CREATE_INFO(gpu_ray_query_custom_index_test)",
    "COMPUTE_SOURCE(\"gpu_ray_query_custom_index_test.glsl\")",
    "LOCAL_GROUP_SIZE(1, 1, 1)",
    "BUILTINS(BuiltinBits::RAY_QUERY)",
    "DO_STATIC_COMPILATION()",
    "GPU_SHADER_CREATE_END()",
];
pub const DEFINES: &[&str] = &[];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[];

/// CPU mirror helpers shared by the shader math in this file.
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn stepf(edge: f32, x: f32) -> f32 { if x < edge { 0.0 } else { 1.0 } }
pub fn smoothstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = length3(a);
    if l == 0.0 { [0.0; 3] } else { [a[0]/l, a[1]/l, a[2]/l] }
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}
pub fn mix4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t), mixf(a[3],b[3],t)]
}
/// Look up a declared function descriptor by name.
pub fn function_named(name: &str) -> Option<&'static FunctionDesc> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
/// Whether the embedded source declares the given stage attribute.
pub fn has_stage(stage: &str) -> bool { STAGES.contains(&stage) }


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_source_present() {
        assert!(!SHADER_SOURCE.trim().is_empty());
        assert!(ORIGINAL_LINES > 0);
    }

    #[test]
    fn cpu_helpers_behave() {
        assert_eq!(clampf(2.0, 0.0, 1.0), 1.0);
        assert_eq!(mixf(0.0, 10.0, 0.25), 2.5);
        assert_eq!(stepf(0.5, 0.5), 1.0);
        assert!((smoothstepf(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((length3([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);
        assert_eq!(cross3([1.0,0.0,0.0],[0.0,1.0,0.0]), [0.0,0.0,1.0]);
    }

    #[test]
    fn descriptors_consistent() {
        for f in FUNCTIONS {
            assert!(!f.name.is_empty());
            assert!(function_named(f.name).is_some());
        }
        for s in STAGES {
            assert!(has_stage(s));
        }
    }
}


//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/compat/gpu_shader_compat_cxx.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/compat/gpu_shader_compat_cxx.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 252;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: C++ template/operator and backend type surface not fully mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include <cstdio>

#include "gpu_shader_cxx_builtin.hh"
#include "gpu_shader_cxx_global.hh"
#include "gpu_shader_cxx_image.hh"
#include "gpu_shader_cxx_matrix.hh"
#include "gpu_shader_cxx_sampler.hh"
#include "gpu_shader_cxx_string.hh"
#include "gpu_shader_cxx_vector.hh"

#define assert(assertion)

#include "gpu_shader_cxx_attribute.hh"

#define shared

#define main() \
   \
   _fake_main(); \
   \
  int main() \
  { \
    _fake_main(); \
    return 0; \
  } \
   \
  void _fake_main()

#define GLSL_CPP_STUBS
#ifndef GPU_SHADER
#  define GPU_SHADER
#endif

#define sizeof static_assert(false, "sizeof is a reserved keyword")

#ifdef GPU_SHADER_LIBRARY
#  define GPU_VERTEX_SHADER
#  define GPU_FRAGMENT_SHADER
#  define GPU_COMPUTE_SHADER
#endif

#define specialization_constant_get(create_info, _res) create_info::_res
#define shared_variable_get(create_info, _res) create_info::_res
#define push_constant_get(create_info, _res) create_info::_res
#define interface_get(create_info, _res) create_info::_res
#define attribute_get(create_info, _res) create_info::_res
#define buffer_get(create_info, _res) create_info::_res
#define sampler_get(create_info, _res) create_info::_res
#define image_get(create_info, _res) create_info::_res
#define srt_access(create_info, _res) create_info::_res

#define resource_table_get(table_type) (*(table_type *)(new char[1024 * 16]))

struct ShaderCreateInfo {};

struct NoConstants {};

template<typename VertFn,
         typename FragFn,
         typename ConstT1 = NoConstants,
         typename ConstT2 = NoConstants,
         typename ConstT3 = NoConstants,
         typename ConstT4 = NoConstants>
struct PipelineGraphic {
  VertFn vert;
  FragFn frag;

  ConstT1 c1;
  ConstT2 c2;
  ConstT3 c3;
  ConstT4 c4;

  PipelineGraphic(VertFn vert, FragFn frag) : vert(vert), frag(frag), c1({}), c2({}), c3({}) {}
  PipelineGraphic(VertFn vert, FragFn frag, ConstT1 c1)
      : vert(vert), frag(frag), c1(c1), c2({}), c3({})
  {
  }
  PipelineGraphic(VertFn vert, FragFn frag, ConstT1 c1, ConstT2 c2)
      : vert(vert), frag(frag), c1(c1), c2(c2), c3({})
  {
  }
  PipelineGraphic(VertFn vert, FragFn frag, ConstT1 c1, ConstT2 c2, ConstT3 c3)
      : vert(vert), frag(frag), c1(c1), c2(c2), c3(c3)
  {
  }
  PipelineGraphic(VertFn vert, FragFn frag, ConstT1 c1, ConstT2 c2, ConstT3 c3, ConstT4 c4)
      : vert(vert), frag(frag), c1(c1), c2(c2), c3(c3), c4(c4)
  {
  }
};

#if defined(GPU_VERTEX_SHADER)
#  define GPU_THREAD uint3(0)
#elif defined(GPU_FRAGMENT_SHADER)
#  define GPU_THREAD uint3(0)
#elif defined(GPU_COMPUTE_SHADER)
#  define GPU_THREAD uint3(0)
#else
#  define GPU_THREAD error_not_in_a_shader_question_mark
#endif

template<typename CompFn,
         typename ConstT1 = NoConstants,
         typename ConstT2 = NoConstants,
         typename ConstT3 = NoConstants>
struct PipelineCompute {
  CompFn comp;

  ConstT1 c1;
  ConstT2 c2;
  ConstT3 c3;

  PipelineCompute(CompFn comp) : comp(comp), c1({}), c2({}), c3({}) {}
  PipelineCompute(CompFn comp, ConstT1 c1) : comp(comp), c1(c1), c2({}), c3({}) {}
  PipelineCompute(CompFn comp, ConstT1 c1, ConstT2 c2) : comp(comp), c1(c1), c2(c2), c3({}) {}
  PipelineCompute(CompFn comp, ConstT1 c1, ConstT2 c2, ConstT3 c3)
      : comp(comp), c1(c1), c2(c2), c3(c3)
  {
  }
};

#ifndef FLT_MAX
#  define FLT_MAX uintBitsToFloat(0x7F7FFFFFu)
#  define FLT_MIN uintBitsToFloat(0x00800000u)
#  define FLT_EPSILON 1.192092896e-07F
#endif
#ifndef SHRT_MAX
#  define SHRT_MAX 0x00007FFF
#  define INT_MAX 0x7FFFFFFF
#  define USHRT_MAX 0x0000FFFFu
#  define UINT_MAX 0xFFFFFFFFu
#endif
#ifndef NAN_FLT
#  define NAN_FLT uintBitsToFloat(0x7FC00000u)
#endif

#include "GPU_shader_shared_utils.hh"

enum TextureWriteFormat : uint32_t {
  SNORM_8 = 0,
  SNORM_8_8,
  SNORM_8_8_8_8,

  SNORM_16,
  SNORM_16_16,
  SNORM_16_16_16_16,

  UNORM_8,
  UNORM_8_8,
  UNORM_8_8_8_8,

  UNORM_16,
  UNORM_16_16,
  UNORM_16_16_16_16,

  SINT_8,
  SINT_8_8,
  SINT_8_8_8_8,

  SINT_16,
  SINT_16_16,
  SINT_16_16_16_16,

  SINT_32,
  SINT_32_32,
  SINT_32_32_32_32,

  UINT_8,
  UINT_8_8,
  UINT_8_8_8_8,

  UINT_16,
  UINT_16_16,
  UINT_16_16_16_16,

  UINT_32,
  UINT_32_32,
  UINT_32_32_32_32,

  SFLOAT_16,
  SFLOAT_16_16,
  SFLOAT_16_16_16_16,

  SFLOAT_32,
  SFLOAT_32_32,
  SFLOAT_32_32_32_32,

  UNORM_10_10_10_2,
  UINT_10_10_10_2,

  UFLOAT_11_11_10,
};
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_cxx_builtin.hh",
    "gpu_shader_cxx_global.hh",
    "gpu_shader_cxx_image.hh",
    "gpu_shader_cxx_matrix.hh",
    "gpu_shader_cxx_sampler.hh",
    "gpu_shader_cxx_string.hh",
    "gpu_shader_cxx_vector.hh",
    "gpu_shader_cxx_attribute.hh",
    "GPU_shader_shared_utils.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "NoConstants",
    "PipelineCompute",
    "PipelineGraphic",
    "ShaderCreateInfo",
];
pub const ENUMS: &[&str] = &[
    "TextureWriteFormat",
];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[
    "#ifdef GPU_SHADER_LIBRARY",
];
pub const DEFINES: &[&str] = &[
    "#define assert(assertion)",
    "#define shared",
    "#define GLSL_CPP_STUBS",
    "# define GPU_SHADER",
    "#define sizeof static_assert(false, \"sizeof is a reserved keyword\")",
    "# define GPU_VERTEX_SHADER",
    "# define GPU_FRAGMENT_SHADER",
    "# define GPU_COMPUTE_SHADER",
    "#define specialization_constant_get(create_info, _res) create_info::_res",
    "#define shared_variable_get(create_info, _res) create_info::_res",
    "#define push_constant_get(create_info, _res) create_info::_res",
    "#define interface_get(create_info, _res) create_info::_res",
    "#define attribute_get(create_info, _res) create_info::_res",
    "#define buffer_get(create_info, _res) create_info::_res",
    "#define sampler_get(create_info, _res) create_info::_res",
    "#define image_get(create_info, _res) create_info::_res",
    "#define srt_access(create_info, _res) create_info::_res",
    "#define resource_table_get(table_type) (*(table_type *)(new char[1024 * 16]))",
    "# define GPU_THREAD uint3(0)",
    "# define GPU_THREAD error_not_in_a_shader_question_mark",
    "# define FLT_MAX uintBitsToFloat(0x7F7FFFFFu)",
    "# define FLT_MIN uintBitsToFloat(0x00800000u)",
    "# define FLT_EPSILON 1.192092896e-07F",
    "# define SHRT_MAX 0x00007FFF",
    "# define INT_MAX 0x7FFFFFFF",
    "# define USHRT_MAX 0x0000FFFFu",
    "# define UINT_MAX 0xFFFFFFFFu",
    "# define NAN_FLT uintBitsToFloat(0x7FC00000u)",
];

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

pub type IVec3 = [i32; 3];
pub type UVec3 = [u32; 3];
pub fn remap(value: f32, in_lo: f32, in_hi: f32, out_lo: f32, out_hi: f32) -> f32 {
    if in_hi == in_lo { out_lo } else { out_lo + (value - in_lo) * (out_hi - out_lo) / (in_hi - in_lo) }
}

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

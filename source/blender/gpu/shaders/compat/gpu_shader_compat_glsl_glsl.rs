//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/compat/gpu_shader_compat_glsl.glsl`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/compat/gpu_shader_compat_glsl.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 287;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: C++ template/operator and backend type surface not fully mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#pragma no_processing

#include "gpu_shader_glsl_extension.glsl"
#include "gpu_shader_glsl_ray_query.glsl"

#define RESHAPE(name, mat_to, mat_from) \
  mat_to to_##name(mat_from m) \
  { \
    return mat_to(m); \
  }

RESHAPE(float2x2, mat2x2, mat3x3)
RESHAPE(float2x2, mat2x2, mat4x4)
RESHAPE(float3x3, mat3x3, mat4x4)
RESHAPE(float3x3, mat3x3, mat2x2)
RESHAPE(float4x4, mat4x4, mat2x2)
RESHAPE(float4x4, mat4x4, mat3x3)

RESHAPE(float3x3, mat3x3, mat3x4)

#undef RESHAPE

#define constexpr const

#define bool32_t bool
#define bool2 bvec2
#define bool3 bvec3
#define bool4 bvec4

#define float2 vec2
#define float3 vec3
#define float4 vec4
#define int2 ivec2
#define int3 ivec3
#define int4 ivec4
#define uint2 uvec2
#define uint3 uvec3
#define uint4 uvec4

#define packed_float2 float2
#define packed_int2 int2
#define packed_uint2 uint2
#define packed_float3 float3
#define packed_int3 int3
#define packed_uint3 uint3
#define packed_float4 float4
#define packed_int4 int4
#define packed_uint4 uint4

#define float2x2 mat2x2
#define float3x2 mat3x2
#define float4x2 mat4x2
#define float2x3 mat2x3
#define float3x3 mat3x3
#define float4x3 mat4x3
#define float2x4 mat2x4
#define float3x4 mat3x4
#define float4x4 mat4x4

#define char int
#define char2 int2
#define char3 int3
#define char4 int4
#define short int
#define short2 int2
#define short3 int3
#define short4 int4
#define uchar uint
#define uchar2 uint2
#define uchar3 uint3
#define uchar4 uint4
#define ushort uint
#define ushort2 uint2
#define ushort3 uint3
#define ushort4 uint4
#define half float
#define half2 float2
#define half3 float3
#define half4 float4

#define int32_t int
#define uint32_t uint

#define imageStoreFast imageStore
#define imageLoadFast imageLoad

#define sampler2DDepth sampler2D
#define sampler2DArrayDepth sampler2DArray
#define samplerCubeDepth sampler2D
#define samplerCubeArrayDepth sampler2DArray

#define usampler2DArrayAtomic usampler2DArray
#define usampler2DAtomic usampler2D
#define usampler3DAtomic usampler3D
#define isampler2DArrayAtomic isampler2DArray
#define isampler2DAtomic isampler2D
#define isampler3DAtomic isampler3D

#define bitfieldInsertAssign(base, value, offset, bits) \
  base = bitfieldInsert(base, value, offset, bits)

#define imageFence(image)

#define select(A, B, mask) mix(A, B, mask)

#define float_array float[]
#define float2_array vec2[]
#define float3_array vec3[]
#define float4_array vec4[]
#define int_array int[]
#define int2_array int2[]
#define int3_array int3[]
#define int4_array int4[]
#define uint_array uint[]
#define uint2_array uint2[]
#define uint3_array uint3[]
#define uint4_array uint4[]
#define bool_array bool[]
#define bool2_array bool2[]
#define bool3_array bool3[]
#define bool4_array bool4[]
#define ARRAY_T(type) type[]
#define ARRAY_V

#define SHADER_LIBRARY_CREATE_INFO(a)
#define VERTEX_SHADER_CREATE_INFO(a)
#define FRAGMENT_SHADER_CREATE_INFO(a)
#define COMPUTE_SHADER_CREATE_INFO(a)

#define ATTR_FALLTHROUGH

#define _in_sta
#define _in_end
#define _out_sta
#define _out_end
#define _inout_sta
#define _inout_end
#define _shared_sta
#define _shared_end

#define _ref(_type, _var) inout _type _var

#define _ctor(_type) _type(
#define _rotc() )

#define specialization_constant_get(create_info, _res) _res
#define shared_variable_get(create_info, _res) _res
#define push_constant_get(create_info, _res) _res
#define interface_get(create_info, _res) _res
#define attribute_get(create_info, _res) _res
#define buffer_get(create_info, _res) _res
#define sampler_get(create_info, _res) _res
#define image_get(create_info, _res) _res
#define srt_access(create_info, _res) access_##create_info##_##_res()

#define resource_table_get(table_type) table_type##_ctor_()

#define static
#define constant
#define device
#define thread
#define threadgroup

#define textureGather0(_tex, _co) textureGather(_tex, _co, 0)
#define textureGather1(_tex, _co) textureGather(_tex, _co, 1)
#define textureGather2(_tex, _co) textureGather(_tex, _co, 2)
#define textureGather3(_tex, _co) textureGather(_tex, _co, 3)

struct string_t {
  uint hash;
};

#if 0
bool equal(string_t a, string_t b)
{
  return a.hash == b.hash;
}
#endif

uint as_uint(string_t str)
{
  return str.hash;
}

float4 texelFetchExtend(sampler2D samp, int2 texel, int lvl)
{
  texel = clamp(texel, int2(0), textureSize(samp, lvl).xy - 1);
  return texelFetch(samp, texel, lvl);
}

#define saturate(a) clamp(a, 0.0f, 1.0f)

#if defined(GPU_VERTEX_SHADER)
#  define GPU_THREAD uint3(gl_VertexID, gpu_InstanceIndex, 0)
#elif defined(GPU_FRAGMENT_SHADER)
#  define GPU_THREAD uint3(gl_FragCoord.x, gl_FragCoord.y, 0)
#elif defined(GPU_COMPUTE_SHADER)
#  define GPU_THREAD gl_GlobalInvocationID
#else
#  define GPU_THREAD error_not_in_a_shader_question_mark
#endif

#ifdef GPU_FRAGMENT_SHADER
#  define gpu_discard_fragment() discard
#  ifdef GPU_ARB_derivative_control
#    define gpu_dfdx(x) dFdxFine(x)
#    define gpu_dfdy(x) dFdyFine(x)
#  else
#    define gpu_dfdx(x) dFdx(x)
#    define gpu_dfdy(x) dFdy(x)
#  endif
#  define gpu_fwidth(x) fwidth(x)
#else
#  define gpu_discard_fragment()
#  define gpu_dfdx(x) x
#  define gpu_dfdy(x) x
#  define gpu_fwidth(x) x
#endif

uint packSnorm3x10_1x2(float4 v)
{
  int4 vi = int4(round(clamp(v, -1.0f, 1.0f) * float4(511.0f, 511.0f, 511.0f, 1.0f)));
  return uint((vi.x & 0x3FF) << 0 | (vi.y & 0x3FF) << 10 | (vi.z & 0x3FF) << 20 |
              (vi.w & 0x3) << 30);
}

float4 unpackSnorm3x10_1x2(uint data)
{
  uint4 v = uint4(
      data & 0x3FFu, (data >> 10u) & 0x3FFu, (data >> 20u) & 0x3FFu, (data >> 30u) & 0x3u);

  int4 iv = int4(
      int(v.x << 22) >> 22, int(v.y << 22) >> 22, int(v.z << 22) >> 22, int(v.w << 30) >> 30);
  return float4(iv) / float4(0x1FF, 0x1FF, 0x1FF, 0x1);
}

#define FLT_MAX uintBitsToFloat(0x7F7FFFFFu)
#define FLT_MIN uintBitsToFloat(0x00800000u)
#define FLT_EPSILON 1.192092896e-07F
#define SHRT_MAX 0x00007FFF
#define INT_MAX 0x7FFFFFFF
#define USHRT_MAX 0x0000FFFFu
#define UINT_MAX 0xFFFFFFFFu
#define NAN_FLT uintBitsToFloat(0x7FC00000u)
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_glsl_extension.glsl",
    "gpu_shader_glsl_ray_query.glsl",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "string_t",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[
    "#define SHADER_LIBRARY_CREATE_INFO(a)",
    "#define VERTEX_SHADER_CREATE_INFO(a)",
    "#define FRAGMENT_SHADER_CREATE_INFO(a)",
    "#define COMPUTE_SHADER_CREATE_INFO(a)",
];
pub const DEFINES: &[&str] = &[
    "#define constexpr const",
    "#define bool32_t bool",
    "#define bool2 bvec2",
    "#define bool3 bvec3",
    "#define bool4 bvec4",
    "#define float2 vec2",
    "#define float3 vec3",
    "#define float4 vec4",
    "#define int2 ivec2",
    "#define int3 ivec3",
    "#define int4 ivec4",
    "#define uint2 uvec2",
    "#define uint3 uvec3",
    "#define uint4 uvec4",
    "#define packed_float2 float2",
    "#define packed_int2 int2",
    "#define packed_uint2 uint2",
    "#define packed_float3 float3",
    "#define packed_int3 int3",
    "#define packed_uint3 uint3",
    "#define packed_float4 float4",
    "#define packed_int4 int4",
    "#define packed_uint4 uint4",
    "#define float2x2 mat2x2",
    "#define float3x2 mat3x2",
    "#define float4x2 mat4x2",
    "#define float2x3 mat2x3",
    "#define float3x3 mat3x3",
    "#define float4x3 mat4x3",
    "#define float2x4 mat2x4",
    "#define float3x4 mat3x4",
    "#define float4x4 mat4x4",
    "#define char int",
    "#define char2 int2",
    "#define char3 int3",
    "#define char4 int4",
    "#define short int",
    "#define short2 int2",
    "#define short3 int3",
    "#define short4 int4",
    "#define uchar uint",
    "#define uchar2 uint2",
    "#define uchar3 uint3",
    "#define uchar4 uint4",
    "#define ushort uint",
    "#define ushort2 uint2",
    "#define ushort3 uint3",
    "#define ushort4 uint4",
    "#define half float",
    "#define half2 float2",
    "#define half3 float3",
    "#define half4 float4",
    "#define int32_t int",
    "#define uint32_t uint",
    "#define imageStoreFast imageStore",
    "#define imageLoadFast imageLoad",
    "#define sampler2DDepth sampler2D",
    "#define sampler2DArrayDepth sampler2DArray",
    "#define samplerCubeDepth sampler2D",
    "#define samplerCubeArrayDepth sampler2DArray",
    "#define usampler2DArrayAtomic usampler2DArray",
    "#define usampler2DAtomic usampler2D",
    "#define usampler3DAtomic usampler3D",
    "#define isampler2DArrayAtomic isampler2DArray",
    "#define isampler2DAtomic isampler2D",
    "#define isampler3DAtomic isampler3D",
    "#define imageFence(image)",
    "#define select(A, B, mask) mix(A, B, mask)",
    "#define float_array float[]",
    "#define float2_array vec2[]",
    "#define float3_array vec3[]",
    "#define float4_array vec4[]",
    "#define int_array int[]",
    "#define int2_array int2[]",
    "#define int3_array int3[]",
    "#define int4_array int4[]",
    "#define uint_array uint[]",
    "#define uint2_array uint2[]",
    "#define uint3_array uint3[]",
    "#define uint4_array uint4[]",
    "#define bool_array bool[]",
    "#define bool2_array bool2[]",
    "#define bool3_array bool3[]",
    "#define bool4_array bool4[]",
    "#define ARRAY_T(type) type[]",
    "#define ARRAY_V",
    "#define SHADER_LIBRARY_CREATE_INFO(a)",
    "#define VERTEX_SHADER_CREATE_INFO(a)",
    "#define FRAGMENT_SHADER_CREATE_INFO(a)",
    "#define COMPUTE_SHADER_CREATE_INFO(a)",
    "#define ATTR_FALLTHROUGH",
    "#define _in_sta",
    "#define _in_end",
    "#define _out_sta",
    "#define _out_end",
    "#define _inout_sta",
    "#define _inout_end",
    "#define _shared_sta",
    "#define _shared_end",
    "#define _ref(_type, _var) inout _type _var",
    "#define _ctor(_type) _type(",
    "#define _rotc() )",
    "#define specialization_constant_get(create_info, _res) _res",
    "#define shared_variable_get(create_info, _res) _res",
    "#define push_constant_get(create_info, _res) _res",
    "#define interface_get(create_info, _res) _res",
    "#define attribute_get(create_info, _res) _res",
    "#define buffer_get(create_info, _res) _res",
    "#define sampler_get(create_info, _res) _res",
    "#define image_get(create_info, _res) _res",
    "#define srt_access(create_info, _res) access_##create_info##_##_res()",
    "#define resource_table_get(table_type) table_type##_ctor_()",
    "#define static",
    "#define constant",
    "#define device",
    "#define thread",
    "#define threadgroup",
    "#define textureGather0(_tex, _co) textureGather(_tex, _co, 0)",
    "#define textureGather1(_tex, _co) textureGather(_tex, _co, 1)",
    "#define textureGather2(_tex, _co) textureGather(_tex, _co, 2)",
    "#define textureGather3(_tex, _co) textureGather(_tex, _co, 3)",
    "#define saturate(a) clamp(a, 0.0f, 1.0f)",
    "# define GPU_THREAD uint3(gl_VertexID, gpu_InstanceIndex, 0)",
    "# define GPU_THREAD uint3(gl_FragCoord.x, gl_FragCoord.y, 0)",
    "# define GPU_THREAD gl_GlobalInvocationID",
    "# define GPU_THREAD error_not_in_a_shader_question_mark",
    "# define gpu_discard_fragment() discard",
    "# define gpu_dfdx(x) dFdxFine(x)",
    "# define gpu_dfdy(x) dFdyFine(x)",
    "# define gpu_dfdx(x) dFdx(x)",
    "# define gpu_dfdy(x) dFdy(x)",
    "# define gpu_fwidth(x) fwidth(x)",
    "# define gpu_discard_fragment()",
    "# define gpu_dfdx(x) x",
    "# define gpu_dfdy(x) x",
    "# define gpu_fwidth(x) x",
    "#define FLT_MAX uintBitsToFloat(0x7F7FFFFFu)",
    "#define FLT_MIN uintBitsToFloat(0x00800000u)",
    "#define FLT_EPSILON 1.192092896e-07F",
    "#define SHRT_MAX 0x00007FFF",
    "#define INT_MAX 0x7FFFFFFF",
    "#define USHRT_MAX 0x0000FFFFu",
    "#define UINT_MAX 0xFFFFFFFFu",
    "#define NAN_FLT uintBitsToFloat(0x7FC00000u)",
];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "equal", return_type: "bool", params: "string_t a, string_t b", attributes: "" },
    FunctionDesc { name: "as_uint", return_type: "uint", params: "string_t str", attributes: "" },
    FunctionDesc { name: "texelFetchExtend", return_type: "float4", params: "sampler2D samp, int2 texel, int lvl", attributes: "" },
    FunctionDesc { name: "packSnorm3x10_1x2", return_type: "uint", params: "float4 v", attributes: "" },
    FunctionDesc { name: "unpackSnorm3x10_1x2", return_type: "float4", params: "uint data", attributes: "" },
];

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

//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/compat/gpu_shader_cxx_builtin.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/compat/gpu_shader_cxx_builtin.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 328;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: C++ template/operator and backend type surface not fully mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_cxx_matrix.hh"

#define RET \
  { \
    return {}; \
  }

template<typename T, int D> VecBase<bool, D> greaterThan(VecOp<T, D>, VecOp<T, D>) RET;
template<typename T, int D> VecBase<bool, D> lessThan(VecOp<T, D>, VecOp<T, D>) RET;
template<typename T, int D> VecBase<bool, D> lessThanEqual(VecOp<T, D>, VecOp<T, D>) RET;
template<typename T, int D> VecBase<bool, D> greaterThanEqual(VecOp<T, D>, VecOp<T, D>) RET;
template<typename T, int D> VecBase<bool, D> equal(VecOp<T, D>, VecOp<T, D>) RET;
template<typename T, int D> VecBase<bool, D> notEqual(VecOp<T, D>, VecOp<T, D>) RET;
template<int D> bool any(VecOp<bool, D>) RET;
template<int D> bool all(VecOp<bool, D>) RET;

template<int D> VecBase<bool, D> operator!(VecOp<bool, D>) RET;

template<int D> VecBase<int, D> bitCount(VecOp<int, D>) RET;
template<int D> VecBase<int, D> bitCount(VecOp<uint, D>) RET;
template<int D> VecBase<int, D> bitfieldExtract(VecOp<int, D>, int, int) RET;
template<int D> VecBase<uint, D> bitfieldExtract(VecOp<uint, D>, int, int) RET;
template<int D> VecBase<int, D> bitfieldInsert(VecOp<int, D>, VecOp<int, D>, int, int) RET;
template<int D> VecBase<uint, D> bitfieldInsert(VecOp<uint, D>, VecOp<uint, D>, int, int) RET;
template<int D> VecBase<int, D> bitfieldReverse(VecOp<int, D>) RET;
template<int D> VecBase<uint, D> bitfieldReverse(VecOp<uint, D>) RET;
int bitCount(int) RET;
int bitCount(uint) RET;
int bitfieldExtract(int) RET;
uint bitfieldExtract(uint) RET;
int bitfieldInsert(int) RET;
uint bitfieldInsert(uint) RET;
int bitfieldReverse(int) RET;
uint bitfieldReverse(uint) RET;

template<int D> VecBase<int, D> findLSB(VecOp<int, D>) RET;
template<int D> VecBase<int, D> findLSB(VecOp<uint, D>) RET;
template<int D> VecBase<int, D> findMSB(VecOp<int, D>) RET;
template<int D> VecBase<int, D> findMSB(VecOp<uint, D>) RET;
int findLSB(int) RET;
int findLSB(uint) RET;
int findMSB(int) RET;
int findMSB(uint) RET;

namespace glsl {
template<typename T> constexpr T abs(T) RET;

template<typename T> constexpr T ceil(T) RET;
template<typename T> constexpr T exp(T) RET;
template<typename T> constexpr T exp2(T) RET;
template<typename T> constexpr T floor(T) RET;
template<typename T> T fma(T, T, T) RET;
float fma(float, float, float) RET;
template<typename T> T frexp(T, T) RET;
bool isinf(float) RET;
template<int D> VecBase<bool, D> isinf(VecOp<float, D>) RET;
bool isnan(float) RET;
template<int D> VecBase<bool, D> isnan(VecOp<float, D>) RET;
template<typename T> constexpr T log(T) RET;
template<typename T> constexpr T log2(T) RET;
template<typename T> T modf(T, T &) RET;
template<typename T, typename U> constexpr T pow(T, U) RET;
template<typename T> constexpr T round(T) RET;
template<typename T> constexpr T sqrt(T) RET;
template<typename T> constexpr T trunc(T) RET;
template<typename T, typename U> T ldexp(T, U) RET;

template<typename T> constexpr T acos(T) RET;
template<typename T> T acosh(T) RET;
template<typename T> constexpr T asin(T) RET;
template<typename T> T asinh(T) RET;
template<typename T> T atan(T, T) RET;
template<typename T> T atan(T) RET;
template<typename T> T atanh(T) RET;
template<typename T> constexpr T cos(T) RET;
template<typename T> T cosh(T) RET;
template<typename T> constexpr T sin(T) RET;
template<typename T> T sinh(T) RET;
template<typename T> T tan(T) RET;
template<typename T> T tanh(T) RET;
}

#define abs glsl::abs
#define ceil glsl::ceil
#define exp glsl::exp
#define exp2 glsl::exp2
#define floor glsl::floor
#define fma glsl::fma
#define frexp glsl::frexp
#define isinf glsl::isinf
#define isnan glsl::isnan
#define log glsl::log
#define log2 glsl::log2
#define modf glsl::modf
#define pow glsl::pow
#define round glsl::round
#define sqrt glsl::sqrt
#define trunc glsl::trunc
#define ldexp glsl::ldexp
#define acos glsl::acos
#define acosh glsl::acosh
#define asin glsl::asin
#define asinh glsl::asinh
#define atan glsl::atan
#define atanh glsl::atanh
#define cos glsl::cos
#define cosh glsl::cosh
#define sin glsl::sin
#define sinh glsl::sinh
#define tan glsl::tan
#define tanh glsl::tanh

template<typename T> constexpr T max(T, T) RET;
template<typename T> constexpr T min(T, T) RET;
template<typename T> constexpr T sign(T) RET;
template<typename T, typename U> constexpr T clamp(T, U, U) RET;
template<typename T> constexpr T clamp(T, float, float) RET;
template<typename T, typename U> constexpr T max(T, U) RET;
template<typename T, typename U> constexpr T min(T, U) RET;

template<typename T> T fract(T) RET;
template<typename T> constexpr T inversesqrt(T) RET;
constexpr float mod(float, float) RET;
template<int D> VecBase<float, D> constexpr mod(VecOp<float, D>, float) RET;
template<int D> VecBase<float, D> constexpr mod(VecOp<float, D>, VecOp<float, D>) RET;
template<typename T> T smoothstep(T, T, T) RET;
float step(float, float) RET;
template<int D> VecBase<float, D> step(VecOp<float, D>, VecOp<float, D>) RET;
template<int D> VecBase<float, D> step(float, VecOp<float, D>) RET;
float smoothstep(float, float, float) RET;
template<int D> VecBase<float, D> smoothstep(float, float, VecOp<float, D>) RET;

template<typename T> constexpr T degrees(T) RET;
template<typename T> constexpr T radians(T) RET;

float mix(float, float, float) RET;
template<int D> VecBase<float, D> mix(VecOp<float, D>, VecOp<float, D>, float) RET;
template<int D> VecBase<float, D> mix(VecOp<float, D>, VecOp<float, D>, VecOp<float, D>) RET;
template<typename T, int D> VecBase<T, D> mix(VecOp<T, D>, VecOp<T, D>, VecOp<bool, D>) RET;

#define select(A, B, C) mix(A, B, C)
#define saturate(a) clamp(a, 0.0f, 1.0f)

VecBase<float, 3> cross(VecOp<float, 3>, VecOp<float, 3>) RET;
template<int D> float dot(VecOp<float, D>, VecOp<float, D>) RET;
float distance(float, float) RET;
template<int D> float distance(VecOp<float, D>, VecOp<float, D>) RET;
template<int D> float length(VecOp<float, D>) RET;
template<int D> VecBase<float, D> normalize(VecOp<float, D>) RET;

template<int D> VecBase<int, D> floatBitsToInt(VecOp<float, D>) RET;
template<int D> VecBase<uint, D> floatBitsToUint(VecOp<float, D>) RET;
template<int D> VecBase<float, D> intBitsToFloat(VecOp<int, D>) RET;
template<int D> VecBase<float, D> uintBitsToFloat(VecOp<uint, D>) RET;
constexpr int floatBitsToInt(float) RET;
constexpr uint floatBitsToUint(float) RET;
constexpr float intBitsToFloat(int) RET;
constexpr float uintBitsToFloat(uint) RET;

#define EQ_OP(type, ...) \
  inline bool operator==(type a, type b) \
  { \
    return __VA_ARGS__; \
  }
EQ_OP(float2x2, all(equal(a[0], b[0])) && all(equal(a[1], b[1])))
EQ_OP(float2x3, all(equal(a[0], b[0])) && all(equal(a[1], b[1])))
EQ_OP(float2x4, all(equal(a[0], b[0])) && all(equal(a[1], b[1])))
EQ_OP(float3x2, all(equal(a[0], b[0])) && all(equal(a[1], b[1])) && all(equal(a[2], b[2])))
EQ_OP(float3x3, all(equal(a[0], b[0])) && all(equal(a[1], b[1])) && all(equal(a[2], b[2])))
EQ_OP(float3x4, all(equal(a[0], b[0])) && all(equal(a[1], b[1])) && all(equal(a[2], b[2])))
EQ_OP(float4x2,
      all(equal(a[0], b[0])) && all(equal(a[1], b[1])) && all(equal(a[2], b[2])) &&
          all(equal(a[3], b[3])))
EQ_OP(float4x3,
      all(equal(a[0], b[0])) && all(equal(a[1], b[1])) && all(equal(a[2], b[2])) &&
          all(equal(a[3], b[3])))
EQ_OP(float4x4,
      all(equal(a[0], b[0])) && all(equal(a[1], b[1])) && all(equal(a[2], b[2])) &&
          all(equal(a[3], b[3])))
#undef EQ_OP

template<int C, int R> float determinant(MatBase<C, R>) RET;
template<int C, int R> MatBase<C, R> inverse(MatBase<C, R>) RET;
template<int C, int R> MatBase<R, C> transpose(MatBase<C, R>) RET;

template<typename T> T gpu_dfdx(T) RET;
template<typename T> T gpu_dfdy(T) RET;
template<typename T> T gpu_fwidth(T) RET;

void gpu_discard_fragment() {}

template<typename T, int D> VecBase<T, D> faceforward(VecOp<T, D>, VecOp<T, D>, VecOp<T, D>) RET;
template<typename T, int D> VecBase<T, D> reflect(VecOp<T, D>, VecOp<T, D>) RET;
template<typename T, int D> VecBase<T, D> refract(VecOp<T, D>, VecOp<T, D>, float) RET;

int atomicAdd(int &, int) RET;
int atomicAnd(int &, int) RET;
int atomicOr(int &, int) RET;
int atomicXor(int &, int) RET;
int atomicMin(int &, int) RET;
int atomicMax(int &, int) RET;
int atomicExchange(int &, int) RET;
int atomicCompSwap(int &, int, int) RET;
uint atomicAdd(uint &, uint) RET;
uint atomicAnd(uint &, uint) RET;
uint atomicOr(uint &, uint) RET;
uint atomicXor(uint &, uint) RET;
uint atomicMin(uint &, uint) RET;
uint atomicMax(uint &, uint) RET;
uint atomicExchange(uint &, uint) RET;
uint atomicCompSwap(uint &, uint, uint) RET;

uint packHalf2x16(float2) RET;
uint packUnorm2x16(float2) RET;
uint packSnorm2x16(float2) RET;
uint packUnorm4x8(float4) RET;
uint packSnorm4x8(float4) RET;
uint packSnorm3x10_1x2(float4) RET;
float2 unpackHalf2x16(uint) RET;
float2 unpackUnorm2x16(uint) RET;
float2 unpackSnorm2x16(uint) RET;
float4 unpackUnorm4x8(uint) RET;
float4 unpackSnorm4x8(uint) RET;
float4 unpackSnorm3x10_1x2(uint) RET;

void barrier() {}
void memoryBarrier() {}
void memoryBarrierShared() {}
void memoryBarrierImage() {}
void memoryBarrierBuffer() {}
void groupMemoryBarrier() {}

struct rayQuery {};
struct accelerationStructure {};

const uint gpu_RayFlagsNone = 0u;
const uint gpu_RayFlagsOpaque = 0x00000001u;
const uint gpu_RayFlagsNoOpaque = 0x00000002u;
const uint gpu_RayFlagsTerminateOnFirstHit = 0x00000004u;
const uint gpu_RayFlagsSkipClosestHitShader = 0x00000008u;
const uint gpu_RayFlagsCullBackFacingTriangles = 0x00000010u;
const uint gpu_RayFlagsCullFrontFacingTriangles = 0x00000020u;
const uint gpu_RayFlagsCullOpaque = 0x00000040u;
const uint gpu_RayFlagsCullNoOpaque = 0x00000080u;

const uint gpu_RayQueryCommittedIntersectionNone = 0u;
const uint gpu_RayQueryCommittedIntersectionTriangle = 1u;
const uint gpu_RayQueryCommittedIntersectionGenerated = 2u;

const uint gpu_RayQueryCandidateIntersectionTriangle = 1u;
const uint gpu_RayQueryCandidateIntersectionAABB = 2u;

void rayQueryInitialize(rayQuery ,
                        accelerationStructure ,
                        uint ,
                        uint ,
                        float3 ,
                        float ,
                        float3 ,
                        float ) {};
bool rayQueryProceed(rayQuery ) RET;
void rayQueryTerminate(rayQuery ) {}
void rayQueryGenerateIntersection(rayQuery , float ) {}
void rayQueryConfirmIntersection(rayQuery ) {}
uint rayQueryGetIntersectionType(rayQuery , bool ) RET;
float rayQueryGetRayTMin(rayQuery ) RET;

#if 0
uint rayQueryGetRayFlags(rayQuery ) RET;
#endif
float3 rayQueryGetWorldRayOrigin(rayQuery ) RET;
float3 rayQueryGetWorldRayDirection(rayQuery ) RET;
float rayQueryGetIntersectionT(rayQuery , bool ) RET;
uint rayQueryGetIntersectionInstanceCustomIndex(rayQuery , bool ) RET;
uint rayQueryGetIntersectionInstanceId(rayQuery , bool ) RET;

#if 0
uint rayQueryGetIntersectionInstanceShaderBindingTableRecordOffset(rayQuery ,
                                                                      bool ) RET;
#endif
uint rayQueryGetIntersectionGeometryIndex(rayQuery , bool ) RET;
uint rayQueryGetIntersectionPrimitiveIndex(rayQuery , bool ) RET;
float2 rayQueryGetIntersectionBarycentrics(rayQuery , bool ) RET;
bool rayQueryGetIntersectionFrontFace(rayQuery , bool ) RET;
bool rayQueryGetIntersectionCandidateAABBOpaque(rayQuery ) RET;
float3 rayQueryGetIntersectionObjectRayDirection(rayQuery , bool ) RET;
float3 rayQueryGetIntersectionObjectRayOrigin(rayQuery , bool ) RET;
float4x3 rayQueryGetIntersectionObjectToWorld(rayQuery , bool ) RET;
float4x3 rayQueryGetIntersectionWorldToObject(rayQuery , bool ) RET;

#undef RET
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_cxx_matrix.hh",
];
pub const NAMESPACES: &[&str] = &[
    "glsl",
];
pub const STRUCTS: &[&str] = &[
    "accelerationStructure",
    "rayQuery",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define abs glsl::abs",
    "#define ceil glsl::ceil",
    "#define exp glsl::exp",
    "#define exp2 glsl::exp2",
    "#define floor glsl::floor",
    "#define fma glsl::fma",
    "#define frexp glsl::frexp",
    "#define isinf glsl::isinf",
    "#define isnan glsl::isnan",
    "#define log glsl::log",
    "#define log2 glsl::log2",
    "#define modf glsl::modf",
    "#define pow glsl::pow",
    "#define round glsl::round",
    "#define sqrt glsl::sqrt",
    "#define trunc glsl::trunc",
    "#define ldexp glsl::ldexp",
    "#define acos glsl::acos",
    "#define acosh glsl::acosh",
    "#define asin glsl::asin",
    "#define asinh glsl::asinh",
    "#define atan glsl::atan",
    "#define atanh glsl::atanh",
    "#define cos glsl::cos",
    "#define cosh glsl::cosh",
    "#define sin glsl::sin",
    "#define sinh glsl::sinh",
    "#define tan glsl::tan",
    "#define tanh glsl::tanh",
    "#define select(A, B, C) mix(A, B, C)",
    "#define saturate(a) clamp(a, 0.0f, 1.0f)",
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
    FunctionDesc { name: "gpu_discard_fragment", return_type: "void", params: "", attributes: "" },
    FunctionDesc { name: "barrier", return_type: "void", params: "", attributes: "" },
    FunctionDesc { name: "memoryBarrier", return_type: "void", params: "", attributes: "" },
    FunctionDesc { name: "memoryBarrierShared", return_type: "void", params: "", attributes: "" },
    FunctionDesc { name: "memoryBarrierImage", return_type: "void", params: "", attributes: "" },
    FunctionDesc { name: "memoryBarrierBuffer", return_type: "void", params: "", attributes: "" },
    FunctionDesc { name: "groupMemoryBarrier", return_type: "void", params: "", attributes: "" },
    FunctionDesc { name: "rayQueryInitialize", return_type: "void", params: "rayQuery , accelerationStructure , uint , uint , float3 , float , float3 , float", attributes: "" },
    FunctionDesc { name: "rayQueryTerminate", return_type: "void", params: "rayQuery", attributes: "" },
    FunctionDesc { name: "rayQueryGenerateIntersection", return_type: "void", params: "rayQuery , float", attributes: "" },
    FunctionDesc { name: "rayQueryConfirmIntersection", return_type: "void", params: "rayQuery", attributes: "" },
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

pub fn radians(degrees: f32) -> f32 { degrees * (std::f32::consts::PI / 180.0) }
pub fn degrees(radians_: f32) -> f32 { radians_ * (180.0 / std::f32::consts::PI) }
pub fn inverse_sqrt(x: f32) -> f32 { 1.0 / x.sqrt() }
pub fn fractf(x: f32) -> f32 { x - x.floor() }
pub fn signf(x: f32) -> f32 { if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 } }
pub fn float_bits_to_int(x: f32) -> i32 { x.to_bits() as i32 }
pub fn int_bits_to_float(x: i32) -> f32 { f32::from_bits(x as u32) }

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

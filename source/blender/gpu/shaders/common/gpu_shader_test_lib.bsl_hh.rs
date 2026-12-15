//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_test_lib.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_test_lib.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 293;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU test harness execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"
#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_matrix_compare.bsl.hh"
#include "gpu_shader_math_vector_compare.bsl.hh"

#include "GPU_shader_shared.hh"

#ifndef GPU_METAL
bool is_integer(bool ) { return true; }
#endif
bool is_integer(uint ) { return true; }
bool is_integer(int ) { return true; }
bool is_integer(float ) { return false; }
bool is_integer(int2 ) { return true; }
bool is_integer(int3 ) { return true; }
bool is_integer(int4 ) { return true; }
bool is_integer(uint2 ) { return true; }
bool is_integer(uint3 ) { return true; }
bool is_integer(uint4 ) { return true; }
bool is_integer(float2 ) { return false; }
bool is_integer(float3 ) { return false; }
bool is_integer(float4 ) { return false; }
bool is_integer(float2x2 ) { return false; }
bool is_integer(float2x3 ) { return false; }
bool is_integer(float2x4 ) { return false; }
bool is_integer(float3x2 ) { return false; }
bool is_integer(float3x3 ) { return false; }
bool is_integer(float3x4 ) { return false; }
bool is_integer(float4x2 ) { return false; }
bool is_integer(float4x3 ) { return false; }
bool is_integer(float4x4 ) { return false; }

int mat_row_len(float2x2 ) { return 2; }
int mat_row_len(float2x3 ) { return 3; }
int mat_row_len(float2x4 ) { return 4; }
int mat_row_len(float3x2 ) { return 2; }
int mat_row_len(float3x3 ) { return 3; }
int mat_row_len(float3x4 ) { return 4; }
int mat_row_len(float4x2 ) { return 2; }
int mat_row_len(float4x3 ) { return 3; }
int mat_row_len(float4x4 ) { return 4; }

int mat_col_len(float2x2 ) { return 2; }
int mat_col_len(float2x3 ) { return 2; }
int mat_col_len(float2x4 ) { return 2; }
int mat_col_len(float3x2 ) { return 3; }
int mat_col_len(float3x3 ) { return 3; }
int mat_col_len(float3x4 ) { return 3; }
int mat_col_len(float4x2 ) { return 4; }
int mat_col_len(float4x3 ) { return 4; }
int mat_col_len(float4x4 ) { return 4; }
int mat_col_len(int2 ) { return 2; }
int mat_col_len(int3 ) { return 3; }
int mat_col_len(int4 ) { return 4; }
int mat_col_len(uint2 ) { return 2; }
int mat_col_len(uint3 ) { return 3; }
int mat_col_len(uint4 ) { return 4; }
int mat_col_len(float2 ) { return 2; }
int mat_col_len(float3 ) { return 3; }
int mat_col_len(float4 ) { return 4; }

#ifndef GPU_METAL
uint to_type(bool ) { return TEST_TYPE_BOOL; }
#endif
uint to_type(uint ) { return TEST_TYPE_UINT; }
uint to_type(int ) { return TEST_TYPE_INT; }
uint to_type(float ) { return TEST_TYPE_FLOAT; }
uint to_type(int2 ) { return TEST_TYPE_IVEC2; }
uint to_type(int3 ) { return TEST_TYPE_IVEC3; }
uint to_type(int4 ) { return TEST_TYPE_IVEC4; }
uint to_type(uint2 ) { return TEST_TYPE_UVEC2; }
uint to_type(uint3 ) { return TEST_TYPE_UVEC3; }
uint to_type(uint4 ) { return TEST_TYPE_UVEC4; }
uint to_type(float2 ) { return TEST_TYPE_VEC2; }
uint to_type(float3 ) { return TEST_TYPE_VEC3; }
uint to_type(float4 ) { return TEST_TYPE_VEC4; }
uint to_type(float2x2 ) { return TEST_TYPE_MAT2X2; }
uint to_type(float2x3 ) { return TEST_TYPE_MAT2X3; }
uint to_type(float2x4 ) { return TEST_TYPE_MAT2X4; }
uint to_type(float3x2 ) { return TEST_TYPE_MAT3X2; }
uint to_type(float3x3 ) { return TEST_TYPE_MAT3X3; }
uint to_type(float3x4 ) { return TEST_TYPE_MAT3X4; }
uint to_type(float4x2 ) { return TEST_TYPE_MAT4X2; }
uint to_type(float4x3 ) { return TEST_TYPE_MAT4X3; }
uint to_type(float4x4 ) { return TEST_TYPE_MAT4X4; }

template<typename T> TestOutputRawData write_matrix(T v)
{
  TestOutputRawData raw;
  for (int c = 0; c < mat_col_len(v); c++) {
    for (int r = 0; r < mat_row_len(v); r++) {
      raw.data[c * mat_row_len(v) + r] = floatBitsToUint(v[c][r]);
    }
  }
  return raw;
}

template<typename T> TestOutputRawData write_float_vector(T v)
{
  TestOutputRawData raw;
  for (int c = 0; c < mat_col_len(v); c++) {
    raw.data[c] = floatBitsToUint(v[c]);
  }
  return raw;
}

template<typename T> TestOutputRawData write_int_vector(T v)
{
  TestOutputRawData raw;
  for (int c = 0; c < mat_col_len(v); c++) {
    raw.data[c] = uint(v[c]);
  }
  return raw;
}

TestOutputRawData write_float_scalar(float v)
{
  TestOutputRawData raw;
  raw.data[0] = floatBitsToUint(v);
  return raw;
}

TestOutputRawData write_int_scalar(uint v)
{
  TestOutputRawData raw;
  raw.data[0] = v;
  return raw;
}

template TestOutputRawData write_matrix<float2x2>(float2x2 v);
template TestOutputRawData write_matrix<float2x3>(float2x3 v);
template TestOutputRawData write_matrix<float2x4>(float2x4 v);
template TestOutputRawData write_matrix<float3x2>(float3x2 v);
template TestOutputRawData write_matrix<float3x3>(float3x3 v);
template TestOutputRawData write_matrix<float3x4>(float3x4 v);
template TestOutputRawData write_matrix<float4x2>(float4x2 v);
template TestOutputRawData write_matrix<float4x3>(float4x3 v);
template TestOutputRawData write_matrix<float4x4>(float4x4 v);
template TestOutputRawData write_float_vector<float2>(float2 v);
template TestOutputRawData write_float_vector<float3>(float3 v);
template TestOutputRawData write_float_vector<float4>(float4 v);
template TestOutputRawData write_int_vector<uint2>(uint2 v);
template TestOutputRawData write_int_vector<uint3>(uint3 v);
template TestOutputRawData write_int_vector<uint4>(uint4 v);

#ifndef GPU_METAL
TestOutputRawData as_raw_data(bool v) { return write_int_scalar(uint(v)); }
#endif
TestOutputRawData as_raw_data(uint v) { return write_int_scalar(v); }
TestOutputRawData as_raw_data(int v) { return write_int_scalar(uint(v)); }
TestOutputRawData as_raw_data(float v) { return write_float_scalar(v); }
TestOutputRawData as_raw_data(int2 v) { return write_int_vector(uint2(v)); }
TestOutputRawData as_raw_data(int3 v) { return write_int_vector(uint3(v)); }
TestOutputRawData as_raw_data(int4 v) { return write_int_vector(uint4(v)); }
TestOutputRawData as_raw_data(uint2 v) { return write_int_vector(v); }
TestOutputRawData as_raw_data(uint3 v) { return write_int_vector(v); }
TestOutputRawData as_raw_data(uint4 v) { return write_int_vector(v); }
TestOutputRawData as_raw_data(float2 v) { return write_float_vector(v); }
TestOutputRawData as_raw_data(float3 v) { return write_float_vector(v); }
TestOutputRawData as_raw_data(float4 v) { return write_float_vector(v); }
TestOutputRawData as_raw_data(float2x2 v) { return write_matrix(v); }
TestOutputRawData as_raw_data(float2x3 v) { return write_matrix(v); }
TestOutputRawData as_raw_data(float2x4 v) { return write_matrix(v); }
TestOutputRawData as_raw_data(float3x2 v) { return write_matrix(v); }
TestOutputRawData as_raw_data(float3x3 v) { return write_matrix(v); }
TestOutputRawData as_raw_data(float3x4 v) { return write_matrix(v); }
TestOutputRawData as_raw_data(float4x2 v) { return write_matrix(v); }
TestOutputRawData as_raw_data(float4x3 v) { return write_matrix(v); }
TestOutputRawData as_raw_data(float4x4 v) { return write_matrix(v); }

template<typename T> TestOutput EXPECT_EQ(T result, T expect)
{
  return test_output(as_raw_data(result), as_raw_data(expect), result == expect, to_type(result));
}
template<typename T> TestOutput EXPECT_NE(T result, T expect)
{
  return test_output(as_raw_data(result), as_raw_data(expect), result != expect, to_type(result));
}
template<typename T> TestOutput EXPECT_LE(T result, T expect)
{
  return test_output(as_raw_data(result), as_raw_data(expect), result <= expect, to_type(result));
}
template<typename T> TestOutput EXPECT_LT(T result, T expect)
{
  return test_output(as_raw_data(result), as_raw_data(expect), result < expect, to_type(result));
}
template<typename T> TestOutput EXPECT_GE(T result, T expect)
{
  return test_output(as_raw_data(result), as_raw_data(expect), result >= expect, to_type(result));
}
template<typename T> TestOutput EXPECT_GT(T result, T expect)
{
  return test_output(as_raw_data(result), as_raw_data(expect), result > expect, to_type(result));
}

template TestOutput EXPECT_EQ<float>(float, float);
template TestOutput EXPECT_EQ<int>(int, int);
template TestOutput EXPECT_EQ<uint>(uint, uint);
template TestOutput EXPECT_NE<float>(float, float);
template TestOutput EXPECT_NE<int>(int, int);
template TestOutput EXPECT_NE<uint>(uint, uint);
template TestOutput EXPECT_LE<float>(float, float);
template TestOutput EXPECT_LE<int>(int, int);
template TestOutput EXPECT_LE<uint>(uint, uint);
template TestOutput EXPECT_LT<float>(float, float);
template TestOutput EXPECT_LT<int>(int, int);
template TestOutput EXPECT_LT<uint>(uint, uint);
template TestOutput EXPECT_GE<float>(float, float);
template TestOutput EXPECT_GE<int>(int, int);
template TestOutput EXPECT_GE<uint>(uint, uint);
template TestOutput EXPECT_GT<float>(float, float);
template TestOutput EXPECT_GT<int>(int, int);
template TestOutput EXPECT_GT<uint>(uint, uint);

template<> TestOutput EXPECT_EQ<int2>(int2 result, int2 expect)
{
  return test_output(
      as_raw_data(result), as_raw_data(expect), all(equal(result, expect)), to_type(result));
}
template<> TestOutput EXPECT_EQ<int3>(int3 result, int3 expect)
{
  return test_output(
      as_raw_data(result), as_raw_data(expect), all(equal(result, expect)), to_type(result));
}
template<> TestOutput EXPECT_EQ<int4>(int4 result, int4 expect)
{
  return test_output(
      as_raw_data(result), as_raw_data(expect), all(equal(result, expect)), to_type(result));
}

template<> TestOutput EXPECT_EQ<uint2>(uint2 result, uint2 expect)
{
  return test_output(
      as_raw_data(result), as_raw_data(expect), all(equal(result, expect)), to_type(result));
}
template<> TestOutput EXPECT_EQ<uint3>(uint3 result, uint3 expect)
{
  return test_output(
      as_raw_data(result), as_raw_data(expect), all(equal(result, expect)), to_type(result));
}
template<> TestOutput EXPECT_EQ<uint4>(uint4 result, uint4 expect)
{
  return test_output(
      as_raw_data(result), as_raw_data(expect), all(equal(result, expect)), to_type(result));
}

TestOutput EXPECT_TRUE(bool result)
{
  return test_output(as_raw_data(result), as_raw_data(true), result, to_type(result));
}
TestOutput EXPECT_FALSE(bool result)
{
  return test_output(as_raw_data(result), as_raw_data(false), !result, to_type(result));
}

template<typename T> TestOutput EXPECT_NEAR(T result, T expect, float threshold)
{
  return test_output(as_raw_data(result),
                     as_raw_data(expect),
                     is_equal(result, expect, threshold),
                     to_type(result));
}
template TestOutput EXPECT_NEAR<float>(float, float, float);
template TestOutput EXPECT_NEAR<float2>(float2, float2, float);
template TestOutput EXPECT_NEAR<float3>(float3, float3, float);
template TestOutput EXPECT_NEAR<float4>(float4, float4, float);
template TestOutput EXPECT_NEAR<float2x2>(float2x2, float2x2, float);
template TestOutput EXPECT_NEAR<float3x3>(float3x3, float3x3, float);
template TestOutput EXPECT_NEAR<float4x4>(float4x4, float4x4, float);

struct ShaderTestOutput {
  [[storage(0, write)]] TestOutput (&out_test)[];
};

#define TEST(a, b)
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "gpu_shader_math_base.bsl.hh",
    "gpu_shader_math_matrix_compare.bsl.hh",
    "gpu_shader_math_vector_compare.bsl.hh",
    "GPU_shader_shared.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "ShaderTestOutput",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "storage",
    "write)",
];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define TEST(a, b)",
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
    FunctionDesc { name: "is_integer", return_type: "bool", params: "bool", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "uint", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "int", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "int2", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "int3", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "int4", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "uint2", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "uint3", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "uint4", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float2", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float3", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float4", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float2x2", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float2x3", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float2x4", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float3x2", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float3x3", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float3x4", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float4x2", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float4x3", attributes: "" },
    FunctionDesc { name: "is_integer", return_type: "bool", params: "float4x4", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float2x2", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float2x3", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float2x4", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float3x2", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float3x3", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float3x4", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float4x2", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float4x3", attributes: "" },
    FunctionDesc { name: "mat_row_len", return_type: "int", params: "float4x4", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float2x2", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float2x3", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float2x4", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float3x2", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float3x3", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float3x4", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float4x2", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float4x3", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float4x4", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "int2", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "int3", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "int4", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "uint2", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "uint3", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "uint4", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float2", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float3", attributes: "" },
    FunctionDesc { name: "mat_col_len", return_type: "int", params: "float4", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "bool", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "uint", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "int", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "int2", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "int3", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "int4", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "uint2", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "uint3", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "uint4", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float2", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float3", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float4", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float2x2", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float2x3", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float2x4", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float3x2", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float3x3", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float3x4", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float4x2", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float4x3", attributes: "" },
    FunctionDesc { name: "to_type", return_type: "uint", params: "float4x4", attributes: "" },
    FunctionDesc { name: "write_matrix", return_type: "TestOutputRawData", params: "T v", attributes: "" },
    FunctionDesc { name: "write_float_vector", return_type: "TestOutputRawData", params: "T v", attributes: "" },
    FunctionDesc { name: "write_int_vector", return_type: "TestOutputRawData", params: "T v", attributes: "" },
    FunctionDesc { name: "write_float_scalar", return_type: "TestOutputRawData", params: "float v", attributes: "" },
    FunctionDesc { name: "write_int_scalar", return_type: "TestOutputRawData", params: "uint v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "bool v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "uint v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "int v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "int2 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "int3 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "int4 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "uint2 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "uint3 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "uint4 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float2 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float3 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float4 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float2x2 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float2x3 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float2x4 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float3x2 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float3x3 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float3x4 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float4x2 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float4x3 v", attributes: "" },
    FunctionDesc { name: "as_raw_data", return_type: "TestOutputRawData", params: "float4x4 v", attributes: "" },
    FunctionDesc { name: "EXPECT_EQ", return_type: "TestOutput", params: "T result, T expect", attributes: "" },
    FunctionDesc { name: "EXPECT_NE", return_type: "TestOutput", params: "T result, T expect", attributes: "" },
    FunctionDesc { name: "EXPECT_LE", return_type: "TestOutput", params: "T result, T expect", attributes: "" },
    FunctionDesc { name: "EXPECT_LT", return_type: "TestOutput", params: "T result, T expect", attributes: "" },
    FunctionDesc { name: "EXPECT_GE", return_type: "TestOutput", params: "T result, T expect", attributes: "" },
    FunctionDesc { name: "EXPECT_GT", return_type: "TestOutput", params: "T result, T expect", attributes: "" },
    FunctionDesc { name: "EXPECT_TRUE", return_type: "TestOutput", params: "bool result", attributes: "" },
    FunctionDesc { name: "EXPECT_FALSE", return_type: "TestOutput", params: "bool result", attributes: "" },
    FunctionDesc { name: "EXPECT_NEAR", return_type: "TestOutput", params: "T result, T expect, float threshold", attributes: "" },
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

pub fn approx_eq(a: f32, b: f32, eps: f32) -> bool { (a - b).abs() <= eps }
pub fn approx_eq3(a: Vec3, b: Vec3, eps: f32) -> bool {
    approx_eq(a[0], b[0], eps) && approx_eq(a[1], b[1], eps) && approx_eq(a[2], b[2], eps)
}
pub fn test_passed(failures: u32) -> bool { failures == 0 }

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

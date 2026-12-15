//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_matrix_svd.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_matrix_svd.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 194;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Jacobi SVD iteration not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_matrix_construct.bsl.hh"
#include "gpu_shader_math_vector_reduce.bsl.hh"
#include "gpu_shader_utildefines.bsl.hh"

float3x3 jacobi_rotate_left_3x3(float3x3 matrix, int p, int q, float2x2 rotation)
{
  float3x3 result = matrix;
  const float3 row_p = float3(matrix[0][p], matrix[1][p], matrix[2][p]);
  const float3 row_q = float3(matrix[0][q], matrix[1][q], matrix[2][q]);

  const float3 new_row_p = rotation[0][0] * row_p + rotation[1][0] * row_q;
  const float3 new_row_q = rotation[0][1] * row_p + rotation[1][1] * row_q;

  result[0][p] = new_row_p[0];
  result[1][p] = new_row_p[1];
  result[2][p] = new_row_p[2];
  result[0][q] = new_row_q[0];
  result[1][q] = new_row_q[1];
  result[2][q] = new_row_q[2];
  return result;
}

float3x3 jacobi_rotate_right_3x3(float3x3 matrix, int p, int q, float2x2 rotation)
{
  float3x3 result = matrix;
  const float3 col_p = matrix[p];
  const float3 col_q = matrix[q];

  result[p] = rotation[0][0] * col_p + rotation[0][1] * col_q;
  result[q] = rotation[1][0] * col_p + rotation[1][1] * col_q;
  return result;
}

float2x2 construct_jacobi_rotation(float x, float y, float z)
{

  const float off_diagonal = 2.0f * abs(y);
  if (off_diagonal < FLT_MIN) {
    return float2x2(1.0f);
  }

  const float tau = (x - z) / off_diagonal;
  const float w = sqrt(tau * tau + 1.0f);
  const float t = 1.0f / (tau > 0.0f ? (tau + w) : (tau - w));

  const float sign_t = t > 0.0f ? 1.0f : -1.0f;
  const float c = 1.0f / sqrt(t * t + 1.0f);
  const float s = -sign_t * sign(y) * abs(t) * c;
  return float2x2(c, -s, s, c);
}

void jacobi_svd_2x2(float3x3 matrix, int p, int q, float2x2 &j_left, float2x2 &j_right)
{
  float2x2 block;
  block[0] = float2(matrix[p][p], matrix[p][q]);
  block[1] = float2(matrix[q][p], matrix[q][q]);

  const float t = block[0][0] + block[1][1];
  const float d = block[0][1] - block[1][0];
  float2x2 rotation;
  if (abs(d) < FLT_MIN) {
    rotation = float2x2(1.0f);
  }
  else {
    const float u = t / d;
    const float tmp = sqrt(1.0f + u * u);
    rotation = float2x2(u / tmp, -(1.0f / tmp), 1.0f / tmp, u / tmp);
  }

  block = rotation * block;
  j_right = construct_jacobi_rotation(block[0][0], block[0][1], block[1][1]);
  j_left = rotation * transpose(j_right);
}

void jacobi_svd_3x3(float3x3 A, float3x3 &U, float3 &S, float3x3 &V)
{
  constexpr float convergence_epsilon = 2.0f * FLT_EPSILON;
  const float zero_threshold = FLT_MIN;

  constexpr int max_sweeps = 80;

  float scale = reduce_max(
      float3(reduce_max(abs(A[0])), reduce_max(abs(A[1])), reduce_max(abs(A[2]))));
  if (scale == 0.0f) {
    scale = 1.0f;
  }

  A = A * (1.0f / scale);
  U = mat3x3_identity();
  V = mat3x3_identity();
  float max_diag_entry = max(max(abs(A[0][0]), abs(A[1][1])), abs(A[2][2]));

  for (int i = 0; i < max_sweeps; i++) {
    bool finished = true;

    for (int p = 1; p < 3; p++) {
      for (int q = 0; q < p; q++) {
        const float threshold = max(zero_threshold, convergence_epsilon * max_diag_entry);

        if (abs(A[q][p]) > threshold || abs(A[p][q]) > threshold) {
          finished = false;

          float2x2 j_left;
          float2x2 j_right;
          jacobi_svd_2x2(A, p, q, j_left, j_right);

          A = jacobi_rotate_left_3x3(A, p, q, j_left);
          U = jacobi_rotate_right_3x3(U, p, q, transpose(j_left));

          A = jacobi_rotate_right_3x3(A, p, q, j_right);
          V = jacobi_rotate_right_3x3(V, p, q, j_right);

          max_diag_entry = max(max(abs(A[0][0]), abs(A[1][1])), abs(A[2][2]));
        }
      }
    }

    if (finished) {
      break;
    }
  }

  S = float3(0.0f);
  for (int i = 0; i < 3; i++) {
    const float a = A[i][i];
    S[i] = abs(a);
    if (a < 0.0f) {
      U[i] = -U[i];
    }
  }

  S = S * scale;

  for (int i = 0; i < 3; i++) {
    float max_val = 0.0f;
    int pos = i;
    for (int j = i; j < 3; j++) {
      const float val = S[j];
      if (val > max_val) {
        max_val = val;
        pos = j;
      }
    }
    if (max_val == 0.0f) {
      break;
    }
    if (pos != i) {
      const float tmp_s = S[i];
      S[i] = S[pos];
      S[pos] = tmp_s;

      const float3 tmp_u = U[i];
      U[i] = U[pos];
      U[pos] = tmp_u;

      const float3 tmp_v = V[i];
      V[i] = V[pos];
      V[pos] = tmp_v;
    }
  }
}

[[node]]
void matrix_svd(float4x4 matrix, float4x4 &U, float3 &S, float4x4 &V)
{
  const float3x3 A = to_float3x3(matrix);
  float3x3 U3;
  float3x3 V3;
  jacobi_svd_3x3(A, U3, S, V3);
  U = to_float4x4(U3);
  V = to_float4x4(V3);
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_matrix_construct.bsl.hh",
    "gpu_shader_math_vector_reduce.bsl.hh",
    "gpu_shader_utildefines.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "node",
];
pub const STAGES: &[&str] = &[
    "node",
];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "jacobi_rotate_left_3x3", return_type: "float3x3", params: "float3x3 matrix, int p, int q, float2x2 rotation", attributes: "" },
    FunctionDesc { name: "jacobi_rotate_right_3x3", return_type: "float3x3", params: "float3x3 matrix, int p, int q, float2x2 rotation", attributes: "" },
    FunctionDesc { name: "construct_jacobi_rotation", return_type: "float2x2", params: "float x, float y, float z", attributes: "" },
    FunctionDesc { name: "jacobi_svd_2x2", return_type: "void", params: "float3x3 matrix, int p, int q, float2x2 &j_left, float2x2 &j_right", attributes: "" },
    FunctionDesc { name: "jacobi_svd_3x3", return_type: "void", params: "float3x3 A, float3x3 &U, float3 &S, float3x3 &V", attributes: "" },
    FunctionDesc { name: "matrix_svd", return_type: "void", params: "float4x4 matrix, float4x4 &U, float3 &S, float4x4 &V", attributes: "node" },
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


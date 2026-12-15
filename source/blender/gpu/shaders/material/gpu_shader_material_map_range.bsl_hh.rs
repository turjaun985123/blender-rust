//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_map_range.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_map_range.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 231;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_safe.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

float smootherstep(float edge0, float edge1, float x)
{
  x = clamp(safe_divide((x - edge0), (edge1 - edge0)), 0.0f, 1.0f);
  return x * x * x * (x * (x * 6.0f - 15.0f) + 10.0f);
}

float3 smootherstep(float3 edge0, float3 edge1, float3 x)
{
  x = clamp(safe_divide((x - edge0), (edge1 - edge0)), 0.0f, 1.0f);
  return x * x * x * (x * (x * 6.0f - 15.0f) + 10.0f);
}

[[node]]
void vector_map_range_linear(float ,
                             float ,
                             float ,
                             float ,
                             float ,
                             float ,
                             float3 v_value,
                             float3 v_from_min,
                             float3 v_from_max,
                             float3 v_to_min,
                             float3 v_to_max,
                             float3 ,
                             float use_clamp,
                             float & ,
                             float3 &v_result)
{
  float3 factor = safe_divide((v_value - v_from_min), (v_from_max - v_from_min));
  v_result = v_to_min + factor * (v_to_max - v_to_min);
  if (use_clamp > 0.0f) {
    v_result.x = (v_to_min.x > v_to_max.x) ? clamp(v_result.x, v_to_max.x, v_to_min.x) :
                                             clamp(v_result.x, v_to_min.x, v_to_max.x);
    v_result.y = (v_to_min.y > v_to_max.y) ? clamp(v_result.y, v_to_max.y, v_to_min.y) :
                                             clamp(v_result.y, v_to_min.y, v_to_max.y);
    v_result.z = (v_to_min.z > v_to_max.z) ? clamp(v_result.z, v_to_max.z, v_to_min.z) :
                                             clamp(v_result.z, v_to_min.z, v_to_max.z);
  }
}

[[node]]
void vector_map_range_stepped(float ,
                              float ,
                              float ,
                              float ,
                              float ,
                              float ,
                              float3 v_value,
                              float3 v_from_min,
                              float3 v_from_max,
                              float3 v_to_min,
                              float3 v_to_max,
                              float3 v_steps,
                              float use_clamp,
                              float & ,
                              float3 &v_result)
{
  float3 factor = safe_divide((v_value - v_from_min), (v_from_max - v_from_min));
  factor = safe_divide(floor(factor * (v_steps + 1.0f)), v_steps);
  v_result = v_to_min + factor * (v_to_max - v_to_min);
  if (use_clamp > 0.0f) {
    v_result.x = (v_to_min.x > v_to_max.x) ? clamp(v_result.x, v_to_max.x, v_to_min.x) :
                                             clamp(v_result.x, v_to_min.x, v_to_max.x);
    v_result.y = (v_to_min.y > v_to_max.y) ? clamp(v_result.y, v_to_max.y, v_to_min.y) :
                                             clamp(v_result.y, v_to_min.y, v_to_max.y);
    v_result.z = (v_to_min.z > v_to_max.z) ? clamp(v_result.z, v_to_max.z, v_to_min.z) :
                                             clamp(v_result.z, v_to_min.z, v_to_max.z);
  }
}

[[node]]
void vector_map_range_smoothstep(float ,
                                 float ,
                                 float ,
                                 float ,
                                 float ,
                                 float ,
                                 float3 v_value,
                                 float3 v_from_min,
                                 float3 v_from_max,
                                 float3 v_to_min,
                                 float3 v_to_max,
                                 float3 ,
                                 float ,
                                 float & ,
                                 float3 &v_result)
{
  float3 factor = safe_divide((v_value - v_from_min), (v_from_max - v_from_min));
  factor = clamp(factor, 0.0f, 1.0f);
  factor = (3.0f - 2.0f * factor) * (factor * factor);
  v_result = v_to_min + factor * (v_to_max - v_to_min);
}

[[node]]
void vector_map_range_smootherstep(float ,
                                   float ,
                                   float ,
                                   float ,
                                   float ,
                                   float ,
                                   float3 v_value,
                                   float3 v_from_min,
                                   float3 v_from_max,
                                   float3 v_to_min,
                                   float3 v_to_max,
                                   float3 ,
                                   float ,
                                   float & ,
                                   float3 &v_result)
{
  float3 factor = safe_divide((v_value - v_from_min), (v_from_max - v_from_min));
  factor = clamp(factor, 0.0f, 1.0f);
  factor = factor * factor * factor * (factor * (factor * 6.0f - 15.0f) + 10.0f);
  v_result = v_to_min + factor * (v_to_max - v_to_min);
}

[[node]]
void map_range_linear(float value,
                      float fromMin,
                      float fromMax,
                      float toMin,
                      float toMax,
                      float ,
                      float3 ,
                      float3 ,
                      float3 ,
                      float3 ,
                      float3 ,
                      float3 ,
                      float ,
                      float &result,
                      float3 & )
{
  if (fromMax != fromMin) {
    result = toMin + ((value - fromMin) / (fromMax - fromMin)) * (toMax - toMin);
  }
  else {
    result = 0.0f;
  }
}

[[node]]
void map_range_stepped(float value,
                       float fromMin,
                       float fromMax,
                       float toMin,
                       float toMax,
                       float steps,
                       float3 ,
                       float3 ,
                       float3 ,
                       float3 ,
                       float3 ,
                       float3 ,
                       float ,
                       float &result,
                       float3 & )
{
  if (fromMax != fromMin) {
    float factor = (value - fromMin) / (fromMax - fromMin);
    factor = (steps > 0.0f) ? floor(factor * (steps + 1.0f)) / steps : 0.0f;
    result = toMin + factor * (toMax - toMin);
  }
  else {
    result = 0.0f;
  }
}

[[node]]
void map_range_smoothstep(float value,
                          float fromMin,
                          float fromMax,
                          float toMin,
                          float toMax,
                          float ,
                          float3 ,
                          float3 ,
                          float3 ,
                          float3 ,
                          float3 ,
                          float3 ,
                          float ,
                          float &result,
                          float3 & )
{
  if (fromMax != fromMin) {
    float factor = (fromMin > fromMax) ? 1.0f - smoothstep(fromMax, fromMin, value) :
                                         smoothstep(fromMin, fromMax, value);
    result = toMin + factor * (toMax - toMin);
  }
  else {
    result = 0.0f;
  }
}

[[node]]
void map_range_smootherstep(float value,
                            float fromMin,
                            float fromMax,
                            float toMin,
                            float toMax,
                            float ,
                            float3 ,
                            float3 ,
                            float3 ,
                            float3 ,
                            float3 ,
                            float3 ,
                            float ,
                            float &result,
                            float3 & )
{
  if (fromMax != fromMin) {
    float factor = (fromMin > fromMax) ? 1.0f - smootherstep(fromMax, fromMin, value) :
                                         smootherstep(fromMin, fromMax, value);
    result = toMin + factor * (toMax - toMin);
  }
  else {
    result = 0.0f;
  }
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_safe.bsl.hh",
    "gpu_shader_math_vector_safe.bsl.hh",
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
    FunctionDesc { name: "smootherstep", return_type: "float", params: "float edge0, float edge1, float x", attributes: "" },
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


pub fn map_range_linear(value: f32, from_min: f32, from_max: f32,
                        to_min: f32, to_max: f32, clamp: bool) -> f32 {
    let t = (value - from_min) / (from_max - from_min);
    let r = to_min + t * (to_max - to_min);
    if clamp { clampf(r, to_min.min(to_max), to_min.max(to_max)) } else { r }
}
pub fn map_range_stepped(value: f32, from_min: f32, from_max: f32,
                         to_min: f32, to_max: f32, steps: f32, clamp: bool) -> f32 {
    let t = (value - from_min) / (from_max - from_min);
    let stepped = (t * (steps + 1.0)).floor() / steps.max(1.0);
    let r = to_min + stepped * (to_max - to_min);
    if clamp { clampf(r, to_min.min(to_max), to_min.max(to_max)) } else { r }
}
pub fn map_range_smoothstep(value: f32, from_min: f32, from_max: f32,
                            to_min: f32, to_max: f32) -> f32 {
    to_min + smoothstepf(from_min, from_max, value) * (to_max - to_min)
}
pub fn smootherstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
pub fn map_range_smootherstep(value: f32, from_min: f32, from_max: f32,
                              to_min: f32, to_max: f32) -> f32 {
    to_min + smootherstepf(from_min, from_max, value) * (to_max - to_min)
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


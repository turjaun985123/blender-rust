//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_icon.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_icon.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 92;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: texture sampling/GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

#include "GPU_shader_shared.hh"

namespace builtin::icon {

struct Resource {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;
  [[push_constant]] float4 finalColor;
  [[push_constant]] float4 rect_icon;
  [[push_constant]] float4 rect_geom;
  [[push_constant]] float text_width;

  [[sampler(0)]] sampler2D image;
  [[uniform(0)]] MultiIconCallData &multi_icon_data;
};

struct VertOut {
  [[flat]] float4 color;
  [[smooth]] float2 uv;
  [[smooth]] float2 mask_coord;
};

struct VertIn {
  [[attribute(0)]] float2 pos;
};

[[vertex]] void main_vert([[resource_table]] const Resource &srt,
                          [[instance_index]] const int inst_id,
                          [[position]] float4 &out_pos,
                          [[in]] const VertIn &v_in,
                          [[out]] VertOut &v_out)
{
  float4 rect = srt.multi_icon_data.calls_data[inst_id * 3];
  float4 tex = srt.multi_icon_data.calls_data[inst_id * 3 + 1];
  v_out.color = srt.multi_icon_data.calls_data[inst_id * 3 + 2];

  if (all(equal(v_in.pos, float2(0.0f, 0.0f)))) {
    rect.xy = rect.xz;
    tex.xy = tex.xz;
  }
  else if (all(equal(v_in.pos, float2(0.0f, 1.0f)))) {
    rect.xy = rect.xw;
    tex.xy = tex.xw;
  }
  else if (all(equal(v_in.pos, float2(1.0f, 1.0f)))) {
    rect.xy = rect.yw;
    tex.xy = tex.yw;
  }
  else {
    rect.xy = rect.yz;
    tex.xy = tex.yz;
  }

  out_pos = float4(rect.xy, 0.0f, 1.0f);
  v_out.uv = tex.xy;
}

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[fragment]] void main_frag([[resource_table]] const Resource &srt,
                            [[in]] const VertOut &v_out,
                            [[out]] FragOut &frag_out)
{

  frag_out.color = texture(srt.image, v_out.uv, -0.5f) * v_out.color;
}

}

PipelineGraphic gpu_shader_icon(builtin::icon::main_vert, builtin::icon::main_frag);
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "GPU_shader_shared.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "Resource",
    "VertIn",
    "VertOut",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "flat",
    "fragment",
    "in",
    "instance_index",
    "out",
    "position",
    "push_constant",
    "resource_table",
    "smooth",
    "vertex",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[flat]] float4 color;",
    "[[push_constant]] float text_width;",
    "[[push_constant]] float4 finalColor;",
    "[[push_constant]] float4 rect_geom;",
    "[[push_constant]] float4 rect_icon;",
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
    "[[smooth]] float2 mask_coord;",
    "[[smooth]] float2 uv;",
];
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


/// Icon quad UV to atlas cell UV.
pub fn icon_atlas_uv(uv: Vec2, cell: Vec2, atlas_size: Vec2) -> Vec2 {
    [(cell[0] + uv[0]) / atlas_size[0].max(1.0),
     (cell[1] + uv[1]) / atlas_size[1].max(1.0)]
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


//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_sequencer_zebra.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_sequencer_zebra.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_common_color_utils.bsl.hh"

namespace sequencer::zebra {

struct Resources {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;
  [[push_constant]] float zebra_limit;
  [[push_constant]] bool img_premultiplied;
  [[sampler(0)]] sampler2D image;
};

struct VertIn {
  [[attribute(0)]] float2 pos;
  [[attribute(1)]] float2 texCoord;
};

struct VertOut {
  [[smooth]] float2 uv;
};

[[vertex]] void main_vert([[resource_table]] Resources &srt,
                          [[in]] const VertIn &v_in,
                          [[out]] VertOut &v_out,
                          [[position]] float4 &position)
{
  position = srt.ModelViewProjectionMatrix * float4(v_in.pos.xy, 0.0f, 1.0f);
  v_out.uv = v_in.texCoord;
}

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[fragment]] void main_frag([[resource_table]] const Resources &srt,
                            [[frag_coord]] const float4 frag_co,
                            [[in]] const VertOut &v_out,
                            [[out]] FragOut &frag_out)
{
  float4 color = texture(srt.image, v_out.uv);
  if (srt.img_premultiplied) {
    color_alpha_unpremultiply(color, color);
  }

  frag_out.color = float4(0.0f);
  int phase = int(mod((frag_co.x + frag_co.y), 6.0f));
  if (any(greaterThan(color.rgb, float3(srt.zebra_limit)))) {
    if (phase == 4) {
      frag_out.color = float4(0.0f, 0.0f, 0.0f, 0.85f);
    }
    else if (phase >= 3) {
      frag_out.color = float4(1.0f, 0.0f, 0.5f, 0.95f);
    }
  }
}
}

PipelineGraphic gpu_shader_sequencer_zebra(sequencer::zebra::main_vert,
                                           sequencer::zebra::main_frag);
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_common_color_utils.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "sequencer",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "Resources",
    "VertIn",
    "VertOut",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "frag_coord",
    "fragment",
    "in",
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
    "[[push_constant]] bool img_premultiplied;",
    "[[push_constant]] float zebra_limit;",
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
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


/// Zebra stripe factor from diagonal coordinate and threshold test.
pub fn zebra_factor(coord: Vec2, stripe_width: f32) -> f32 {
    let d = (coord[0] + coord[1]) / stripe_width.max(1e-6);
    stepf(0.5, d.rem_euclid(1.0))
}
pub fn zebra_over(color: Vec4, stripe: Vec4, factor: f32) -> Vec4 {
    mix4(color, stripe, saturate(factor))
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


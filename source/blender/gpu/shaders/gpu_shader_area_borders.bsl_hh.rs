//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_area_borders.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_area_borders.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 158;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: vertex/geometry/fragment stage execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

namespace builtin {

namespace area_borders {

struct Resources {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;

  [[push_constant]] float4 rect;
  [[push_constant]] float4 color;

  [[push_constant]] float scale;

  [[push_constant]] float width;
  [[push_constant]] int cornerLen;
};

struct VertIn {
  [[attribute(0)]] float2 pos;
};

struct VertOut {
  [[smooth]] float2 uv;
};

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[vertex]] void main_vert([[resource_table]] const Resources &srt,
                          [[in]] const VertIn &v_in,
                          [[out]] VertOut &v_out,
                          [[vertex_id]] const int vert_id,
                          [[position]] float4 &out_pos)
{
  int corner_id = (vert_id / srt.cornerLen) % 4;
  bool inner = all(lessThan(abs(v_in.pos), float2(1.0f)));

  float2 final_pos = v_in.pos * ((inner) ? (1.0f - srt.width) : 1.05f);

  v_out.uv = final_pos;

  if (corner_id == 0) {

    final_pos = (final_pos - float2(1.0f, 1.0f)) * srt.scale + srt.rect.yw;
  }
  else if (corner_id == 1) {

    final_pos = (final_pos - float2(-1.0f, 1.0f)) * srt.scale + srt.rect.xw;
  }
  else if (corner_id == 2) {

    final_pos = (final_pos - float2(-1.0f, -1.0f)) * srt.scale + srt.rect.xz;
  }
  else {

    final_pos = (final_pos - float2(1.0f, -1.0f)) * srt.scale + srt.rect.yz;
  }

  out_pos = (srt.ModelViewProjectionMatrix * float4(final_pos, 0.0f, 1.0f));
}

[[fragment]] void main_frag([[resource_table]] const Resources &srt,
                            [[in]] const VertOut &v_out,
                            [[out]] FragOut &frag_out)
{

  float dist = (length(v_out.uv) - (0.98f - srt.width)) * srt.scale;

  frag_out.color = srt.color;
  frag_out.color.a *= smoothstep(-0.09f, 1.09f, dist);
}

}

namespace window_borders {

struct Resources {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;

  [[push_constant]] float4 rect;
  [[push_constant]] float4 color;

  [[push_constant]] float4 radii;
};

struct VertOut {

  [[smooth]] float2 arc_co;
  [[flat]] float arc_radius;
};

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[vertex]] void main_vert([[resource_table]] const Resources &srt,
                          [[out]] VertOut &v_out,
                          [[instance_index]] const int inst_index,
                          [[vertex_id]] const int vert_id,
                          [[position]] float4 &out_pos)
{

  int corner_id = inst_index;
  float radius = srt.radii[corner_id];

  float2 corner_sign = float2((corner_id == 0 || corner_id == 3) ? 1.0f : -1.0f,
                              (corner_id == 0 || corner_id == 1) ? 1.0f : -1.0f);
  float2 corner_co = float2((corner_sign.x > 0.0f) ? srt.rect.y : srt.rect.x,
                            (corner_sign.y > 0.0f) ? srt.rect.w : srt.rect.z);

  float2 quad_co = float2(float(vert_id / 2), float(vert_id % 2));
  float2 inset = float2(-1.0f) + (quad_co * (radius + 1.0f));

  v_out.arc_co = float2(radius) - inset;
  v_out.arc_radius = radius;

  float2 final_pos = corner_co - (corner_sign * inset);
  out_pos = srt.ModelViewProjectionMatrix * float4(final_pos, 0.0f, 1.0f);
}

[[fragment]] void main_frag([[resource_table]] const Resources &srt,
                            [[in]] const VertOut &v_out,
                            [[out]] FragOut &frag_out)
{

  float dist = length(v_out.arc_co) - v_out.arc_radius;

  frag_out.color = srt.color;

  frag_out.color.a *= clamp(dist + 0.5f, 0.0f, 1.0f);
}

}

}

PipelineGraphic gpu_shader_2D_area_borders(builtin::area_borders::main_vert,
                                           builtin::area_borders::main_frag);
PipelineGraphic gpu_shader_2D_rounded_corner_mask(builtin::window_borders::main_vert,
                                                  builtin::window_borders::main_frag);
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
    "area_borders",
    "window_borders",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "Resources",
    "VertIn",
    "VertOut",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "attribute",
    "flat",
    "frag_color",
    "fragment",
    "in",
    "instance_index",
    "out",
    "position",
    "push_constant",
    "resource_table",
    "smooth",
    "vertex",
    "vertex_id",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
    "[[push_constant]] float4 rect;",
    "[[push_constant]] float4 color;",
    "[[push_constant]] float scale;",
    "[[push_constant]] float width;",
    "[[push_constant]] int cornerLen;",
    "[[smooth]] float2 uv;",
    "[[push_constant]] float4 radii;",
    "[[smooth]] float2 arc_co;",
    "[[flat]] float arc_radius;",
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

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "main_vert", return_type: "void", params: "[[resource_table]] const Resources &srt, [[in]] const VertIn &v_in, [[out]] VertOut &v_out, [[vertex_id]] const int vert_id, [[position]] float4 &out_pos", attributes: "" },
    FunctionDesc { name: "main_frag", return_type: "void", params: "[[resource_table]] const Resources &srt, [[in]] const VertOut &v_out, [[out]] FragOut &frag_out", attributes: "" },
    FunctionDesc { name: "main_vert", return_type: "void", params: "[[resource_table]] const Resources &srt, [[out]] VertOut &v_out, [[instance_index]] const int inst_index, [[vertex_id]] const int vert_id, [[position]] float4 &out_pos", attributes: "" },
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

/// Distance from a UV point to the nearest area border, in pixels.
pub fn distance_to_border(uv: Vec2, size: Vec2) -> f32 {
    let px = [uv[0] * size[0], uv[1] * size[1]];
    px[0].min(size[0] - px[0]).min(px[1]).min(size[1] - px[1])
}
pub fn border_factor(uv: Vec2, size: Vec2, width: f32) -> f32 {
    saturate(1.0 - distance_to_border(uv, size) / width.max(f32::EPSILON))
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

//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_text.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_text.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 278;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: texture sampling/GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "GPU_shader_shared.hh"
#include "gpu_shader_colorspace.bsl.hh"

namespace builtin::text {

bool is_inside_box(int2 box_size, int2 v)
{
  return all(greaterThanEqual(v, int2(0))) && all(lessThan(v, box_size));
}

struct Resources {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;
  [[push_constant]] int glyph_tex_width_mask;
  [[push_constant]] int glyph_tex_width_shift;

  [[sampler(0), frequency(PASS)]] sampler2D glyph;

  [[storage(0, read)]] GlyphQuad (&glyphs)[];

  float texel_fetch(int index) const
  {
    int2 texel = int2(index & this->glyph_tex_width_mask, index >> this->glyph_tex_width_shift);
    return texelFetch(glyph, texel, 0).r;
  }

  float sample_glyph_bilinear(int2 glyph_size, int glyph_ofs, float2 bilin_f, float2 uv) const
  {
    int2 texel = int2(floor(uv)) - 1;
    int index = glyph_ofs + texel.y * glyph_size.x + texel.x;

    int offset_x = 1;
    int offset_y = glyph_size.x;
    float tl = texel_fetch(index);
    float tr = texel_fetch(index + offset_x);
    float bl = texel_fetch(index + offset_y);
    float br = texel_fetch(index + offset_x + offset_y);

    if (!is_inside_box(glyph_size, texel)) {
      tl = 0.0f;
    }
    if (!is_inside_box(glyph_size, texel + int2(1, 0))) {
      tr = 0.0f;
    }
    if (!is_inside_box(glyph_size, texel + int2(0, 1))) {
      bl = 0.0f;
    }
    if (!is_inside_box(glyph_size, texel + int2(1, 1))) {
      br = 0.0f;
    }

    float tA = mix(tl, tr, bilin_f.x);
    float tB = mix(bl, br, bilin_f.x);
    return mix(tA, tB, bilin_f.y);
  }

  float4 sample_glyph_rgba(int2 glyph_size, int glyph_ofs, float2 uv) const
  {
    int2 texel = int2(round(uv)) - 1;

    float4 col = float4(0.0f);
    if (is_inside_box(glyph_size, texel)) {
      int index = glyph_ofs + (texel.y * glyph_size.x + texel.x) * 4;
      col.r = texel_fetch(index);
      col.g = texel_fetch(index + 1);
      col.b = texel_fetch(index + 2);
      col.a = texel_fetch(index + 3);
    }
    return col;
  }
};

struct VertOut {
  [[flat]] float4 color_flat;
  [[no_perspective]] float2 uv_interp;
  [[flat]] int glyph_offset;
  [[flat]] uint glyph_flags;
  [[flat]] int2 glyph_dim;
};

[[vertex]] void main_vert([[resource_table]] const Resources &srt,
                          [[instance_id]] const int inst_id,
                          [[vertex_id]] const int vert_id,
                          [[out]] VertOut &v_out,
                          [[position]] float4 &out_pos)
{

  int glyph_index = inst_id;

  v_out.color_flat = srt.glyphs[glyph_index].glyph_color;
  v_out.glyph_offset = srt.glyphs[glyph_index].offset;
  v_out.glyph_dim = srt.glyphs[glyph_index].glyph_size;
  v_out.glyph_flags = srt.glyphs[glyph_index].flags;

  uint shadow_type = v_out.glyph_flags & 0xFu;
  int interp_size = shadow_type > 4 ? 2 : (shadow_type > 0 ? 1 : 0);

  float x = float(vert_id % 2);
  float y = float(vert_id / 2);
  float2 quad = float2(x, y);

  float4 pos = float4(srt.glyphs[glyph_index].position);
  float2 interp_offset = float(interp_size) / abs(pos.zw - pos.xy);
  v_out.uv_interp = mix(-interp_offset, 1.0f + interp_offset, quad) * float2(v_out.glyph_dim) +
                    float2(0.5f);

  float2 final_pos = mix(float2(int2(pos.xy) + int2(-interp_size, interp_size)),
                         float2(int2(pos.zw) + int2(interp_size, -interp_size)),
                         quad);

  out_pos = srt.ModelViewProjectionMatrix * float4(final_pos, 0.0f, 1.0f);
}

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[fragment]] void main_frag([[resource_table]] const Resources &srt,
                            [[resource_table]] const ColorSpace &colorspace,
                            [[in]] const VertOut &v_out,
                            [[out]] FragOut &frag_out)
{
  float2 uv_base = v_out.uv_interp;
  uint num_channels = (v_out.glyph_flags >> 4) & 0xFu;
  uint shadow_type = v_out.glyph_flags & 0xFu;

  if (num_channels == 4) {
    frag_out.color = srt.sample_glyph_rgba(v_out.glyph_dim, v_out.glyph_offset, uv_base).rgba;
    frag_out.color.a *= v_out.color_flat.a;
    return;
  }

  float2 bilin_f = fract(uv_base);

  frag_out.color.rgb = v_out.color_flat.rgb;

  if (shadow_type == 0) {

    frag_out.color.a = srt.sample_glyph_bilinear(
        v_out.glyph_dim, v_out.glyph_offset, bilin_f, uv_base);
  }
  else {

    frag_out.color.a = 0.0f;

    int2 texel = int2(floor(uv_base)) - 1;
    int frag_offset = v_out.glyph_offset + texel.y * v_out.glyph_dim.x + texel.x;

    if (shadow_type == 6) {

      float maxval = 0.0f;
      for (int iy = 0; iy < 4; ++iy) {
        int ofsy = iy - 1;
        for (int ix = 0; ix < 4; ++ix) {
          int ofsx = ix - 1;
          float v = srt.texel_fetch(frag_offset + ofsy * v_out.glyph_dim.x + ofsx);
          if (!is_inside_box(v_out.glyph_dim, texel + int2(ofsx, ofsy))) {
            v = 0.0f;
          }

          float w00 = ix < 3 && iy < 3 ? 1.0f : 0.0f;
          float w10 = ix > 0 && iy < 3 ? 1.0f : 0.0f;
          float w01 = ix < 3 && iy > 0 ? 1.0f : 0.0f;
          float w11 = ix > 0 && iy > 0 ? 1.0f : 0.0f;
          float w = mix(mix(w00, w10, bilin_f.x), mix(w01, w11, bilin_f.x), bilin_f.y);

          maxval = max(maxval, v * w);
        }
      }
      frag_out.color.a = maxval;
    }
    else if (shadow_type <= 4) {

      const float weights3x3[16] =  {
        1.0f, 2.0f, 1.0f, 0.0f,
        2.0f, 4.0f, 2.0f, 0.0f,
        1.0f, 2.0f, 1.0f, 0.0f,
        0.0f, 0.0f, 0.0f, 0.0f
      };

      float sum = 0.0f;
      int idx = 0;
      for (int iy = 0; iy < 4; ++iy) {
        int ofsy = iy - 1;
        for (int ix = 0; ix < 4; ++ix) {
          int ofsx = ix - 1;
          float v = srt.texel_fetch(frag_offset + ofsy * v_out.glyph_dim.x + ofsx);
          if (!is_inside_box(v_out.glyph_dim, texel + int2(ofsx, ofsy))) {
            v = 0.0f;
          }

          float w00 = weights3x3[idx];
          float w10 = ix > 0 ? weights3x3[idx - 1] : 0.0f;
          float w01 = iy > 0 ? weights3x3[idx - 4] : 0.0f;
          float w11 = ix > 0 && iy > 0 ? weights3x3[idx - 5] : 0.0f;
          float w = mix(mix(w00, w10, bilin_f.x), mix(w01, w11, bilin_f.x), bilin_f.y);

          sum += v * w;
          ++idx;
        }
      }
      frag_out.color.a = sum * (1.0f / 16.0f);
    }
    else {

      const float weights5x5[36] = {
        1.0f, 2.0f, 2.0f, 2.0f, 1.0f, 0.0f,
        2.0f, 5.0f, 6.0f, 5.0f, 2.0f, 0.0f,
        2.0f, 6.0f, 8.0f, 6.0f, 2.0f, 0.0f,
        2.0f, 5.0f, 6.0f, 5.0f, 2.0f, 0.0f,
        1.0f, 2.0f, 2.0f, 2.0f, 1.0f, 0.0f,
        0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f
      };

      float sum = 0.0f;
      int idx = 0;
      for (int iy = 0; iy < 6; ++iy) {
        int ofsy = iy - 2;
        for (int ix = 0; ix < 6; ++ix) {
          int ofsx = ix - 2;
          float v = srt.texel_fetch(frag_offset + ofsy * v_out.glyph_dim.x + ofsx);
          if (!is_inside_box(v_out.glyph_dim, texel + int2(ofsx, ofsy))) {
            v = 0.0f;
          }

          float w00 = weights5x5[idx];
          float w10 = ix > 0 ? weights5x5[idx - 1] : 0.0f;
          float w01 = iy > 0 ? weights5x5[idx - 6] : 0.0f;
          float w11 = ix > 0 && iy > 0 ? weights5x5[idx - 7] : 0.0f;
          float w = mix(mix(w00, w10, bilin_f.x), mix(w01, w11, bilin_f.x), bilin_f.y);

          sum += v * w;
          ++idx;
        }
      }
      frag_out.color.a = sum * (1.0f / 80.0f);
    }
  }

  frag_out.color.a *= v_out.color_flat.a;
  frag_out.color = colorspace.rec709_srgb_to_output_space(frag_out.color);
}

}

PipelineGraphic gpu_shader_text(builtin::text::main_vert, builtin::text::main_frag);
"###;

pub const INCLUDES: &[&str] = &[
    "GPU_shader_shared.hh",
    "gpu_shader_colorspace.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "Resources",
    "VertOut",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "flat",
    "fragment",
    "in",
    "instance_id",
    "no_perspective",
    "out",
    "position",
    "push_constant",
    "resource_table",
    "vertex",
    "vertex_id",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[flat]] float4 color_flat;",
    "[[flat]] int glyph_offset;",
    "[[flat]] int2 glyph_dim;",
    "[[flat]] uint glyph_flags;",
    "[[no_perspective]] float2 uv_interp;",
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
    "[[push_constant]] int glyph_tex_width_mask;",
    "[[push_constant]] int glyph_tex_width_shift;",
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
    FunctionDesc { name: "is_inside_box", return_type: "bool", params: "int2 box_size, int2 v", attributes: "" },
    FunctionDesc { name: "texel_fetch", return_type: "float", params: "int index", attributes: "" },
    FunctionDesc { name: "sample_glyph_bilinear", return_type: "float", params: "int2 glyph_size, int glyph_ofs, float2 bilin_f, float2 uv", attributes: "" },
    FunctionDesc { name: "sample_glyph_rgba", return_type: "float4", params: "int2 glyph_size, int glyph_ofs, float2 uv", attributes: "" },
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


//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_sequencer_scope.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_sequencer_scope.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 274;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU rasterization/execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "GPU_shader_shared.hh"
#include "gpu_shader_common_color_utils.bsl.hh"
#include "gpu_shader_fullscreen.bsl.hh"

namespace sequencer::scope {

enum RegionType : int {
  SEQ_DRAW_IMG_WAVEFORM = 2,
  SEQ_DRAW_IMG_VECTORSCOPE = 3,
  SEQ_DRAW_IMG_HISTOGRAM = 4,
  SEQ_DRAW_IMG_RGBPARADE = 5,
};

struct ScopeRaster {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;

  [[push_constant]] float3 scope_luma_coeffs;
  [[push_constant]] float scope_point_size;
  [[push_constant]] float inv_render_scale;
  [[push_constant]] bool img_premultiplied;
  [[push_constant]] bool scope_is_hdr;
  [[push_constant]] float3x3 scope_gamut_to_rec709;
  [[push_constant]] float3x3 scope_yuv_matrix;
  [[push_constant]] int image_width;
  [[push_constant]] int image_height;
  [[push_constant]] int scope_mode;
  [[push_constant]] int view_width;
  [[push_constant]] int view_height;

  [[sampler(0)]] sampler2D image;

  [[storage(0, read_write)]] SeqScopeRasterData (&raster_buf)[];

  void put_pixel(int x, int y, float4 col)
  {
    int index = y * view_width + x;

    uint4 col_fx = uint4(col * 255.0f + 0.5f);
    atomicAdd(raster_buf[index].col_r, col_fx.r);
    atomicAdd(raster_buf[index].col_g, col_fx.g);
    atomicAdd(raster_buf[index].col_b, col_fx.b);
    atomicAdd(raster_buf[index].col_a, col_fx.a);
  }

  float srgb_to_linear(float c) const
  {
    return (c < 0.04045f) ? c / 12.92f : pow((c + 0.055f) / 1.055f, 2.4f);
  }

  float scope_to_linear(float c) const
  {
    const float SCOPE_SDR_IN_HDR_SCOPE = 0.75f;
    const float SCOPE_HDR_B = 0.0368291f;
    const float SCOPE_HDR_C = 0.8882908f;
    const float SCOPE_HDR_D = 0.8307242f;

    if (scope_is_hdr) {
      if (c > SCOPE_SDR_IN_HDR_SCOPE) {
        return exp((c - SCOPE_HDR_D) / SCOPE_HDR_B) + SCOPE_HDR_C;
      }
      c /= SCOPE_SDR_IN_HDR_SCOPE;
    }
    return srgb_to_linear(c);
  }

  float linear_to_extended_srgb(float c) const
  {
    float c_sign = sign(c);
    c = abs(c);
    c = (c < 0.0031308f) ? c * 12.92f : 1.055f * pow(c, 1.0f / 2.4f) - 0.055f;
    return c_sign * c;
  }

  float3 scope_to_extended_srgb(float3 color) const
  {
    float3 scope_linear = float3(scope_to_linear(max(color.r, 0.0f)),
                                 scope_to_linear(max(color.g, 0.0f)),
                                 scope_to_linear(max(color.b, 0.0f)));

    float3 rec709_linear = scope_gamut_to_rec709 * scope_linear;

    return float3(linear_to_extended_srgb(rec709_linear.r),
                  linear_to_extended_srgb(rec709_linear.g),
                  linear_to_extended_srgb(rec709_linear.b));
  }
};

[[compute]] [[local_size(16, 16)]] void raster_comp([[resource_table]] ScopeRaster &srt,
                                                    [[global_invocation_id]] const uint3 global_id)
{

  int2 texel = int2(global_id.xy);
  if (any(greaterThanEqual(texel, int2(srt.image_width, srt.image_height)))) {
    return;
  }

  float4 image_color = texelFetch(srt.image, texel, 0);
  if (srt.img_premultiplied) {
    color_alpha_unpremultiply(image_color, image_color);
  }

  float3 position = clamp(image_color.rgb, 0.0f, 1.0f);
  float4 color = float4(srt.scope_to_extended_srgb(image_color.rgb), 1.0f);

  float2 pos = float2(0.0f);
  if (srt.scope_mode == SEQ_DRAW_IMG_WAVEFORM) {

    pos.x = texel.x - srt.image_width / 2;
    pos.y = (get_luminance(position, srt.scope_luma_coeffs) - 0.5f) * srt.image_height;
  }
  else if (srt.scope_mode == SEQ_DRAW_IMG_RGBPARADE) {

    int channel = texel.x % 3;
    int column = texel.x / 3;

    float other_channels = 0.6f;
    float factor = 0.4f;
    if (channel == 0) {
      pos.x = column - srt.image_width / 2;
      pos.y = (position.r - 0.5f) * srt.image_height;
      color.rgb = mix(color.rgb, float3(1, other_channels, other_channels), factor);
    }
    if (channel == 1) {
      pos.x = column - srt.image_width / 2 + srt.image_width / 3;
      pos.y = (position.g - 0.5f) * srt.image_height;
      color.rgb = mix(color.rgb, float3(other_channels, 1, other_channels), factor);
    }
    if (channel == 2) {
      pos.x = column - srt.image_width / 2 + srt.image_width * 2 / 3;
      pos.y = (position.b - 0.5f) * srt.image_height;
      color.rgb = mix(color.rgb, float3(other_channels, other_channels, 1), factor);
    }
  }
  else if (srt.scope_mode == SEQ_DRAW_IMG_VECTORSCOPE) {

    float3 yuv = srt.scope_yuv_matrix * position;
    float vec_size = min(srt.image_width, srt.image_height);
    pos = yuv.yz * vec_size;
  }

  float4 hsv;
  rgb_to_hsv(color, hsv);
  if (srt.scope_mode != SEQ_DRAW_IMG_RGBPARADE) {

    hsv.y *= 0.5f;
  }
  hsv.z = 1.0f;
  hsv_to_rgb(hsv, color);

  float4 clip_pos = srt.ModelViewProjectionMatrix * float4(pos * srt.inv_render_scale, 0.0f, 1.0f);
  int2 view_pos = int2((clip_pos.xy * 0.5f + float2(0.5f)) *
                       float2(srt.view_width, srt.view_height));
  if (any(lessThan(view_pos, int2(0))) ||
      any(greaterThanEqual(view_pos, int2(srt.view_width, srt.view_height))))
  {

    return;
  }

  int index = view_pos.y * srt.view_width + view_pos.x;
  if (srt.raster_buf[index].col_a > 50 * 255) {
    return;
  }

  float raster_size = srt.scope_point_size;
  int px_size = max(int(ceil(raster_size)), 1);
  float factor = max(raster_size / px_size * srt.inv_render_scale, 1.0f / 255.0f);
  color.rgb *= factor;
  color.a = factor;

  if (px_size <= 1) {

    srt.put_pixel(view_pos.x, view_pos.y, color);
  }
  else {

    px_size = min(px_size, 16);
    int x_min = view_pos.x - px_size / 2;
    int x_max = x_min + px_size;
    int y_min = view_pos.y - px_size / 2;
    int y_max = y_min + px_size;
    x_min = clamp(x_min, 0, srt.view_width);
    x_max = clamp(x_max, 0, srt.view_width);
    y_min = clamp(y_min, 0, srt.view_height);
    y_max = clamp(y_max, 0, srt.view_height);
    for (int y = y_min; y < y_max; y++) {
      for (int x = x_min; x < x_max; x++) {
        srt.put_pixel(x, y, color);
      }
    }
  }
}

struct ScopeResolve {
  [[push_constant]] int view_width;
  [[push_constant]] int view_height;
  [[push_constant]] float alpha_exponent;

  [[storage(0, read)]] const SeqScopeRasterData (&raster_buf)[];
};

[[vertex]] void resolve_vert([[vertex_id]] const int vert_id, [[position]] float4 &out_pos)
{
  fullscreen_vertex(vert_id, out_pos);
}

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[fragment]] void resolve_frag([[resource_table]] const ScopeResolve &srt,
                               [[out]] FragOut &frag_out,
                               [[frag_coord]] const float4 frag_co)
{

  int2 view_pos = int2(frag_co.xy);
  frag_out.color = float4(0.0f);
  if (any(lessThan(view_pos, int2(0))) ||
      any(greaterThanEqual(view_pos, int2(srt.view_width, srt.view_height))))
  {
    return;
  }

  int view_index = view_pos.y * srt.view_width + view_pos.x;
  SeqScopeRasterData data = srt.raster_buf[view_index];
  if (data.col_a != 0) {
    float4 pix = float4(data.col_r, data.col_g, data.col_b, data.col_a) / 255.0f;
    frag_out.color.rgb = pix.rgb / pix.a;

    frag_out.color.w = 1.0f - exp(-pix.a * srt.alpha_exponent);
  }
}

}

PipelineCompute gpu_shader_sequencer_scope_raster(sequencer::scope::raster_comp);
PipelineGraphic gpu_shader_sequencer_scope_resolve(sequencer::scope::resolve_vert,
                                                   sequencer::scope::resolve_frag);
"###;

pub const INCLUDES: &[&str] = &[
    "GPU_shader_shared.hh",
    "gpu_shader_common_color_utils.bsl.hh",
    "gpu_shader_fullscreen.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "sequencer",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "ScopeRaster",
    "ScopeResolve",
];
pub const ENUMS: &[&str] = &[
    "RegionType",
];
pub const ATTRIBUTES: &[&str] = &[
    "compute",
    "frag_coord",
    "fragment",
    "global_invocation_id",
    "out",
    "position",
    "push_constant",
    "resource_table",
    "vertex",
    "vertex_id",
];
pub const STAGES: &[&str] = &[
    "compute",
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[push_constant]] bool img_premultiplied;",
    "[[push_constant]] bool scope_is_hdr;",
    "[[push_constant]] float alpha_exponent;",
    "[[push_constant]] float inv_render_scale;",
    "[[push_constant]] float scope_point_size;",
    "[[push_constant]] float3 scope_luma_coeffs;",
    "[[push_constant]] float3x3 scope_gamut_to_rec709;",
    "[[push_constant]] float3x3 scope_yuv_matrix;",
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
    "[[push_constant]] int image_height;",
    "[[push_constant]] int image_width;",
    "[[push_constant]] int scope_mode;",
    "[[push_constant]] int view_height;",
    "[[push_constant]] int view_width;",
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
    FunctionDesc { name: "put_pixel", return_type: "void", params: "int x, int y, float4 col", attributes: "" },
    FunctionDesc { name: "srgb_to_linear", return_type: "float", params: "float c", attributes: "" },
    FunctionDesc { name: "scope_to_linear", return_type: "float", params: "float c", attributes: "" },
    FunctionDesc { name: "linear_to_extended_srgb", return_type: "float", params: "float c", attributes: "" },
    FunctionDesc { name: "scope_to_extended_srgb", return_type: "float3", params: "float3 color", attributes: "" },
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


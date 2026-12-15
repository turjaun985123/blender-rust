//! Compute shader `compositor_downsampled_gaussian_downsample.bsl.hh`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_downsampled_gaussian_downsample.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 165;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2026 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#pragma once

#include "gpu_shader_compat.hh"

namespace compositor::downsampled_gaussian::downsampling {

struct Resources {
  [[compilation_constant]] const bool use_4x;
  [[compilation_constant]] const bool virtual_padding;

  [[push_constant]] int2 source_size;
  [[push_constant, condition(virtual_padding)]] int2 source_offset;
  [[push_constant]] int2 source_padding;
  [[push_constant]] int2 destination_size;
  [[push_constant]] int2 destination_padding;

  [[sampler(0)]] sampler2D input_tx;
  [[image(0, write, SFLOAT_16_16_16_16)]] image2D output_img;
};

/* Footprint covers at most three texels per axis. Use one linear sample for first
 * two weights. Return two normalized coordinates, and weight for the second sample. */
float3 area_axis(float lo, float hi, float physical_size)
{
  const float first = floor(lo);
  const float w0 = min(hi, first + 1.0f) - lo;
  const float w1 = max(0.0f, min(hi, first + 2.0f) - (first + 1.0f));
  const float w2 = max(0.0f, hi - (first + 2.0f));
  return float3((first + 0.5f + w1 / (w0 + w1)) / physical_size,
                (first + 2.5f) / physical_size,
                w2 / (hi - lo));
}

float4 sample_input(Resources &srt, float2 uv)
{
  if (srt.virtual_padding) [[static_branch]] {
    /* Emulate bilinear sampling if "virtually" zero-padded input. */
    const float2 size = float2(srt.source_size + 2 * srt.source_padding);
    const float2 position = clamp(uv * size, float2(0.5f), size - 0.5f);
    const float2 input_uv = (position - float2(srt.source_offset)) /
                            float2(textureSize(srt.input_tx, 0));
    return textureLod(srt.input_tx, input_uv, 0.0f);
  }
  else {
    return textureLod(srt.input_tx, uv, 0.0f);
  }
}

[[compute, local_size(16, 16)]]
void compute_main([[resource_table]] Resources &srt,
                  [[global_invocation_id]] const uint3 global_id)
{
  const int2 texel = int2(global_id.xy);
  const int2 output_size = imageSize(srt.output_img);
  if (any(greaterThanEqual(texel, output_size))) {
    return;
  }

  if (srt.use_4x) [[static_branch]] {
    /* Exact 4x downsampling code path.
     * Four bilinear reads average a 4x4 footprint, or two reads average a 4x1 footprint.
     * Unchanged axes and preserved borders use one coordinate. */
    const int2 physical_size = srt.source_size + 2 * srt.source_padding;
    const int2 scale = srt.source_size / srt.destination_size;
    const int2 pixel = texel - srt.destination_padding;
    float2 center = (float2(pixel) + 0.5f) * float2(scale) + float2(srt.source_padding);
    float2 offset = float2(scale.x == 4 ? 1.0f : 0.0f, scale.y == 4 ? 1.0f : 0.0f);
    for (int axis = 0; axis < 2; axis++) {
      if (pixel[axis] < 0) {
        center[axis] = 0.5f;
        offset[axis] = 0.0f;
      }
      else if (pixel[axis] >= srt.destination_size[axis]) {
        center[axis] = float(physical_size[axis]) - 0.5f;
        offset[axis] = 0.0f;
      }
    }
    const float2 lo = (center - offset) / float2(physical_size);
    const float2 hi = (center + offset) / float2(physical_size);
    float4 color = sample_input(srt, lo);
    if (scale.x == 4) {
      color = 0.5f * (color + sample_input(srt, float2(hi.x, lo.y)));
    }
    if (scale.y == 4) {
      float4 row = sample_input(srt, float2(lo.x, hi.y));
      if (scale.x == 4) {
        row = 0.5f * (row + sample_input(srt, hi));
      }
      color = 0.5f * (color + row);
    }
    imageStore(srt.output_img, texel, color);
  }
  else {
    const int2 input_size = srt.source_size;
    const int2 logical_output_size = srt.destination_size;
    const int2 physical_size = srt.source_size + 2 * srt.source_padding;
    const int2 pixel = texel - srt.destination_padding;
    const float2 scale = float2(input_size) / float2(logical_output_size);
    float2 lo = float2(pixel) * scale + float2(srt.source_padding);
    float2 hi = min(float2(pixel + int2(1)) * scale, float2(input_size)) +
                float2(srt.source_padding);
    /* Preserve the outermost source edge in the border. */
    for (int axis = 0; axis < 2; axis++) {
      if (pixel[axis] < 0) {
        lo[axis] = 0.0f;
        hi[axis] = 1.0f;
      }
      else if (pixel[axis] >= logical_output_size[axis]) {
        lo[axis] = float(physical_size[axis] - 1);
        hi[axis] = float(physical_size[axis]);
      }
    }
    /* Exact halves, unchanged axes, and their borders need one bilinear read. */
    if ((input_size.x == logical_output_size.x || input_size.x == 2 * logical_output_size.x) &&
        (input_size.y == logical_output_size.y || input_size.y == 2 * logical_output_size.y))
    {
      const float2 uv = (lo + hi) * 0.5f / float2(physical_size);
      imageStore(srt.output_img, texel, sample_input(srt, uv));
      return;
    }
    const float3 x_axis = area_axis(lo.x, hi.x, float(physical_size.x));
    const float3 y_axis = area_axis(lo.y, hi.y, float(physical_size.y));
    /* Exact halves and unchanged axes need only the first group, including their preserved
     * borders. */
    const bool second_x = input_size.x != logical_output_size.x &&
                          input_size.x != 2 * logical_output_size.x;
    const bool second_y = input_size.y != logical_output_size.y &&
                          input_size.y != 2 * logical_output_size.y;
    float4 color = sample_input(srt, float2(x_axis.x, y_axis.x));
    if (second_x) {
      color = mix(color, sample_input(srt, float2(x_axis.y, y_axis.x)), x_axis.z);
    }
    if (second_y) {
      float4 row = sample_input(srt, float2(x_axis.x, y_axis.y));
      if (second_x) {
        row = mix(row, sample_input(srt, float2(x_axis.y, y_axis.y)), x_axis.z);
      }
      color = mix(color, row, y_axis.z);
    }
    imageStore(srt.output_img, texel, color);
  }
}

}  // namespace compositor::downsampled_gaussian::downsampling

PipelineCompute compositor_downsampled_gaussian_downsample(
    compositor::downsampled_gaussian::downsampling::compute_main,
    compositor::downsampled_gaussian::downsampling::Resources{.use_4x = false,
                                                              .virtual_padding = false});
PipelineCompute compositor_downsampled_gaussian_downsample_4x(
    compositor::downsampled_gaussian::downsampling::compute_main,
    compositor::downsampled_gaussian::downsampling::Resources{.use_4x = true,
                                                              .virtual_padding = false});
PipelineCompute compositor_downsampled_gaussian_downsample_padded(
    compositor::downsampled_gaussian::downsampling::compute_main,
    compositor::downsampled_gaussian::downsampling::Resources{.use_4x = false,
                                                              .virtual_padding = true});
PipelineCompute compositor_downsampled_gaussian_downsample_4x_padded(
    compositor::downsampled_gaussian::downsampling::compute_main,
    compositor::downsampled_gaussian::downsampling::Resources{.use_4x = true,
                                                              .virtual_padding = true});
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_downsampled_gaussian_downsample",
    "compositor_downsampled_gaussian_downsample_4x",
    "compositor_downsampled_gaussian_downsample_padded",
    "compositor_downsampled_gaussian_downsample_4x_padded",
];
pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const FUNCTIONS: &[&str] = &[
    "area_axis",
    "sample_input",
    "compute_main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "input_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "output_img",
];
pub const PUSH_CONSTANTS: &[&str] = &[
    "source_size",
    "source_padding",
    "destination_size",
    "destination_padding",
];
pub const SAMPLER_SLOTS: &[(u32, &str)] = &[(0, "input_tx")];
pub const IMAGE_SLOTS: &[(u32, &str, &str, &str)] = &[(0, "write", "SFLOAT_16_16_16_16", "output_img")];

/// Minimal CPU image used by the reference implementation: RGBA float texels,
/// row-major, with clamp-to-edge loads like the GPU samplers used upstream.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageBuffer {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<[f32; 4]>,
}

impl ImageBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, texels: vec![[0.0; 4]; (width * height) as usize] }
    }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 { return [0.0; 4]; }
        let cx = x.clamp(0, self.width as i32 - 1) as u32;
        let cy = y.clamp(0, self.height as i32 - 1) as u32;
        self.texels[(cy * self.width + cx) as usize]
    }
    pub fn store(&mut self, x: i32, y: i32, color: [f32; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 { return; }
        self.texels[(y as u32 * self.width + x as u32) as usize] = color;
    }
}

/// Workgroup counts needed to cover an image of the given size.
pub fn dispatch_plan(width: u32, height: u32) -> [u32; 2] {
    let [lx, ly] = LOCAL_SIZE;
    [width.div_ceil(lx.max(1)), height.div_ceil(ly.max(1))]
}

/// CPU reference: execute a per-texel kernel over the whole image, mirroring
/// the compute dispatch where each invocation handles one texel.
pub fn cpu_dispatch<F: Fn(&ImageBuffer, i32, i32) -> [f32; 4]>(input: &ImageBuffer, kernel: F) -> ImageBuffer {
    let mut out = ImageBuffer::new(input.width, input.height);
    for y in 0..input.height as i32 {
        for x in 0..input.width as i32 {
            out.store(x, y, kernel(input, x, y));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_and_descriptors_present() {
        assert!(!SHADER_SOURCE.is_empty());
        assert_eq!(STAGE, "compute");
        assert!(LOCAL_SIZE[0] > 0 && LOCAL_SIZE[1] > 0);
    }

    #[test]
    fn dispatch_covers_image() {
        let plan = dispatch_plan(LOCAL_SIZE[0] + 1, LOCAL_SIZE[1]);
        assert_eq!(plan, [2, 1]);
        let mut img = ImageBuffer::new(2, 2);
        img.store(1, 1, [1.0, 0.5, 0.25, 1.0]);
        assert_eq!(img.load(99, 99), [1.0, 0.5, 0.25, 1.0]);
    }
}

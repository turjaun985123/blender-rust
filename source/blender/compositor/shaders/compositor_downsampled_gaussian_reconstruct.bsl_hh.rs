//! Compute shader `compositor_downsampled_gaussian_reconstruct.bsl.hh`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_downsampled_gaussian_reconstruct.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 72;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2026 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#pragma once

#include "gpu_shader_compat.hh"

namespace compositor::downsampled_gaussian::reconstruction {

struct Resources {
  [[push_constant]] int2 input_size;
  [[push_constant]] int2 input_padding;

  [[sampler(0)]] sampler2D input_tx;
  [[image(0, write, SFLOAT_16_16_16_16)]] image2D output_img;
};

/* Use bilinear up to 2x enlargement, otherwise a positive cubic B-spline. The four B-spline
 * weights are bilinearly paired: placed at `w1 / (w0 + w1)` between two texel centers, scaled by
 * `w0 + w1`. Return both sample coordinates in the padded texture, and the second pair's weight.
 * Bilinear axes return the same coordinate twice and a zero weight. */
float3 cubic_axis(float uv, int size, int output_size, int padding)
{
  const float inverse_physical_size = 1.0f / float(size + 2 * padding);
  if (2 * size >= output_size) {
    const float p = (uv * float(size) + float(padding)) * inverse_physical_size;
    return float3(p, p, 0.0f);
  }
  const float p = uv * float(size) - 0.5f;
  const float base = floor(p);
  const float f = p - base;
  const float w0 = (1.0f - f) * (1.0f - f) * (1.0f - f) / 6.0f;
  const float w1 = (3.0f * f * f * f - 6.0f * f * f + 4.0f) / 6.0f;
  const float w2 = (-3.0f * f * f * f + 3.0f * f * f + 3.0f * f + 1.0f) / 6.0f;
  const float w3 = f * f * f / 6.0f;
  return float3((base - 0.5f + w1 / (w0 + w1) + float(padding)) * inverse_physical_size,
                (base + 1.5f + w3 / (w2 + w3) + float(padding)) * inverse_physical_size,
                w2 + w3);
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
  const float2 uv = (float2(texel) + float2(0.5f)) / float2(output_size);
  const int2 size = srt.input_size;
  const float3 x_axis = cubic_axis(uv.x, size.x, output_size.x, srt.input_padding.x);
  const float3 y_axis = cubic_axis(uv.y, size.y, output_size.y, srt.input_padding.y);
  float4 color = textureLod(srt.input_tx, float2(x_axis.x, y_axis.x), 0.0f);
  if (2 * size.x < output_size.x) {
    color = mix(color, textureLod(srt.input_tx, float2(x_axis.y, y_axis.x), 0.0f), x_axis.z);
  }
  if (2 * size.y < output_size.y) {
    float4 row = textureLod(srt.input_tx, float2(x_axis.x, y_axis.y), 0.0f);
    if (2 * size.x < output_size.x) {
      row = mix(row, textureLod(srt.input_tx, float2(x_axis.y, y_axis.y), 0.0f), x_axis.z);
    }
    color = mix(color, row, y_axis.z);
  }
  imageStore(srt.output_img, texel, color);
}

}  // namespace compositor::downsampled_gaussian::reconstruction

PipelineCompute compositor_downsampled_gaussian_reconstruct(
    compositor::downsampled_gaussian::reconstruction::compute_main);
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_downsampled_gaussian_reconstruct",
];
pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const FUNCTIONS: &[&str] = &[
    "cubic_axis",
    "compute_main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "input_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "output_img",
];
pub const PUSH_CONSTANTS: &[&str] = &[
    "input_size",
    "input_padding",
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

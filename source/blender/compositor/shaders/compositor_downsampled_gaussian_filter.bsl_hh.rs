//! Compute shader `compositor_downsampled_gaussian_filter.bsl.hh`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_downsampled_gaussian_filter.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2026 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#pragma once

#include "gpu_shader_compat.hh"

namespace compositor::downsampled_gaussian::filtering {

struct Resources {
  [[push_constant]] float2 uv_step;
  [[push_constant]] float center_weight;
  [[push_constant]] int tap_count;
  /* Bilinear taps for one side away from the center. Sizes must match max_tap_pairs. */
  [[push_constant]] float tap_weights[12];
  [[push_constant]] float tap_offsets[12];

  [[sampler(0)]] sampler2D input_tx;
  [[image(0, write, SFLOAT_16_16_16_16)]] image2D output_img;
};

[[compute, local_size(16, 16)]]
void compute_main([[resource_table]] Resources &srt,
                  [[global_invocation_id]] const uint3 global_id)
{
  const int2 texel = int2(global_id.xy);
  const int2 size = imageSize(srt.output_img);
  if (any(greaterThanEqual(texel, size))) {
    return;
  }
  const float2 uv = (float2(texel) + float2(0.5f)) / float2(size);
  float4 color = texelFetch(srt.input_tx, texel, 0) * srt.center_weight;
  for (int i = 0; i < srt.tap_count; i++) {
    const float2 offset = srt.uv_step * srt.tap_offsets[i];
    color += (textureLod(srt.input_tx, uv - offset, 0.0f) +
              textureLod(srt.input_tx, uv + offset, 0.0f)) *
             srt.tap_weights[i];
  }
  imageStore(srt.output_img, texel, color);
}

}  // namespace compositor::downsampled_gaussian::filtering

PipelineCompute compositor_downsampled_gaussian_filter(
    compositor::downsampled_gaussian::filtering::compute_main);
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_downsampled_gaussian_filter",
];
pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const FUNCTIONS: &[&str] = &[
    "compute_main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "input_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "output_img",
];
pub const PUSH_CONSTANTS: &[&str] = &[
    "uv_step",
    "center_weight",
    "tap_count",
    "tap_weights",
    "tap_offsets",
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

/// CPU reference: symmetric separable tap filter along `uv_step` in texel units.
pub fn cpu_gaussian_taps(input: &ImageBuffer, step: [f32; 2], center_weight: f32,
                         tap_weights: &[f32], tap_offsets: &[f32]) -> ImageBuffer {
    let mut out = ImageBuffer::new(input.width, input.height);
    for y in 0..input.height as i32 { for x in 0..input.width as i32 {
        let mut acc = input.load(x, y);
        for ch in 0..4 { acc[ch] *= center_weight; }
        for (w, off) in tap_weights.iter().zip(tap_offsets.iter()) {
            let dx = (step[0] * off).round() as i32;
            let dy = (step[1] * off).round() as i32;
            let a = input.load(x - dx, y - dy);
            let b = input.load(x + dx, y + dy);
            for ch in 0..4 { acc[ch] += (a[ch] + b[ch]) * w; }
        }
        out.store(x, y, acc);
    } }
    out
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

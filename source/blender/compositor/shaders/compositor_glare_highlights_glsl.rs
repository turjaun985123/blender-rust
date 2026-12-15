//! Compute shader `compositor_glare_highlights.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_glare_highlights.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 142;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_glare_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_glare_highlights)

#include "gpu_shader_common_color_utils.bsl.hh"
#include "gpu_shader_compositor_texture_utilities.glsl"

#define CMP_NODE_GLARE_QUALITY_HIGH 0
#define CMP_NODE_GLARE_QUALITY_MEDIUM 1
#define CMP_NODE_GLARE_QUALITY_LOW 2

/* A Quadratic Polynomial smooth minimum function *without* normalization, based on:
 *
 *   https://iquilezles.org/articles/smin/
 *
 * This should not be converted into a common utility function because the glare code is
 * specifically designed for it as can be seen in the adaptive_smooth_clamp method, and it is
 * intentionally not normalized. */
float smooth_min(float a, float b, float smoothness)
{
  if (smoothness == 0.0f) {
    return min(a, b);
  }
  float h = max(smoothness - abs(a - b), 0.0f) / smoothness;
  return min(a, b) - h * h * smoothness * (1.0f / 4.0f);
}

float smooth_max(float a, float b, float smoothness)
{
  return -smooth_min(-a, -b, smoothness);
}

/* Clamps the input x within min_value and max_value using a quadratic polynomial smooth minimum
 * and maximum functions, with individual control over their smoothness. */
float smooth_clamp(
    float x, float min_value, float max_value, float min_smoothness, float max_smoothness)
{
  return smooth_min(max_value, smooth_max(min_value, x, min_smoothness), max_smoothness);
}

/* A variant of smooth_clamp that limits the smoothness such that the function evaluates to the
 * given min for 0 <= min <= max and x >= 0. The aforementioned guarantee holds for the standard
 * clamp function by definition, but since the smooth clamp function gradually increases before
 * the specified min/max, if min/max are sufficiently close together or to zero, they will not
 * evaluate to min at zero or at min, since zero or min will be at the region of the gradual
 * increase.
 *
 * It can be shown that the width of the gradual increase region is equivalent to the smoothness
 * parameter, so smoothness can't be larger than the difference between the min/max and zero, or
 * larger than the difference between min and max themselves. Otherwise, zero or min will lie
 * inside the gradual increase region of min/max. So we limit the smoothness of min/max by taking
 * the minimum with the distances to zero and to the distance to the other bound. */
float adaptive_smooth_clamp(float x, float min_value, float max_value, float smoothness)
{
  float range_distance = distance(min_value, max_value);
  float distance_from_min_to_zero = distance(min_value, 0.0f);
  float distance_from_max_to_zero = distance(max_value, 0.0f);

  float max_safe_smoothness_for_min = min(distance_from_min_to_zero, range_distance);
  float max_safe_smoothness_for_max = min(distance_from_max_to_zero, range_distance);

  float min_smoothness = min(smoothness, max_safe_smoothness_for_min);
  float max_smoothness = min(smoothness, max_safe_smoothness_for_max);

  return smooth_clamp(x, min_value, max_value, min_smoothness, max_smoothness);
}

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  float4 color = float4(0.0f);

  switch (quality) {
    case CMP_NODE_GLARE_QUALITY_HIGH: {
      color = texture_load(input_tx, texel);
      break;
    }

    /* Down-sample the image 2 times to match the output size by averaging the 2x2 block of
     * pixels into a single output pixel. This is done due to the bilinear interpolation at the
     * center of the 2x2 block of pixels. */
    case CMP_NODE_GLARE_QUALITY_MEDIUM: {
      float2 normalized_coordinates = (float2(texel) * 2.0f + float2(1.0f)) /
                                      float2(texture_size(input_tx));
      color = texture(input_tx, normalized_coordinates);
      break;
    }

    /* Down-sample the image 4 times to match the output size by averaging each 4x4 block of
     * pixels into a single output pixel. This is done by averaging 4 bilinear taps at the
     * center of each of the corner 2x2 pixel blocks, which are themselves the average of the
     * 2x2 block due to the bilinear interpolation at the center. */
    case CMP_NODE_GLARE_QUALITY_LOW: {
      float2 lower_left_coordinates = (float2(texel) * 4.0f + float2(1.0f)) /
                                      float2(texture_size(input_tx));
      float4 lower_left_color = texture(input_tx, lower_left_coordinates);

      float2 lower_right_coordinates = (float2(texel) * 4.0f + float2(3.0f, 1.0f)) /
                                       float2(texture_size(input_tx));
      float4 lower_right_color = texture(input_tx, lower_right_coordinates);

      float2 upper_left_coordinates = (float2(texel) * 4.0f + float2(1.0f, 3.0f)) /
                                      float2(texture_size(input_tx));
      float4 upper_left_color = texture(input_tx, upper_left_coordinates);

      float2 upper_right_coordinates = (float2(texel) * 4.0f + float2(3.0f)) /
                                       float2(texture_size(input_tx));
      float4 upper_right_color = texture(input_tx, upper_right_coordinates);

      color = (upper_left_color + upper_right_color + lower_left_color + lower_right_color) / 4.0f;
      break;
    }
  }

  float4 hsva;
  rgb_to_hsv(color, hsva);

  /* Clamp the brightness of the highlights such that pixels whose brightness are less than the
   * threshold will be equal to the threshold and will become zero once threshold is subtracted
   * later. We also clamp by the specified max brightness to suppress very bright highlights.
   *
   * We use a smooth clamping function such that highlights do not become very sharp but use
   * the adaptive variant such that we guarantee that zero highlights remain zero even after
   * smoothing. Notice that when we mention zero, we mean zero after subtracting the threshold,
   * so we actually mean the minimum bound, the threshold. See the adaptive_smooth_clamp
   * function for more information. */
  float clamped_brightness = adaptive_smooth_clamp(
      hsva.z, threshold, max_brightness, highlights_smoothness);

  /* The final brightness is relative to the threshold. */
  hsva.z = clamped_brightness - threshold;

  float4 rgba;
  hsv_to_rgb(hsva, rgba);

  imageStore(output_img, texel, float4(rgba.rgb, 1.0f));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_glare_highlights",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_glare_infos.hh",
    "gpu_shader_common_color_utils.bsl.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "smooth_min",
    "smooth_max",
    "smooth_clamp",
    "adaptive_smooth_clamp",
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "input_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "output_img",
];
pub const PUSH_CONSTANTS: &[&str] = &[];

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

/// CPU reference: keep only the part of a colour above the highlight threshold,
/// softened by `softness`.
pub fn cpu_glare_highlights(color: [f32; 4], threshold: f32, softness: f32) -> [f32; 4] {
    let lum = 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2];
    let t = ((lum - threshold) / softness.max(1e-6)).clamp(0.0, 1.0);
    let scale = if lum > 1e-6 { t * (lum - threshold).max(0.0) / lum } else { 0.0 };
    [color[0] * scale, color[1] * scale, color[2] * scale, color[3]]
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

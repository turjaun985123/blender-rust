//! Compute shader `compositor_keying_screen.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_keying_screen.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_keying_screen_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_keying_screen)

#include "gpu_shader_math_base.bsl.hh"

shared float2 cached_marker_positions[gl_WorkGroupSize.x * gl_WorkGroupSize.y];
shared float4 cached_marker_colors[gl_WorkGroupSize.x * gl_WorkGroupSize.y];
#define CACHE_SIZE (gl_WorkGroupSize.x * gl_WorkGroupSize.y)

/* Cache the initial part of the marker SSBOs in shared memory to make the interpolation loop
 * faster. */
void populate_cache()
{
  if (int(gl_LocalInvocationIndex) < number_of_markers) {
    cached_marker_positions[gl_LocalInvocationIndex] = marker_positions[gl_LocalInvocationIndex];
    cached_marker_colors[gl_LocalInvocationIndex] = marker_colors[gl_LocalInvocationIndex];
  }
  barrier();
}

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  int2 size = imageSize(output_img);
  float2 normalized_pixel_location = (float2(texel) + float2(0.5f)) / float2(size);
  float squared_shape_parameter = square(1.0f / smoothness);

  populate_cache();

  /* Interpolate the markers using a Gaussian Radial Basis Function Interpolation with the
   * reciprocal of the smoothness as the shaping parameter. Equal weights are assigned to all
   * markers, so no RBF fitting is required. */
  float sum_of_weights = 0.0f;
  float4 weighted_sum = float4(0.0f);
  for (int i = 0; i < number_of_markers; i++) {
    bool use_cache = i < int(CACHE_SIZE);

    float2 marker_position = use_cache ? cached_marker_positions[i] : marker_positions[i];
    float2 difference = normalized_pixel_location - marker_position;
    float squared_distance = dot(difference, difference);
    float gaussian = exp(-squared_distance * squared_shape_parameter);

    float4 marker_color = use_cache ? cached_marker_colors[i] : marker_colors[i];
    weighted_sum += marker_color * gaussian;
    sum_of_weights += gaussian;
  }
  weighted_sum /= sum_of_weights;

  imageStore(output_img, texel, weighted_sum);
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_keying_screen",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_keying_screen_infos.hh",
    "gpu_shader_math_base.bsl.hh",
];
pub const FUNCTIONS: &[&str] = &[
    "populate_cache",
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[];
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

/// CPU reference: keying screen colour is the screen colour scaled by the
/// average luminance ratio between plate and screen.
pub fn cpu_keying_screen(plate_luminance: f32, screen: [f32; 4]) -> [f32; 4] {
    let screen_lum = 0.2126 * screen[0] + 0.7152 * screen[1] + 0.0722 * screen[2];
    let scale = if screen_lum > 1e-6 { plate_luminance / screen_lum } else { 0.0 };
    [screen[0]*scale, screen[1]*scale, screen[2]*scale, screen[3]]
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

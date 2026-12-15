//! Compute shader `compositor_glare_simple_star_vertical_pass.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_glare_simple_star_vertical_pass.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_glare_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_glare_simple_star_vertical_pass)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int height = imageSize(vertical_img).y;

  /* For each iteration, apply a causal filter followed by a non causal filters along the column
   * mapped to the current thread invocation. */
  for (int i = 0; i < iterations; i++) {
    /* Causal Pass:
     * Sequentially apply a causal filter running from bottom to top by mixing the value of the
     * pixel in the column with the average value of the previous output and next input in the same
     * column. */
    for (int y = 0; y < height; y++) {
      int2 texel = int2(gl_GlobalInvocationID.x, y);
      float4 previous_output = imageLoad(vertical_img, texel - int2(0, i));
      float4 current_input = imageLoad(vertical_img, texel);
      float4 next_input = imageLoad(vertical_img, texel + int2(0, i));

      float4 neighbor_average = (previous_output + next_input) / 2.0f;
      float4 causal_output = mix(current_input, neighbor_average, fade_factor);
      imageStore(vertical_img, texel, causal_output);
      imageFence(vertical_img);
    }

    /* Non Causal Pass:
     * Sequentially apply a non causal filter running from top to bottom by mixing the value of the
     * pixel in the column with the average value of the previous output and next input in the same
     * column. */
    for (int y = height - 1; y >= 0; y--) {
      int2 texel = int2(gl_GlobalInvocationID.x, y);
      float4 previous_output = imageLoad(vertical_img, texel + int2(0, i));
      float4 current_input = imageLoad(vertical_img, texel);
      float4 next_input = imageLoad(vertical_img, texel - int2(0, i));

      float4 neighbor_average = (previous_output + next_input) / 2.0f;
      float4 non_causal_output = mix(current_input, neighbor_average, fade_factor);
      imageStore(vertical_img, texel, non_causal_output);
      imageFence(vertical_img);
    }
  }

  /* For each pixel in the column mapped to the current invocation thread, add the result of the
   * horizontal pass to the vertical pass. */
  for (int y = 0; y < height; y++) {
    int2 texel = int2(gl_GlobalInvocationID.x, y);
    float4 horizontal = texture_load(horizontal_tx, texel);
    float4 vertical = imageLoad(vertical_img, texel);
    float4 combined = horizontal + vertical;
    imageStore(vertical_img, texel, float4(combined.rgb, 1.0f));
  }
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_glare_simple_star_vertical_pass",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_glare_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "horizontal_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "vertical_img",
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

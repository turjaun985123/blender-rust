//! Compute shader `compositor_glare_ghost_base.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_glare_ghost_base.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_glare_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_glare_ghost_base)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int2 input_size = texture_size(small_ghost_tx);

  /* Add 0.5 to evaluate the input sampler at the center of the pixel and divide by the image size
   * to get the coordinates into the sampler's expected [0, 1] range. */
  float2 coordinates = (float2(texel) + float2(0.5f)) / float2(input_size);

  /* The small ghost is scaled down with the origin as the center of the image by a factor
   * of 2.13, while the big ghost is flipped and scaled up with the origin as the center of the
   * image by a factor of 0.97. Note that 1) The negative scale implements the flipping. 2)
   * Factors larger than 1 actually scales down the image since the factor multiplies the
   * coordinates and not the images itself. 3) The values are arbitrarily chosen using visual
   * judgment. */
  float small_ghost_scale = 2.13f;
  float big_ghost_scale = -0.97f;

  /* Scale the coordinates for the small and big ghosts, pre subtract 0.5 and post add 0.5 to use
   * 0.5 as the origin of the scaling. Notice that the big ghost is flipped due to the negative
   * scale. */
  float2 small_ghost_coordinates = (coordinates - 0.5f) * small_ghost_scale + 0.5f;
  float2 big_ghost_coordinates = (coordinates - 0.5f) * big_ghost_scale + 0.5f;

  /* The values of the ghosts are attenuated by the inverse distance to the center, such that they
   * are maximum at the center and become zero further from the center, making sure to take the
   * aforementioned scale into account. */
  float distance_to_center = distance(coordinates, float2(0.5f)) * 2.0f;
  float small_ghost_attenuator = max(0.0f, 1.0f - distance_to_center * small_ghost_scale);
  float big_ghost_attenuator = max(0.0f, 1.0f - distance_to_center * abs(big_ghost_scale));

  float4 small_ghost = texture(small_ghost_tx, small_ghost_coordinates) * small_ghost_attenuator;
  float4 big_ghost = texture(big_ghost_tx, big_ghost_coordinates) * big_ghost_attenuator;

  imageStore(combined_ghost_img, texel, small_ghost + big_ghost);
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_glare_ghost_base",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_glare_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "big_ghost_tx",
    "small_ghost_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "combined_ghost_img",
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

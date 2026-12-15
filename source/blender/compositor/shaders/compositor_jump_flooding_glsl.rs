//! Compute shader `compositor_jump_flooding.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_jump_flooding.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

/* This shader implements a single pass of the Jump Flooding algorithm described in sections 3.1
 * and 3.2 of the paper:
 *
 *   Rong, Guodong, and Tiow-Seng Tan. "Jump flooding in GPU with applications to Voronoi diagram
 *   and distance transform." Proceedings of the 2006 symposium on Interactive 3D graphics and
 *   games. 2006.
 *
 * The shader is a straightforward implementation of the aforementioned sections of the paper,
 * noting that the nil special value in the paper is equivalent to JUMP_FLOODING_NON_FLOODED_VALUE.
 *
 * The `gpu_shader_compositor_jump_flooding_lib.glsl` library contains the necessary utility
 * functions to initialize and encode the jump flooding values. */

#include "infos/compositor_jump_flooding_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_jump_flooding)

#include "gpu_shader_compositor_jump_flooding_lib.glsl"
#include "gpu_shader_compositor_texture_utilities.glsl"
#include "gpu_shader_math_vector.bsl.hh"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  /* For each of the previously flooded pixels in the 3x3 window of the given step size around the
   * center pixel, find the position of the closest seed pixel that is closest to the current
   * center pixel. */
  int2 closest_seed_texel = int2(0.0f);
  float minimum_squared_distance = FLT_MAX;
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      int2 offset = int2(i, j) * step_size;

      /* Use #JUMP_FLOODING_NON_FLOODED_VALUE as a fallback value to exempt out of bound pixels
       * from the loop as can be seen in the following continue condition. */
      int4 fallback = int4(JUMP_FLOODING_NON_FLOODED_VALUE, int2(0));
      int2 jump_flooding_value = texture_load(input_tx, texel + offset, fallback).xy;

      /* The pixel is either not flooded yet or is out of bound, so skip it. */
      if (all(equal(jump_flooding_value, JUMP_FLOODING_NON_FLOODED_VALUE))) {
        continue;
      }

      /* The neighboring pixel is flooded, so its flooding value is the texel of the closest seed
       * pixel to this neighboring pixel. */
      int2 closest_seed_texel_to_neighbor = jump_flooding_value;

      /* Compute the squared distance to the neighbor's closest seed pixel. */
      float squared_distance = distance_squared(float2(closest_seed_texel_to_neighbor),
                                                float2(texel));

      if (squared_distance < minimum_squared_distance) {
        minimum_squared_distance = squared_distance;
        closest_seed_texel = closest_seed_texel_to_neighbor;
      }
    }
  }

  /* If the minimum squared distance is still #FLT_MAX, that means the loop never got past the
   * continue condition and thus no flooding happened. If flooding happened, we encode the closest
   * seed texel in the format expected by the algorithm. */
  bool flooding_happened = minimum_squared_distance != FLT_MAX;
  int2 jump_flooding_value = encode_jump_flooding_value(closest_seed_texel, flooding_happened);

  imageStore(output_img, texel, int4(jump_flooding_value, int2(0)));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_jump_flooding",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_jump_flooding_infos.hh",
    "gpu_shader_compositor_jump_flooding_lib.glsl",
    "gpu_shader_compositor_texture_utilities.glsl",
    "gpu_shader_math_vector.bsl.hh",
];
pub const FUNCTIONS: &[&str] = &[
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

/// CPU reference: one jump-flooding step; each texel adopts the closest seed
/// found among neighbours at the given stride.
pub fn cpu_jump_flooding_step(seeds: &ImageBuffer, stride: i32) -> ImageBuffer {
    let mut out = ImageBuffer::new(seeds.width, seeds.height);
    for y in 0..seeds.height as i32 { for x in 0..seeds.width as i32 {
        let mut best = seeds.load(x, y);
        let mut best_dist = dist2(best, x, y);
        for dy in [-stride, 0, stride] { for dx in [-stride, 0, stride] {
            let cand = seeds.load(x + dx, y + dy);
            let d = dist2(cand, x, y);
            if d < best_dist { best = cand; best_dist = d; }
        } }
        out.store(x, y, best);
    } }
    out
}
fn dist2(seed: [f32; 4], x: i32, y: i32) -> f32 {
    if seed[2] <= 0.0 { return f32::INFINITY; }
    (seed[0] - x as f32).powi(2) + (seed[1] - y as f32).powi(2)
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

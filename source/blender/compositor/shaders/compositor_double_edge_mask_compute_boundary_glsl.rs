//! Compute shader `compositor_double_edge_mask_compute_boundary.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_double_edge_mask_compute_boundary.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 73;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

/* The Double Edge Mask operation uses a jump flood algorithm to compute a distance transform to
 * the boundary of the inner and outer masks. The algorithm expects an input image whose values are
 * those returned by the initialize_jump_flooding_value function, given the texel location and a
 * boolean specifying if the pixel is a boundary one.
 *
 * Technically, we needn't restrict the output to just the boundary pixels, since the algorithm can
 * still operate if the interior of the masks was also included. However, the algorithm operates
 * more accurately when the number of pixels to be flooded is minimum. */

#include "infos/compositor_double_edge_mask_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_double_edge_mask_compute_boundary)

#include "gpu_shader_compositor_jump_flooding_lib.glsl"
#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  /* Identify if any of the 8 neighbors around the center pixel are not masked. */
  bool has_inner_non_masked_neighbors = false;
  bool has_outer_non_masked_neighbors = false;
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      int2 offset = int2(i, j);

      /* Exempt the center pixel. */
      if (all(equal(offset, int2(0)))) {
        continue;
      }

      if (texture_load(inner_mask_tx, texel + offset).x == 0.0f) {
        has_inner_non_masked_neighbors = true;
      }

      /* If the user specified include_edges_of_image to be true, then we assume the outer mask is
       * bounded by the image boundary, otherwise, we assume the outer mask is open-ended. This is
       * practically implemented by falling back to 0.0 or 1.0 for out of bound pixels. */
      float4 boundary_fallback = include_edges_of_image ? float4(0.0f) : float4(1.0f);
      if (texture_load(outer_mask_tx, texel + offset, boundary_fallback).x == 0.0f) {
        has_outer_non_masked_neighbors = true;
      }

      /* Both are true, no need to continue. */
      if (has_inner_non_masked_neighbors && has_outer_non_masked_neighbors) {
        break;
      }
    }
  }

  bool is_inner_masked = texture_load(inner_mask_tx, texel).x > 0.0f;
  bool is_outer_masked = texture_load(outer_mask_tx, texel).x > 0.0f;

  /* The pixels at the boundary are those that are masked and have non masked neighbors. The inner
   * boundary has a specialization, if include_all_inner_edges is false, only inner boundaries that
   * lie inside the outer mask will be considered a boundary. The outer boundary is only considered
   * if it is not inside the inner mask. */
  bool is_inner_boundary = is_inner_masked && has_inner_non_masked_neighbors &&
                           (is_outer_masked || include_all_inner_edges);
  bool is_outer_boundary = is_outer_masked && !is_inner_masked && has_outer_non_masked_neighbors;

  /* Encode the boundary information in the format expected by the jump flooding algorithm. */
  int2 inner_jump_flooding_value = initialize_jump_flooding_value(texel, is_inner_boundary);
  int2 outer_jump_flooding_value = initialize_jump_flooding_value(texel, is_outer_boundary);

  imageStore(inner_boundary_img, texel, int4(inner_jump_flooding_value, int2(0)));
  imageStore(outer_boundary_img, texel, int4(outer_jump_flooding_value, int2(0)));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_double_edge_mask_compute_boundary",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_double_edge_mask_infos.hh",
    "gpu_shader_compositor_jump_flooding_lib.glsl",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "inner_mask_tx",
    "outer_mask_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "inner_boundary_img",
    "outer_boundary_img",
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

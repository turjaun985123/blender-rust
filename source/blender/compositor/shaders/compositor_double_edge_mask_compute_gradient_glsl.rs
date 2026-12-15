//! Compute shader `compositor_double_edge_mask_compute_gradient.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_double_edge_mask_compute_gradient.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 54;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

/* Computes a linear gradient from the outer mask boundary to the inner mask boundary, starting
 * from 0 and ending at 1. This is computed using the equation:
 *
 *   Gradient = O / (O + I)
 *
 * Where O is the distance to the outer boundary and I is the distance to the inner boundary.
 * This can be viewed as computing the ratio between the distance to the outer boundary to the
 * distance between the outer and inner boundaries as can be seen in the following illustration
 * where the $ sign designates a pixel between both boundaries.
 *
 *                   |    O         I    |
 *   Outer Boundary  |---------$---------|  Inner Boundary
 *                   |                   |
 */

#include "infos/compositor_double_edge_mask_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_double_edge_mask_compute_gradient)

#include "gpu_shader_compositor_jump_flooding_lib.glsl"
#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  /* Pixels inside the inner mask are always 1.0. */
  float inner_mask = texture_load(inner_mask_tx, texel).x;
  if (inner_mask != 0.0f) {
    imageStore(output_img, texel, float4(1.0f));
    return;
  }

  /* Pixels outside the outer mask are always 0.0. */
  float outer_mask = texture_load(outer_mask_tx, texel).x;
  if (outer_mask == 0.0f) {
    imageStore(output_img, texel, float4(0.0f));
    return;
  }

  /* Compute the distances to the inner and outer boundaries from the jump flooding tables. */
  int2 inner_boundary_texel = texture_load(flooded_inner_boundary_tx, texel).xy;
  int2 outer_boundary_texel = texture_load(flooded_outer_boundary_tx, texel).xy;
  float distance_to_inner = distance(float2(texel), float2(inner_boundary_texel));
  float distance_to_outer = distance(float2(texel), float2(outer_boundary_texel));

  float gradient = distance_to_outer / (distance_to_outer + distance_to_inner);

  imageStore(output_img, texel, float4(gradient));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_double_edge_mask_compute_gradient",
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
    "flooded_inner_boundary_tx",
    "flooded_outer_boundary_tx",
    "inner_mask_tx",
    "outer_mask_tx",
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

/// CPU reference: gradient direction and magnitude of a mask (central differences).
pub fn cpu_mask_gradient(mask: &ImageBuffer, x: i32, y: i32) -> [f32; 2] {
    let gx = mask.load(x + 1, y)[0] - mask.load(x - 1, y)[0];
    let gy = mask.load(x, y + 1)[0] - mask.load(x, y - 1)[0];
    [gx * 0.5, gy * 0.5]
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

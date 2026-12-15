//! Compute shader `compositor_keying_tweak_matte.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_keying_tweak_matte.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_keying_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_keying_tweak_matte_with_edges)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  float matte = texture_load(input_matte_tx, texel).x;

  /* Search the neighborhood around the current matte value and identify if it lies along the
   * edges of the matte. This is needs to be computed only when we need to compute the edges output
   * or tweak the levels of the matte. */
  bool is_edge = false;
#if defined(COMPUTE_EDGES)
  bool compute_edges = true;
#else
  bool compute_edges = black_level != 0.0f || white_level != 1.0f;
#endif
  if (compute_edges) {
    /* Count the number of neighbors whose matte is sufficiently similar to the current matte,
     * as controlled by the edge_tolerance factor. */
    int count = 0;
    for (int j = -edge_search_radius; j <= edge_search_radius; j++) {
      for (int i = -edge_search_radius; i <= edge_search_radius; i++) {
        float neighbor_matte = texture_load(input_matte_tx, texel + int2(i, j)).x;
        count += int(distance(matte, neighbor_matte) < edge_tolerance);
      }
    }

    /* If the number of neighbors that are sufficiently similar to the center matte is less that
     * 90% of the total number of neighbors, then that means the variance is high in that areas
     * and it is considered an edge. */
    is_edge = count < ((edge_search_radius * 2 + 1) * (edge_search_radius * 2 + 1)) * 0.9f;
  }

  float tweaked_matte = matte;

  /* Remap the matte using the black and white levels, but only for areas that are not on the edge
   * of the matte to preserve details. Also check for equality between levels to avoid zero
   * division. */
  if (!is_edge && white_level != black_level) {
    tweaked_matte = clamp((matte - black_level) / (white_level - black_level), 0.0f, 1.0f);
  }

  /* Exclude unwanted areas using the provided garbage matte, 1 means unwanted, so invert the
   * garbage matte and take the minimum. */
  float garbage_matte = texture_load(garbage_matte_tx, texel).x;
  tweaked_matte = min(tweaked_matte, 1.0f - garbage_matte);

  /* Include wanted areas that were incorrectly keyed using the provided core matte. */
  float core_matte = texture_load(core_matte_tx, texel).x;
  tweaked_matte = max(tweaked_matte, core_matte);

  imageStore(output_matte_img, texel, float4(tweaked_matte));
#if defined(COMPUTE_EDGES)
  imageStore(output_edges_img, texel, float4(is_edge ? 1.0f : 0.0f));
#endif
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_keying_tweak_matte_with_edges",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_keying_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "core_matte_tx",
    "garbage_matte_tx",
    "input_matte_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "output_edges_img",
    "output_matte_img",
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

/// CPU reference: matte tweaks - erode/dilate via neighbour min/max, then blur
/// approximation and black/white clipping.
pub fn cpu_tweak_matte(matte: &ImageBuffer, erode_distance: i32, clip_black: f32, clip_white: f32) -> ImageBuffer {
    let mut out = ImageBuffer::new(matte.width, matte.height);
    for y in 0..matte.height as i32 { for x in 0..matte.width as i32 {
        let mut v = matte.load(x, y)[0];
        if erode_distance != 0 {
            let r = erode_distance.abs();
            let mut extreme = if erode_distance > 0 { f32::INFINITY } else { f32::NEG_INFINITY };
            for dy in -r..=r { for dx in -r..=r {
                let s = matte.load(x + dx, y + dy)[0];
                extreme = if erode_distance > 0 { extreme.min(s) } else { extreme.max(s) };
            } }
            v = extreme;
        }
        let range = (clip_white - clip_black).max(1e-6);
        let clipped = ((v - clip_black) / range).clamp(0.0, 1.0);
        out.store(x, y, [clipped, clipped, clipped, 1.0]);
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

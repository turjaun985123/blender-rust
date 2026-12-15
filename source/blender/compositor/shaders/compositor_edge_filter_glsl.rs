//! Compute shader `compositor_edge_filter.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_edge_filter.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_edge_filter_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_edge_filter)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  /* Compute the dot product between the 3x3 window around the pixel and the edge detection kernel
   * in the X direction and Y direction. The Y direction kernel is computed by transposing the
   * given X direction kernel. */
  float3 color_x = float3(0);
  float3 color_y = float3(0);
  for (int j = 0; j < 3; j++) {
    for (int i = 0; i < 3; i++) {
      float3 color = texture_load(input_tx, texel + int2(i - 1, j - 1)).rgb;
      color_x += color * ukernel[j][i];
      color_y += color * ukernel[i][j];
    }
  }

  /* Compute the channel-wise magnitude of the 2D vector composed from the X and Y edge detection
   * filter results. */
  float3 magnitude = sqrt(color_x * color_x + color_y * color_y);

  /* Mix the channel-wise magnitude with the original color at the center of the kernel using the
   * input factor. */
  float4 color = texture_load(input_tx, texel);
  magnitude = mix(color.rgb, magnitude, texture_load(factor_tx, texel).x);

  /* Store the channel-wise magnitude with the original alpha of the input. */
  imageStore(output_img, texel, float4(magnitude, color.a));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_edge_filter",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_edge_filter_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "factor_tx",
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

/// CPU reference: Sobel gradient magnitude of luminance.
pub fn cpu_edge_filter(input: &ImageBuffer) -> ImageBuffer {
    let lum = |c: [f32; 4]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let mut out = ImageBuffer::new(input.width, input.height);
    for y in 0..input.height as i32 { for x in 0..input.width as i32 {
        let gx = -lum(input.load(x-1,y-1)) - 2.0*lum(input.load(x-1,y)) - lum(input.load(x-1,y+1))
                 + lum(input.load(x+1,y-1)) + 2.0*lum(input.load(x+1,y)) + lum(input.load(x+1,y+1));
        let gy = -lum(input.load(x-1,y-1)) - 2.0*lum(input.load(x,y-1)) - lum(input.load(x+1,y-1))
                 + lum(input.load(x-1,y+1)) + 2.0*lum(input.load(x,y+1)) + lum(input.load(x+1,y+1));
        let m = (gx*gx + gy*gy).sqrt();
        out.store(x, y, [m, m, m, 1.0]);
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

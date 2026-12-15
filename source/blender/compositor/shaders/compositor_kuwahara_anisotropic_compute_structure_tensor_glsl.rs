//! Compute shader `compositor_kuwahara_anisotropic_compute_structure_tensor.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_kuwahara_anisotropic_compute_structure_tensor.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

/* Computes the structure tensor of the image using a Dirac delta window function as described in
 * section "3.2 Local Structure Estimation" of the paper:
 *
 *   Kyprianidis, Jan Eric. "Image and video abstraction by multi-scale anisotropic Kuwahara
 *   filtering." 2011.
 *
 * The structure tensor should then be smoothed using a Gaussian function to eliminate high
 * frequency details. */

#include "infos/compositor_kuwahara_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_kuwahara_anisotropic_compute_structure_tensor)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  /* The weight kernels of the filter optimized for rotational symmetry described in section
   * "3.2.1 Gradient Calculation". */
  constexpr float corner_weight = 0.182f;
  constexpr float center_weight = 1.0f - 2.0f * corner_weight;

  float3 x_partial_derivative = texture_load(input_tx, texel + int2(-1, 1)).rgb * -corner_weight +
                                texture_load(input_tx, texel + int2(-1, 0)).rgb * -center_weight +
                                texture_load(input_tx, texel + int2(-1, -1)).rgb * -corner_weight +
                                texture_load(input_tx, texel + int2(1, 1)).rgb * corner_weight +
                                texture_load(input_tx, texel + int2(1, 0)).rgb * center_weight +
                                texture_load(input_tx, texel + int2(1, -1)).rgb * corner_weight;

  float3 y_partial_derivative = texture_load(input_tx, texel + int2(-1, 1)).rgb * corner_weight +
                                texture_load(input_tx, texel + int2(0, 1)).rgb * center_weight +
                                texture_load(input_tx, texel + int2(1, 1)).rgb * corner_weight +
                                texture_load(input_tx, texel + int2(-1, -1)).rgb * -corner_weight +
                                texture_load(input_tx, texel + int2(0, -1)).rgb * -center_weight +
                                texture_load(input_tx, texel + int2(1, -1)).rgb * -corner_weight;

  float dxdx = dot(x_partial_derivative, x_partial_derivative);
  float dxdy = dot(x_partial_derivative, y_partial_derivative);
  float dydy = dot(y_partial_derivative, y_partial_derivative);

  /* We encode the structure tensor in a vec4 using a column major storage order. */
  float4 structure_tensor = float4(dxdx, dxdy, dxdy, dydy);

  imageStore(structure_tensor_img, texel, structure_tensor);
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_kuwahara_anisotropic_compute_structure_tensor",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_kuwahara_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "input_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "structure_tensor_img",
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

/// CPU reference: structure tensor [xx, xy, yy] of luminance gradients, box-smoothed.
pub fn cpu_structure_tensor(input: &ImageBuffer, radius: i32) -> ImageBuffer {
    let lum = |c: [f32; 4]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let mut out = ImageBuffer::new(input.width, input.height);
    for y in 0..input.height as i32 { for x in 0..input.width as i32 {
        let (mut xx, mut xy, mut yy, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for dy in -radius..=radius { for dx in -radius..=radius {
            let gx = (lum(input.load(x+dx+1, y+dy)) - lum(input.load(x+dx-1, y+dy))) * 0.5;
            let gy = (lum(input.load(x+dx, y+dy+1)) - lum(input.load(x+dx, y+dy-1))) * 0.5;
            xx += gx * gx; xy += gx * gy; yy += gy * gy; n += 1.0;
        } }
        out.store(x, y, [xx / n, xy / n, yy / n, 1.0]);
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

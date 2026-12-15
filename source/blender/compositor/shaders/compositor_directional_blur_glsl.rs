//! Compute shader `compositor_directional_blur.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_directional_blur.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_directional_blur_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_directional_blur)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float2 input_size = float2(texture_size(input_tx));

  float2 coordinates = float2(texel) + float2(0.5f);

  float current_sin = 0.0f;
  float current_cos = 1.0f;
  float current_scale = 1.0f;
  float2 current_translation = float2(0.0f);

  /* For each iteration, accumulate the input at the transformed coordinates, then increment the
   * transformations for the next iteration. */
  float4 accumulated_color = float4(0.0f);
  for (int i = 0; i < iterations; i++) {
    /* Transform the coordinates by first offsetting the origin, scaling, translating, rotating,
     * then finally restoring the origin. Notice that we do the inverse of each of the transforms,
     * since we are transforming the coordinates, not the image. */
    float2 transformed_coordinates = coordinates;
    transformed_coordinates -= origin;
    transformed_coordinates /= current_scale;
    transformed_coordinates -= current_translation;
    transformed_coordinates = transformed_coordinates *
                              float2x2(current_cos, current_sin, -current_sin, current_cos);
    transformed_coordinates += origin;

    accumulated_color += texture(input_tx, transformed_coordinates / input_size);

    current_scale += delta_scale;
    current_translation += delta_translation;

    /* Those are the sine and cosine addition identities. Used to avoid computing sine and cosine
     * at each iteration. */
    float new_sin = current_sin * delta_rotation_cos + current_cos * delta_rotation_sin;
    current_cos = current_cos * delta_rotation_cos - current_sin * delta_rotation_sin;
    current_sin = new_sin;
  }

  imageStore(output_img, texel, accumulated_color / iterations);
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_directional_blur",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_directional_blur_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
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

/// CPU reference: box blur along a direction vector, `iterations` taps each way.
pub fn cpu_directional_blur(input: &ImageBuffer, direction: [f32; 2], iterations: i32) -> ImageBuffer {
    let mut out = ImageBuffer::new(input.width, input.height);
    let len = (direction[0]*direction[0] + direction[1]*direction[1]).sqrt().max(1e-6);
    let step = [direction[0] / len, direction[1] / len];
    for y in 0..input.height as i32 { for x in 0..input.width as i32 {
        let (mut acc, mut n) = ([0.0f32; 4], 0.0f32);
        for i in -iterations..=iterations {
            let sx = x + (step[0] * i as f32).round() as i32;
            let sy = y + (step[1] * i as f32).round() as i32;
            let c = input.load(sx, sy);
            for ch in 0..4 { acc[ch] += c[ch]; }
            n += 1.0;
        }
        out.store(x, y, [acc[0]/n, acc[1]/n, acc[2]/n, acc[3]/n]);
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

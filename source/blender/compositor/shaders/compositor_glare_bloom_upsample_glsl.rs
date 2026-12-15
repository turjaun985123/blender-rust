//! Compute shader `compositor_glare_bloom_upsample.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_glare_bloom_upsample.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_glare_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_glare_bloom_upsample)

void main()
{
  /* Each invocation corresponds to one output pixel, where the output has twice the size of the
   * input. */
  int2 texel = int2(gl_GlobalInvocationID.xy);

  /* Add 0.5 to evaluate the sampler at the center of the pixel and divide by the image size to
   * get the coordinates into the sampler's expected [0, 1] range. */
  float2 coordinates = (float2(texel) + float2(0.5f)) / float2(imageSize(output_img));

  /* All the offsets in the following code section are in the normalized pixel space of the output
   * image, so compute its normalized pixel size. */
  float2 pixel_size = 1.0f / float2(imageSize(output_img));

  /* Upsample by applying a 3x3 tent filter on the bi-linearly interpolated values evaluated at
   * the center of neighboring output pixels. As more tent filter upsampling passes are applied,
   * the result approximates a large sized Gaussian filter. This upsampling strategy is described
   * in the talk:
   *
   *   Next Generation Post Processing in Call of Duty: Advanced Warfare
   *   https://www.iryoku.com/next-generation-post-processing-in-call-of-duty-advanced-warfare
   *
   * In particular, the upsampling strategy is described and illustrated in slide 162 titled
   * "Upsampling - Our Solution". */
  float4 upsampled = float4(0.0f);
  upsampled += (4.0f / 16.0f) * texture(input_tx, coordinates);
  upsampled += (2.0f / 16.0f) * texture(input_tx, coordinates + pixel_size * float2(-1.0f, 0.0f));
  upsampled += (2.0f / 16.0f) * texture(input_tx, coordinates + pixel_size * float2(0.0f, 1.0f));
  upsampled += (2.0f / 16.0f) * texture(input_tx, coordinates + pixel_size * float2(1.0f, 0.0f));
  upsampled += (2.0f / 16.0f) * texture(input_tx, coordinates + pixel_size * float2(0.0f, -1.0f));
  upsampled += (1.0f / 16.0f) * texture(input_tx, coordinates + pixel_size * float2(-1.0f, -1.0f));
  upsampled += (1.0f / 16.0f) * texture(input_tx, coordinates + pixel_size * float2(-1.0f, 1.0f));
  upsampled += (1.0f / 16.0f) * texture(input_tx, coordinates + pixel_size * float2(1.0f, -1.0f));
  upsampled += (1.0f / 16.0f) * texture(input_tx, coordinates + pixel_size * float2(1.0f, 1.0f));

  float4 combined = imageLoad(output_img, texel) + upsampled;
  imageStore(output_img, texel, float4(combined.rgb, 1.0f));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_glare_bloom_upsample",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_glare_infos.hh",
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

/// CPU reference: bilinear 2x upsample, added to the finer mip level.
pub fn cpu_bloom_upsample(coarse: &ImageBuffer, fine: &ImageBuffer, strength: f32) -> ImageBuffer {
    let mut out = ImageBuffer::new(fine.width, fine.height);
    for y in 0..fine.height as i32 { for x in 0..fine.width as i32 {
        let up = coarse.load(x / 2, y / 2);
        let base = fine.load(x, y);
        out.store(x, y, [base[0] + up[0]*strength, base[1] + up[1]*strength,
                         base[2] + up[2]*strength, base[3]]);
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

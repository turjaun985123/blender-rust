//! Compute shader `compositor_cryptomatte_pick.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_cryptomatte_pick.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

/* Blender provides a Cryptomatte picker operator (UI_OT_eyedropper_color) that can pick a
 * Cryptomatte entity from an image. That image is a specially encoded image that the picker
 * operator can understand. In particular, its red channel is the identifier of the entity in the
 * first rank, while the green and blue channels are arbitrary [0, 1] compressed versions of the
 * identifier to make the image more humane-viewable, but they are actually ignored by the picker
 * operator, as can be seen in functions like eyedropper_color_sample_text_update, where only the
 * red channel is considered.
 *
 * This shader just computes this special image given the first Cryptomatte layer. The output needs
 * to be in full precision since the identifier is a 32-bit float.
 *
 * This is the same concept as the "keyable" image described in section "Matte Extraction:
 * Implementation Details" in the original Cryptomatte publication:
 *
 *   Friedman, Jonah, and Andrew C. Jones. "Fully automatic id mattes with support for motion blur
 *   and transparency." ACM SIGGRAPH 2015 Posters. 2015. 1-1.
 *
 * Except we put the identifier in the red channel by convention instead of the suggested blue
 * channel. */

#include "infos/compositor_cryptomatte_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_cryptomatte_pick)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  /* Each layer stores two ranks, each rank contains a pair, the identifier and the coverage of
   * the entity identified by the identifier. */
  float2 first_rank = texture_load(first_layer_tx, texel).xy;
  float id_of_first_rank = first_rank.x;

  /* There is no logic to this, we just compute arbitrary compressed versions of the identifier in
   * the [0, 1] range to make the image more human-viewable. */
  uint hash_value = floatBitsToUint(id_of_first_rank);
  float green = float(hash_value << 8) / float(0xFFFFFFFFu);
  float blue = float(hash_value << 16) / float(0xFFFFFFFFu);

  imageStore(output_img, texel, float4(id_of_first_rank, green, blue, 1.0f));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_cryptomatte_pick",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_cryptomatte_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "first_layer_tx",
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

/// CPU reference: the dominant cryptomatte ID at a texel is the ID channel with
/// the greatest coverage weight.
pub fn cpu_cryptomatte_pick(ids: [f32; 2], weights: [f32; 2]) -> f32 {
    if weights[0] >= weights[1] { ids[0] } else { ids[1] }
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

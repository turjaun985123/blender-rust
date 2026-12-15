//! Compute shader `compositor_defocus_radius_from_depth.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_defocus_radius_from_depth.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

/* Given a depth texture, compute the radius of the circle of confusion in pixels based on equation
 * (8) of the paper:
 *
 *   Potmesil, Michael, and Indranil Chakravarty. "A lens and aperture camera model for synthetic
 *   image generation." ACM SIGGRAPH Computer Graphics 15.3 (1981): 297-305. */

#include "infos/compositor_defocus_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_defocus_radius_from_depth)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float depth = texture_load(depth_tx, texel).x;

  /* Compute `Vu` in equation (7). */
  const float distance_to_image_of_object = (focal_length * depth) / (depth - focal_length);

  /* Compute C in equation (8). Notice that the last multiplier was included in the absolute since
   * it is negative when the object distance is less than the focal length, as noted in equation
   * (7). */
  float diameter = abs((distance_to_image_of_object - distance_to_image_of_focus) *
                       (focal_length / (f_stop * distance_to_image_of_object)));

  /* The diameter is in meters, so multiply by the pixels per meter. */
  float radius = (diameter / 2.0f) * pixels_per_meter;

  imageStore(radius_img, texel, float4(min(max_radius, radius)));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_defocus_radius_from_depth",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_defocus_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "depth_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "radius_img",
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

/// CPU reference: circle-of-confusion radius from depth, focal distance and f-stop scale.
pub fn cpu_defocus_radius(depth: f32, focal_distance: f32, scale: f32, max_radius: f32) -> f32 {
    if depth <= 0.0 { return max_radius; }
    let coc = scale * (depth - focal_distance).abs() / depth.max(1e-6);
    coc.min(max_radius)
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

//! Compute shader `compositor_box_mask.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_box_mask.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_box_mask_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_box_mask_add)

#include "gpu_shader_compositor_texture_utilities.glsl"

/* TODO(fclem): deduplicate. */
#define CMP_NODE_MASKTYPE_ADD 0
#define CMP_NODE_MASKTYPE_SUBTRACT 1
#define CMP_NODE_MASKTYPE_MULTIPLY 2
#define CMP_NODE_MASKTYPE_NOT 3

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  float2 uv = float2(texel + data_offset) / float2(display_size - int2(1));
  uv -= location;
  uv.y *= float(display_size.y) / float(display_size.x);
  uv = float2x2(cos_angle, -sin_angle, sin_angle, cos_angle) * uv;
  bool is_inside = all(lessThan(abs(uv), size));

  float base_mask_value = texture_load(base_mask_tx, texel).x;
  float value = texture_load(mask_value_tx, texel).x;

  float output_mask_value;
  if (node_type == CMP_NODE_MASKTYPE_ADD) {
    output_mask_value = is_inside ? max(base_mask_value, value) : base_mask_value;
  }
  else if (node_type == CMP_NODE_MASKTYPE_SUBTRACT) {
    output_mask_value = is_inside ? clamp(base_mask_value - value, 0.0f, 1.0f) : base_mask_value;
  }
  else if (node_type == CMP_NODE_MASKTYPE_MULTIPLY) {
    output_mask_value = is_inside ? base_mask_value * value : 0.0f;
  }
  else if (node_type == CMP_NODE_MASKTYPE_NOT) {
    output_mask_value = is_inside ? (base_mask_value > 0.0f ? 0.0f : value) : base_mask_value;
  }

  imageStore(output_mask_img, texel, float4(output_mask_value));
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_box_mask_add",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_box_mask_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "main",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "base_mask_tx",
    "mask_value_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "output_mask_img",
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

/// CPU reference: signed-distance box mask with feathered edges.
pub fn cpu_box_mask(width: u32, height: u32, center: [f32; 2], size: [f32; 2], rotation: f32, feather: f32) -> ImageBuffer {
    let mut out = ImageBuffer::new(width, height);
    let (sin_r, cos_r) = rotation.sin_cos();
    for y in 0..height { for x in 0..width {
        let uv = [(x as f32 + 0.5) / width as f32 - center[0], (y as f32 + 0.5) / height as f32 - center[1]];
        let p = [uv[0]*cos_r - uv[1]*sin_r, uv[0]*sin_r + uv[1]*cos_r];
        let d = [(p[0].abs() - size[0]*0.5), (p[1].abs() - size[1]*0.5)];
        let outside = (d[0].max(0.0).powi(2) + d[1].max(0.0).powi(2)).sqrt();
        let dist = outside + d[0].max(d[1]).min(0.0);
        let v = if feather <= 0.0 { if dist <= 0.0 { 1.0 } else { 0.0 } }
                else { (0.5 - dist / feather).clamp(0.0, 1.0) };
        out.store(x as i32, y as i32, [v, v, v, 1.0]);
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

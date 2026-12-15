//! Backbuffer blit compute shader, embedded as source plus a CPU mirror of
//! its math. Each invocation copies one texel, flipping Y and converting
//! extended-sRGB values to linear scRGB scaled by `sdr_scale`; negative
//! wide-gamut values keep their sign via sign/abs handling.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/shaders/vk_backbuffer_blit_comp.glsl";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

pub const SHADER_NAME: &str = "vk_backbuffer_blit";
pub const STAGE: &str = "compute";
pub const LOCAL_GROUP_SIZE: (u32, u32) = (16, 16);
/// Image 0 read, image 1 write (RGBA16F); push constants in declaration order.
pub const BINDINGS: &[(&str, u32, &str)] = &[
    ("src_img", 0, "SFLOAT_16_16_16_16 read Float2D"),
    ("dst_img", 1, "SFLOAT_16_16_16_16 write Float2D"),
    ("sdr_scale", 0, "push_constant float"),
    ("use_gamma22", 1, "push_constant bool"),
];

pub const GLSL_SOURCE: &str = r#"
float decode_srgb(float c) {
  if (c < 0.04045) { return c < 0.0 ? 0.0 : c / 12.92; }
  return pow((c + 0.055) / 1.055, 2.4);
}
vec3 to_linear(vec3 c) {
#ifdef USE_GAMMA22
  return pow(c, vec3(2.2));
#else
  return vec3(decode_srgb(c.r), decode_srgb(c.g), decode_srgb(c.b));
#endif
}
void main() {
  ivec2 dst = ivec2(gl_GlobalInvocationID.xy);
  ivec2 src = ivec2(dst.x, imageSize(src_img).y - dst.y - 1);
  vec4 color = imageLoad(src_img, src);
  color.rgb = sign(color.rgb) * to_linear(abs(color.rgb)) * sdr_scale;
  imageStore(dst_img, dst, color);
}
"#;

pub fn srgb_to_linear(c: f32) -> f32 {
    if c < 0.04045 {
        if c < 0.0 { 0.0 } else { c / 12.92 }
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn nonlinear_to_linear(c: [f32; 3], use_gamma22: bool) -> [f32; 3] {
    if use_gamma22 {
        [c[0].powf(2.2), c[1].powf(2.2), c[2].powf(2.2)]
    } else {
        [srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2])]
    }
}

/// One texel of the blit: sign-preserving decode, scaled; alpha untouched.
pub fn blit_texel(color: [f32; 4], sdr_scale: f32, use_gamma22: bool) -> [f32; 4] {
    let lin = nonlinear_to_linear([color[0].abs(), color[1].abs(), color[2].abs()], use_gamma22);
    [
        color[0].signum() * lin[0] * sdr_scale,
        color[1].signum() * lin[1] * sdr_scale,
        color[2].signum() * lin[2] * sdr_scale,
        color[3],
    ]
}

pub fn source_texel(dst: (i32, i32), src_size: (i32, i32)) -> (i32, i32) {
    (dst.0, src_size.1 - dst.1 - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decode_endpoints_and_flip() {
        assert_eq!(srgb_to_linear(0.0), 0.0);
        assert!((srgb_to_linear(1.0) - 1.0).abs() < 1e-6);
        assert_eq!(source_texel((3, 0), (10, 8)), (3, 7));
        let out = blit_texel([-1.0, 0.5, 0.0, 0.25], 2.0, false);
        assert!((out[0] + 2.0).abs() < 1e-6);
        assert_eq!(out[3], 0.25);
        assert!(GLSL_SOURCE.contains("USE_GAMMA22"));
    }
}

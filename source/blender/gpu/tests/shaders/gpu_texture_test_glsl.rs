//! Test shader `gpu_texture_test.glsl`: embedded source, create-info names, bindings, CPU mirror.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_texture_test.glsl";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial: create-info declarations live in infos/gpu_shader_test_infos.hh (not in this file); CPU mirror covers the shader body only";

/// Shader source with comments removed; preprocessor and code preserved.
pub const SHADER_SOURCE: &str = r#"#include "infos/gpu_shader_test_infos.hh"

#if defined(GPU_VERTEX_SHADER)

VERTEX_SHADER_CREATE_INFO(gpu_sampler_arg_buf_test)

void main()
{
  gl_Position = float4(0.0f, 0.0f, 0.0f, 1.0f);
  gl_PointSize = 1.0f;
}

#else

FRAGMENT_SHADER_CREATE_INFO(gpu_sampler_arg_buf_test)

void main()
{
  data_out[0] = texture(tex_1, float2(0));
  data_out[1] = texture(tex_2, float2(0));
  data_out[2] = texture(tex_3, float2(0));
  data_out[3] = texture(tex_4, float2(0));
  data_out[4] = texture(tex_5, float2(0));
  data_out[5] = texture(tex_6, float2(0));
  data_out[6] = texture(tex_7, float2(0));
  data_out[7] = texture(tex_8, float2(0));
  data_out[8] = texture(tex_9, float2(0));
  data_out[9] = texture(tex_10, float2(0));
  data_out[10] = texture(tex_11, float2(0));
  data_out[11] = texture(tex_12, float2(0));
  data_out[12] = texture(tex_13, float2(0));
  data_out[13] = texture(tex_14, float2(0));
  data_out[14] = texture(tex_15, float2(0));
  data_out[15] = texture(tex_16, float2(0));
  data_out[16] = texture(tex_17, float2(0));
  data_out[17] = texture(tex_18, float2(0));
}

#endif
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateInfo { pub stage: &'static str, pub name: &'static str }
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo { stage: "vertex", name: "gpu_sampler_arg_buf_test" },
    CreateInfo { stage: "fragment", name: "gpu_sampler_arg_buf_test" }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding { pub name: &'static str }
/// Resource/uniform names referenced by the body; their declarations come
/// from the included create-info header.
pub const BINDINGS: &[Binding] = &[
    Binding { name: "data_out" },
    Binding { name: "tex_1" },
    Binding { name: "tex_2" },
    Binding { name: "tex_3" },
    Binding { name: "tex_4" },
    Binding { name: "tex_5" },
    Binding { name: "tex_6" },
    Binding { name: "tex_7" },
    Binding { name: "tex_8" },
    Binding { name: "tex_9" },
    Binding { name: "tex_10" },
    Binding { name: "tex_11" },
    Binding { name: "tex_12" },
    Binding { name: "tex_13" },
    Binding { name: "tex_14" },
    Binding { name: "tex_15" },
    Binding { name: "tex_16" },
    Binding { name: "tex_17" },
    Binding { name: "tex_18" }
];

/// CPU mirror: 18 samplers tex_1..tex_18 sampled at float2(0).
pub const SAMPLER_COUNT: usize = 18;
pub fn cpu_vertex() -> ([f32; 4], f32) { ([0.0, 0.0, 0.0, 1.0], 1.0) }
pub fn cpu_fragment(texels_at_origin: [[f32; 4]; SAMPLER_COUNT], data_out: &mut [[f32; 4]; SAMPLER_COUNT]) {
    *data_out = texels_at_origin;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_and_create_infos_present() {
        assert!(SHADER_SOURCE.contains("void main"));
        assert!(!CREATE_INFOS.is_empty());
        for info in CREATE_INFOS {
            assert!(SHADER_SOURCE.contains(info.name));
        }
    }
}

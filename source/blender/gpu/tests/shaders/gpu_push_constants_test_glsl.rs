//! Test shader `gpu_push_constants_test.glsl`: embedded source, create-info names, bindings, CPU mirror.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_push_constants_test.glsl";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written-partial: create-info declarations live in infos/gpu_shader_test_infos.hh (not in this file); CPU mirror covers the shader body only";

/// Shader source with comments removed; preprocessor and code preserved.
pub const SHADER_SOURCE: &str = r#"#include "infos/gpu_shader_test_infos.hh"

COMPUTE_SHADER_CREATE_INFO(gpu_push_constants_test)

void main()
{
  data_out[0] = float_in;

  data_out[1] = vec2_in.x;
  data_out[2] = vec2_in.y;

  data_out[3] = vec3_in.x;
  data_out[4] = vec3_in.y;
  data_out[5] = vec3_in.z;

  data_out[6] = vec4_in.x;
  data_out[7] = vec4_in.y;
  data_out[8] = vec4_in.z;
  data_out[9] = vec4_in.w;
}
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateInfo { pub stage: &'static str, pub name: &'static str }
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo { stage: "compute", name: "gpu_push_constants_test" }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding { pub name: &'static str }
/// Resource/uniform names referenced by the body; their declarations come
/// from the included create-info header.
pub const BINDINGS: &[Binding] = &[
    Binding { name: "data_out" },
    Binding { name: "float_in" },
    Binding { name: "vec2_in" },
    Binding { name: "vec3_in" },
    Binding { name: "vec4_in" }
];

/// CPU mirror: flatten 1+2+3+4 push constants into 10 floats.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PushConstants { pub float_in: f32, pub vec2_in: [f32; 2], pub vec3_in: [f32; 3], pub vec4_in: [f32; 4] }
pub fn cpu_main(pc: &PushConstants, data_out: &mut [f32; 10]) {
    data_out[0] = pc.float_in;
    data_out[1] = pc.vec2_in[0]; data_out[2] = pc.vec2_in[1];
    data_out[3] = pc.vec3_in[0]; data_out[4] = pc.vec3_in[1]; data_out[5] = pc.vec3_in[2];
    data_out[6] = pc.vec4_in[0]; data_out[7] = pc.vec4_in[1];
    data_out[8] = pc.vec4_in[2]; data_out[9] = pc.vec4_in[3];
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

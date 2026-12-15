//! Test shader `gpu_specialization_test.glsl`: embedded source, create-info names, bindings, CPU mirror.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_specialization_test.glsl";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: create-info declarations live in infos/gpu_shader_test_infos.hh (not in this file); CPU mirror covers the shader body only";

/// Shader source with comments removed; preprocessor and code preserved.
pub const SHADER_SOURCE: &str = r#"#include "infos/gpu_shader_test_infos.hh"

COMPUTE_SHADER_CREATE_INFO(gpu_graphic_specialization_test)

#if defined(GPU_COMPUTE_SHADER) || defined(GPU_VERTEX_SHADER)

void main()
{
  data_out[0] = int(float_in);
  data_out[1] = int(uint_in);
  data_out[2] = int(int_in);
  data_out[3] = int(bool_in);

#  if defined(GPU_VERTEX_SHADER)
  gl_Position = float4(0.0f, 0.0f, 0.0f, 1.0f);
  gl_PointSize = 1.0f;
#  endif
}

#else

void main() {}

#endif
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateInfo { pub stage: &'static str, pub name: &'static str }
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo { stage: "compute", name: "gpu_graphic_specialization_test" }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding { pub name: &'static str }
/// Resource/uniform names referenced by the body; their declarations come
/// from the included create-info header.
pub const BINDINGS: &[Binding] = &[
    Binding { name: "data_out" },
    Binding { name: "float_in" },
    Binding { name: "uint_in" },
    Binding { name: "int_in" },
    Binding { name: "bool_in" }
];

/// CPU mirror: four specialization constants cast to int; graphic variant is a point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Specialization { pub float_in: f32, pub uint_in: u32, pub int_in: i32, pub bool_in: bool }
pub fn cpu_main(spec: &Specialization, data_out: &mut [i32; 4]) {
    data_out[0] = spec.float_in as i32;
    data_out[1] = spec.uint_in as i32;
    data_out[2] = spec.int_in;
    data_out[3] = spec.bool_in as i32;
}
pub fn cpu_vertex(spec: &Specialization, data_out: &mut [i32; 4]) -> ([f32; 4], f32) {
    cpu_main(spec, data_out);
    ([0.0, 0.0, 0.0, 1.0], 1.0)
}
pub fn cpu_fragment() {}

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

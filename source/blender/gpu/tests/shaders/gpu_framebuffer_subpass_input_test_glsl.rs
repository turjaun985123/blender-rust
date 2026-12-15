//! Test shader `gpu_framebuffer_subpass_input_test.glsl`: embedded source, create-info names, bindings, CPU mirror.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_framebuffer_subpass_input_test.glsl";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: create-info declarations live in infos/gpu_shader_test_infos.hh (not in this file); CPU mirror covers the shader body only";

/// Shader source with comments removed; preprocessor and code preserved.
pub const SHADER_SOURCE: &str = r#"#include "gpu_shader_compat.hh"

#include "infos/gpu_shader_test_infos.hh"

#ifdef GPU_VERTEX_SHADER
VERTEX_SHADER_CREATE_INFO(gpu_framebuffer_subpass_input_test)

void main()
{
  
  int v = gl_VertexID % 3;
  float x = -1.0f + float((v & 1) << 2);
  float y = -1.0f + float((v & 2) << 1);
  gl_Position = float4(x, y, 1.0f, 1.0f);
#  ifdef LAYERED
  
  gpu_Layer = gl_VertexID / 3;
#  endif
}
#endif

#ifdef GPU_FRAGMENT_SHADER
FRAGMENT_SHADER_CREATE_INFO(gpu_framebuffer_subpass_input_test)

#  ifdef WRITE
void main()
{
  out_value = 0xDEADBEEF;
}
#  endif

#  ifdef READ
void main()
{
  out_value = in_value + 495;
}
#  endif

#  ifdef WRITE_LAYERED
void main()
{
  
  out_value = 0x12345678 + gpu_Layer * 0x1000000;
}
#  endif

#  ifdef READ_LAYERED
void main()
{
  
  out_value = in_value + 495 + gpu_Layer * 1000;
}
#  endif

#endif
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateInfo { pub stage: &'static str, pub name: &'static str }
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo { stage: "vertex", name: "gpu_framebuffer_subpass_input_test" },
    CreateInfo { stage: "fragment", name: "gpu_framebuffer_subpass_input_test" }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding { pub name: &'static str }
/// Resource/uniform names referenced by the body; their declarations come
/// from the included create-info header.
pub const BINDINGS: &[Binding] = &[
    Binding { name: "out_value" },
    Binding { name: "in_value" }
];

/// CPU mirror: WRITE 0xDEADBEEF, READ +495, layered terms.
pub fn cpu_vertex(vertex_id: i32, layered: bool) -> ([f32; 4], i32) {
    let v = vertex_id % 3;
    let x = -1.0 + ((v & 1) << 2) as f32;
    let y = -1.0 + ((v & 2) << 1) as f32;
    ([x, y, 1.0, 1.0], if layered { vertex_id / 3 } else { 0 })
}
pub const WRITE_VALUE: i32 = 0xDEADBEEFu32 as i32;
pub fn cpu_fragment_write() -> i32 { WRITE_VALUE }
pub fn cpu_fragment_read(in_value: i32) -> i32 { in_value + 495 }
pub fn cpu_fragment_write_layered(layer: i32) -> i32 { 0x12345678 + layer * 0x1000000 }
pub fn cpu_fragment_read_layered(in_value: i32, layer: i32) -> i32 { in_value + 495 + layer * 1000 }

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

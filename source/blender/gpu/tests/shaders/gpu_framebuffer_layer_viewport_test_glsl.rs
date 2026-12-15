//! Test shader `gpu_framebuffer_layer_viewport_test.glsl`: embedded source, create-info names, bindings, CPU mirror.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_framebuffer_layer_viewport_test.glsl";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: create-info declarations live in infos/gpu_shader_test_infos.hh (not in this file); CPU mirror covers the shader body only";

/// Shader source with comments removed; preprocessor and code preserved.
pub const SHADER_SOURCE: &str = r#"#include "gpu_shader_compat.hh"

#include "infos/gpu_shader_test_infos.hh"

#ifdef GPU_VERTEX_SHADER
VERTEX_SHADER_CREATE_INFO(gpu_framebuffer_layer_viewport_test)

void main()
{
  
  int v = gl_VertexID % 3;
  float x = -1.0f + float((v & 1) << 2);
  float y = -1.0f + float((v & 2) << 1);
  
  gl_Position = float4(x * 2.0f, y * 2.0f, 1.0f, 1.0f);

  int index = gl_VertexID / 3;
  gpu_ViewportIndex = index % 16;
  gpu_Layer = index / 16;
}
#endif

#ifdef GPU_FRAGMENT_SHADER
FRAGMENT_SHADER_CREATE_INFO(gpu_framebuffer_layer_viewport_test)

void main()
{
  out_value = int2(gpu_Layer, gpu_ViewportIndex);
}
#endif
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateInfo { pub stage: &'static str, pub name: &'static str }
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo { stage: "vertex", name: "gpu_framebuffer_layer_viewport_test" },
    CreateInfo { stage: "fragment", name: "gpu_framebuffer_layer_viewport_test" }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding { pub name: &'static str }
/// Resource/uniform names referenced by the body; their declarations come
/// from the included create-info header.
pub const BINDINGS: &[Binding] = &[
    Binding { name: "out_value" }
];

/// CPU mirror: fullscreen triangle scaled x2, viewport=index%16, layer=index/16.
pub fn cpu_vertex(vertex_id: i32) -> ([f32; 4], i32, i32) {
    let v = vertex_id % 3;
    let x = -1.0 + ((v & 1) << 2) as f32;
    let y = -1.0 + ((v & 2) << 1) as f32;
    let index = vertex_id / 3;
    ([x * 2.0, y * 2.0, 1.0, 1.0], index % 16, index / 16)
}
pub fn cpu_fragment(layer: i32, viewport_index: i32) -> [i32; 2] { [layer, viewport_index] }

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

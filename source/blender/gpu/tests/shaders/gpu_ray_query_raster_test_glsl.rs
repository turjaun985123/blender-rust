//! Test shader `gpu_ray_query_raster_test.glsl`: embedded source, create-info names, bindings, CPU mirror.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_ray_query_raster_test.glsl";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: create-info declarations live in infos/gpu_shader_test_infos.hh (not in this file); CPU mirror covers the shader body only";

/// Shader source with comments removed; preprocessor and code preserved.
pub const SHADER_SOURCE: &str = r#"#include "gpu_shader_compat.hh"

#include "infos/gpu_shader_test_infos.hh"

#if defined(GPU_VERTEX_SHADER)
VERTEX_SHADER_CREATE_INFO(gpu_ray_query_raster_test)

void main()
{
  
  int v = gl_VertexID % 3;
  float x = -1.0f + float((v & 1) << 2);
  float y = -1.0f + float((v & 2) << 1);
  gl_Position = float4(x, y, 0.0f, 1.0f);
}
#endif

#if defined(GPU_FRAGMENT_SHADER) || defined(GLSL_CPP_STUBS)
FRAGMENT_SHADER_CREATE_INFO(gpu_ray_query_raster_test)

void main()
{
  int ray_index = int(gl_FragCoord.x);

  rayQuery query;
  rayQueryInitialize(query,
                     scene_as,
                     gpu_RayFlagsTerminateOnFirstHit,
                     0xFFu,
                     ray_pos_in[ray_index].xyz,
                     0.01f,
                     ray_dir_in[ray_index].xyz,
                     5.0f);
  rayQueryProceed(query);

  bool is_hit = rayQueryGetIntersectionType(query, true) != gpu_RayQueryCommittedIntersectionNone;

  hit_out = int(is_hit);
}
#endif
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateInfo { pub stage: &'static str, pub name: &'static str }
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo { stage: "vertex", name: "gpu_ray_query_raster_test" },
    CreateInfo { stage: "fragment", name: "gpu_ray_query_raster_test" }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding { pub name: &'static str }
/// Resource/uniform names referenced by the body; their declarations come
/// from the included create-info header.
pub const BINDINGS: &[Binding] = &[
    Binding { name: "scene_as" },
    Binding { name: "ray_pos_in" },
    Binding { name: "ray_dir_in" },
    Binding { name: "hit_out" }
];

/// CPU mirror: fragment ray query, ray index from gl_FragCoord.x.
pub const RAY_T_MIN: f32 = 0.01;
pub const RAY_T_MAX: f32 = 5.0;
pub const RAY_MASK: u32 = 0xFF;
pub fn cpu_vertex(vertex_id: i32) -> [f32; 4] {
    let v = vertex_id % 3;
    [-1.0 + ((v & 1) << 2) as f32, -1.0 + ((v & 2) << 1) as f32, 0.0, 1.0]
}
pub fn cpu_fragment(frag_coord_x: f32, hit: bool) -> (i32, i32) { (frag_coord_x as i32, hit as i32) }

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

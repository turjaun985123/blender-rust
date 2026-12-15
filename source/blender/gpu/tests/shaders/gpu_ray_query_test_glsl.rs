//! Test shader `gpu_ray_query_test.glsl`: embedded source, create-info names, bindings, CPU mirror.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_ray_query_test.glsl";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: create-info declarations live in infos/gpu_shader_test_infos.hh (not in this file); CPU mirror covers the shader body only";

/// Shader source with comments removed; preprocessor and code preserved.
pub const SHADER_SOURCE: &str = r#"#include "infos/gpu_shader_test_infos.hh"

COMPUTE_SHADER_CREATE_INFO(gpu_ray_query_test)

void main()
{
  uint ray_index = gl_GlobalInvocationID.x;

  rayQuery query;
  rayQueryInitialize(query,
                     scene_as,
                     gpu_RayFlagsTerminateOnFirstHit,
                     intersection_mask_in,
                     ray_pos_in[ray_index].xyz,
                     0.01,
                     ray_dir_in[ray_index].xyz,
                     5.0);
  rayQueryProceed(query);

  bool is_hit = rayQueryGetIntersectionType(query, true) != gpu_RayQueryCommittedIntersectionNone;

  hit_out[ray_index] = uint(is_hit);
}
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateInfo { pub stage: &'static str, pub name: &'static str }
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo { stage: "compute", name: "gpu_ray_query_test" }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding { pub name: &'static str }
/// Resource/uniform names referenced by the body; their declarations come
/// from the included create-info header.
pub const BINDINGS: &[Binding] = &[
    Binding { name: "scene_as" },
    Binding { name: "ray_pos_in" },
    Binding { name: "ray_dir_in" },
    Binding { name: "hit_out" },
    Binding { name: "intersection_mask_in" }
];

/// CPU mirror: terminate-on-first-hit, caller mask, t in [0.01, 5.0].
pub const RAY_T_MIN: f32 = 0.01;
pub const RAY_T_MAX: f32 = 5.0;
pub fn cpu_main(hit: bool) -> u32 { hit as u32 }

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

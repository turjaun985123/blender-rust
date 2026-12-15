//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_shadow_visibility.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Compute culling of shadow casters against extruded frustum (pass/fail visibility bits).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_shadow_visibility.bsl.hh";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written-partial";
pub const OMISSIONS: &str = "full BSL bodies re-expressed as GLSL skeleton + CPU mirror of core math; GPU execution, resource-table plumbing and clipping/select plumbing not mirrored";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Vertex, Fragment, Compute, Geometry, Library }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access { Read, Write, ReadWrite }
#[derive(Clone, Debug)]
pub struct Binding { pub slot: i32, pub kind: &'static str, pub name: &'static str, pub access: Access }
#[derive(Clone, Debug)]
pub struct PipelineDef { pub name: &'static str, pub kind: &'static str, pub stages: &'static str }
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

pub const INCLUDES: &[&str] = &["draw_intersect.bsl.hh", "workbench_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Compute, "culling_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "storage", name: "const ObjectBounds", access: Access::Read },
    Binding { slot: 2, kind: "uniform", name: "ExtrudedFrustum extruded_frustum", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int resource_len", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int view_len", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool force_fail_method", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 shadow_direction", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool dynamic_pass_selection", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "compute_dynamic_pass_type", kind: "PipelineCompute", stages: "culling_main, Constants{.dynamic_pass_selection = true}" },
    PipelineDef { name: "compute_static_pass_type", kind: "PipelineCompute", stages: "culling_main, Constants{.dynamic_pass_selection = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// storage(0) bounds, uniform(2) ExtrudedFrustum, storage(1/2) visibility
// bit buffers; push resource_len, view_len, force_fail_method,
// shadow_direction. local_size DRW_VISIBILITY_GROUP_SIZE.
// Box visible unless a plane separates all 8 corners; near-plane
// intersection test displaces corners by shadow_direction*1e5.
"#;

pub fn box_visible(corners: [Float3;8], planes: &[Float4]) -> bool {
    for plane in planes {
        let separating = corners.iter().all(|c|
            c[0]*plane[0]+c[1]*plane[1]+c[2]*plane[2] - plane[3] > 0.0);
        if separating { return false; }
    }
    true
}
pub fn intersects_near_plane(corners: [Float3;8], near_plane: Float4,
                             shadow_direction: Float3) -> bool {
    let (mut pos, mut neg) = (false, false);
    for c in corners {
        for displace in 0..2 {
            let corner = [0,1,2].map(|i| c[i] + shadow_direction[i]*1e5*displace as f32);
            let d = corner[0]*-near_plane[0] + corner[1]*-near_plane[1]
                  + corner[2]*-near_plane[2] - near_plane[3];
            if d <= 0.0 { neg = true; } else { pos = true; }
            if pos && neg { return true; }
        }
    }
    false
}
/// Clear visibility bit when not visible (atomicAnd mirror).
pub fn set_visibility(buf: &mut [u32], instance_id: u32, visible: bool) {
    if !visible {
        buf[(instance_id/32) as usize] &= !(1u32 << (instance_id & 31));
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn visibility() {
        let corners = [[0.0;3];8];
        assert!(box_visible(corners, &[[1.0,0.0,0.0,1.0]]));
        assert!(!box_visible([[2.0,0.0,0.0];8], &[[1.0,0.0,0.0,1.0]]));
        let mut buf = [u32::MAX;2];
        set_visibility(&mut buf, 33, false);
        assert_eq!(buf[1], !(1u32<<1));
        set_visibility(&mut buf, 33, true);
        assert_eq!(buf[1], !(1u32<<1));
    }
}

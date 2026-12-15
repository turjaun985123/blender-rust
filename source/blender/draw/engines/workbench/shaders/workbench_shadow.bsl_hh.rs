//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_shadow.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Workbench shadow volume extrusion (geometry-emulated caps/sides, pass/fail methods).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_shadow.bsl.hh";
pub const ORIGINAL_LINES: u32 = 432;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_attribute_load_lib.glsl", "gpu_shader_index_load.bsl.hh", "gpu_shader_math_vector.bsl.hh", "workbench_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Vertex, "vert_main_caps"), (ShaderStage::Fragment, "frag_main"), (ShaderStage::Fragment, "frag_debug")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 3, kind: "storage", name: "const float", access: Access::Read },
    Binding { slot: 1, kind: "uniform", name: "ShadowPassData pass_data", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int2 gpu_attr_3", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool double_manifold", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool shadow_pass", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "pass_manifold_no_caps", kind: "PipelineGraphic", stages: "vert_main, frag_main, Constants{.double_manifold = false, .shadow_pass = true}" },
    PipelineDef { name: "pass_no_manifold_no_caps", kind: "PipelineGraphic", stages: "vert_main, frag_main, Constants{.double_manifold = true, .shadow_pass = true}" },
    PipelineDef { name: "fail_manifold_caps", kind: "PipelineGraphic", stages: "vert_main_caps, frag_main, Constants{.double_manifold = false, .shadow_pass = false}" },
    PipelineDef { name: "fail_manifold_no_caps", kind: "PipelineGraphic", stages: "vert_main, frag_main, Constants{.double_manifold = false, .shadow_pass = false}" },
    PipelineDef { name: "fail_no_manifold_caps", kind: "PipelineGraphic", stages: "vert_main_caps, frag_main, Constants{.double_manifold = true, .shadow_pass = false}" },
    PipelineDef { name: "fail_no_manifold_no_caps", kind: "PipelineGraphic", stages: "vert_main, frag_main, Constants{.double_manifold = true, .shadow_pass = false}" },
    PipelineDef { name: "pass_manifold_no_caps_debug", kind: "PipelineGraphic", stages: "vert_main, frag_debug, Constants{.double_manifold = false, .shadow_pass = true}" },
    PipelineDef { name: "pass_no_manifold_no_caps_debug", kind: "PipelineGraphic", stages: "vert_main, frag_debug, Constants{.double_manifold = true, .shadow_pass = true}" },
    PipelineDef { name: "fail_manifold_caps_debug", kind: "PipelineGraphic", stages: "vert_main_caps, frag_debug, Constants{.double_manifold = false, .shadow_pass = false}" },
    PipelineDef { name: "fail_manifold_no_caps_debug", kind: "PipelineGraphic", stages: "vert_main, frag_debug, Constants{.double_manifold = false, .shadow_pass = false}" },
    PipelineDef { name: "fail_no_manifold_caps_debug", kind: "PipelineGraphic", stages: "vert_main_caps, frag_debug, Constants{.double_manifold = true, .shadow_pass = false}" },
    PipelineDef { name: "fail_no_manifold_no_caps_debug", kind: "PipelineGraphic", stages: "vert_main, frag_debug, Constants{.double_manifold = true, .shadow_pass = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// storage(3) positions, uniform(1) ShadowPassData, push gpu_attr_3.
// Constants double_manifold, shadow_pass. Vertex emulates geometry shader:
// side quads extruded along light direction (4 in -> 2 tris), caps
// (3 in, 2 invocations). Degenerate epsilon 1e-10. Frag stencil only;
// debug frag alpha 0.1.
"#;

pub const DEGENERATE_TRIS_EPSILON: f32 = 1e-10;
pub const SIDE_INPUT_VERTS: u32 = 4;
pub const SIDE_OUTPUT_PRIMS: u32 = 2;
pub const CAP_INPUT_VERTS: u32 = 3;
pub const CAP_INVOCATIONS: u32 = 2;
pub const DEBUG_ALPHA: f32 = 0.1;
/// Extrude a silhouette edge vertex along light direction to far plane.
pub fn extrude_edge(pos: Float3, light_dir: Float3, far: f32) -> Float3 {
    [pos[0]+light_dir[0]*far, pos[1]+light_dir[1]*far, pos[2]+light_dir[2]*far]
}
pub fn is_degenerate(area2: f32) -> bool { area2.abs() < DEGENERATE_TRIS_EPSILON }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn shadow() {
        assert_eq!(extrude_edge([1.0,0.0,0.0],[0.0,0.0,-1.0],10.0),[1.0,0.0,-10.0]);
        assert!(is_degenerate(0.0)); assert!(!is_degenerate(1.0));
    }
}

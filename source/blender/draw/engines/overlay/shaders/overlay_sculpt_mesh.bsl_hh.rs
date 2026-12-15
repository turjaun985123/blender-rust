//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_sculpt_mesh.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Sculpt mask + face-set overlay.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_sculpt_mesh.bsl.hh";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written";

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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float3 fset", access: Access::Read },
    Binding { slot: 2, kind: "attribute", name: "float msk", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float mask_opacity", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float face_sets_opacity", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "sculpt_mask", kind: "PipelineGraphic", stages: "sculpt_mesh::mask::vert_main, sculpt_mesh::mask::frag_main, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "sculpt_mask_clipped", kind: "PipelineGraphic", stages: "sculpt_mesh::mask::vert_main, sculpt_mesh::mask::frag_main, ClippingConstant{.use_clipping = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// attribute pos(0) fset(1) msk(2); push mask_opacity, face_sets_opacity.
// faceset_color = mix(1, fset, face_sets_opacity);
// mask_color = 1 - msk*mask_opacity; frag = faceset*mask, alpha 1.
"#;

pub fn sculpt_mask_vertex(fset: Float3, msk: f32, mask_opacity: f32,
                          face_sets_opacity: f32) -> (Float3, f32) {
    let fc = [0,1,2].map(|i| 1.0 + (fset[i]-1.0)*face_sets_opacity);
    (fc, 1.0 - msk*mask_opacity)
}
pub fn sculpt_mask_fragment(faceset_color: Float3, mask_color: f32) -> Float4 {
    [faceset_color[0]*mask_color, faceset_color[1]*mask_color,
     faceset_color[2]*mask_color, 1.0]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn mask() {
        let (fc,mc) = sculpt_mask_vertex([0.0,0.5,1.0],1.0,0.5,1.0);
        assert_eq!(fc,[0.0,0.5,1.0]); assert_eq!(mc,0.5);
        assert_eq!(sculpt_mask_fragment(fc,mc),[0.0,0.25,0.5,1.0]);
    }
}

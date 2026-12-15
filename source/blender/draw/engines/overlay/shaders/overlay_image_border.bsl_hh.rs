//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_image_border.bsl.hh` (write-only conversion, commit 7d892b4e).
//! UV editor image tile border quad.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_image_border.bsl.hh";
pub const ORIGINAL_LINES: u32 = 48;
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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4 color", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 tile_scale", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 tile_pos", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "image_border", kind: "PipelineGraphic", stages: "edit_uv::border::vert_main, wire_frag_no_aa, draw::SelectConstant{.selectable = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// attribute vec3 pos (quad -1..1); push color, tile_scale, tile_pos.
// image_pos = pos*0.5+0.5; world = tile_scale*image_pos + tile_pos;
// edge vars = NDC->viewport pixel coords for wire AA fragment.
"#;

pub fn border_world(pos: Float3, tile_scale: Float3, tile_pos: Float3) -> Float3 {
    [0,1,2].map(|i| tile_scale[i] * (pos[i]*0.5+0.5) + tile_pos[i])
}
pub fn edge_pixels(clip: Float4, viewport: Float2) -> Float2 {
    [ (clip[0]/clip[3]*0.5+0.5)*viewport[0], (clip[1]/clip[3]*0.5+0.5)*viewport[1] ]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn border() {
        assert_eq!(border_world([-1.0,-1.0,0.0],[2.0,2.0,1.0],[1.0,1.0,0.0]), [1.0,1.0,0.5]);
        assert_eq!(edge_pixels([0.0,0.0,0.0,1.0],[100.0,50.0]), [50.0,25.0]);
    }
}

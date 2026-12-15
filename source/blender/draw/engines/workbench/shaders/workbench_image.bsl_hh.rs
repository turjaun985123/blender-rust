//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_image.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Workbench texture color: UDIM tile lookup, un-premultiply, alpha cutoff discard.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_image.bsl.hh";
pub const ORIGINAL_LINES: u32 = 75;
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

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: -1, kind: "push_constant", name: "bool is_image_tile", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool image_premult", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float image_transparency_cutoff", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// sampler WB_TEXTURE_SLOT image, WB_TILE_ARRAY_SLOT array, WB_TILE_DATA_SLOT
// 1D array; push is_image_tile, image_premult, transparency_cutoff.
// tile_lookup: 10-wide UDIM grid, layer<0 or out of range -> magenta.
// Un-premultiply when stored premultiplied; discard below cutoff.
"#;

pub const WB_TEXTURE_SLOT: i32 = 3;
pub const WB_TILE_ARRAY_SLOT: i32 = 4;
pub const WB_TILE_DATA_SLOT: i32 = 5;
/// UDIM tile index or None when outside the 10-wide grid / map.
pub fn tile_index(co: Float2, map_width: i32) -> Option<i32> {
    let tx = co[0].floor() as i32;
    let ty = co[1].floor() as i32;
    if tx < 0 || ty < 0 || tx >= 10 { return None; }
    let tile = 10 * ty + tx;
    if tile >= map_width { return None; }
    Some(tile)
}
pub fn tile_coord(co: Float2, tile_info: Float4, layer: f32) -> Float3 {
    let t = [co[0].floor(), co[1].floor()];
    [(co[0]-t[0])*tile_info[2]+tile_info[0],
     (co[1]-t[1])*tile_info[3]+tile_info[1], layer]
}
/// Returns None when fragment is discarded by transparency cutoff.
pub fn image_color(color: Float4, premult: bool, cutoff: f32) -> Option<Float3> {
    let mut c = color;
    if premult && c[3] != 0.0 && c[3] != 1.0 {
        for i in 0..3 { c[i] /= c[3]; }
    }
    if c[3] < cutoff { return None; }
    Some([c[0],c[1],c[2]])
}
pub const MISSING_TILE_COLOR: Float4 = [1.0,0.0,1.0,1.0];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn image() {
        assert_eq!(tile_index([2.5,1.5],100), Some(12));
        assert_eq!(tile_index([10.5,0.0],100), None);
        assert_eq!(image_color([0.5,0.25,0.0,0.5],true,0.1), Some([1.0,0.5,0.0]));
        assert_eq!(image_color([0.0;4],false,0.1), None);
    }
}

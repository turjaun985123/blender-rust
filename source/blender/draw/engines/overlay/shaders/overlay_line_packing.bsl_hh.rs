//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_line_packing.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Pack/unpack overlay line AA data (perpendicular + distance) into float4.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_line_packing.bsl.hh";
pub const ORIGINAL_LINES: u32 = 63;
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

pub const INCLUDES: &[&str] = &["gpu_shader_math_base.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
vec4 pack_line_data(vec2 frag_co, vec2 edge_start, vec2 edge_pos);
vec4 pack_line_data_no_aa();  // blocker: (0,1,0,1)
void unpack_line_data(vec2 data, out vec2 perp, out float dist);
"#;

/// Pack edge direction/distance; dist mapped to [0.1..0.9] leaving the
/// 0.1 boundary for clear/blocked pixels.
pub fn pack_line_data(frag_co: Float2, edge_start: Float2, edge_pos: Float2) -> Float4 {
    let edge = [edge_start[0]-edge_pos[0], edge_start[1]-edge_pos[1]];
    let len = (edge[0]*edge[0] + edge[1]*edge[1]).sqrt();
    if len > 0.0 {
        let e = [edge[0]/len, edge[1]/len];
        let mut perp = [-e[1], e[0]];
        if perp[1] < 0.0 { perp = [-perp[0], -perp[1]]; }
        let sin_theta = perp[0];
        let dist = perp[0]*(frag_co[0]-edge_start[0]) + perp[1]*(frag_co[1]-edge_start[1]);
        return [sin_theta*0.5+0.5, dist*0.4+0.5, 0.0, 1.0];
    }
    [0.0, 0.5, 0.0, 1.0]
}
pub fn pack_line_data_no_aa() -> Float4 { [0.0, 1.0, 0.0, 1.0] }
pub fn unpack_line_data(data: Float2) -> (Float2, f32) {
    let dist = (data[1]-0.5) * 2.5;
    let sin_theta = (data[0]-0.5) * 2.0;
    let cos_theta = (1.0 - sin_theta*sin_theta).max(0.0).sqrt();
    let l = (sin_theta*sin_theta + cos_theta*cos_theta).sqrt();
    ([sin_theta/l, cos_theta/l], dist)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn roundtrip() {
        let p = pack_line_data([1.0,1.0],[0.0,0.0],[1.0,0.0]);
        let (perp, dist) = unpack_line_data([p[0],p[1]]);
        assert!((perp[1]-1.0).abs()<1e-6 && (dist-1.0).abs()<1e-6);
        assert_eq!(pack_line_data([0.0,0.0],[1.0,1.0],[1.0,1.0]), [0.0,0.5,0.0,1.0]);
        assert_eq!(pack_line_data_no_aa(), [0.0,1.0,0.0,1.0]);
    }
}

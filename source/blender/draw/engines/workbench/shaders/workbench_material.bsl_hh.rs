//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_material.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Workbench material buffer decode (color/alpha/roughness/metallic).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_material.bsl.hh";
pub const ORIGINAL_LINES: u32 = 31;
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

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: -3, kind: "storage", name: "const float4 (slot WB_MATERIAL_SLOT)", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// storage(WB_MATERIAL_SLOT=0, read) vec4 materials_data[].
// color = data.r==-1 ? vertex_color : data.rgb;
// w bits: alpha<<16, roughness<<8, metallic, each /255.
"#;

pub const WB_MATERIAL_SLOT: i32 = 0;
pub fn material_data_get(data: Float4, vertex_color: Float3)
    -> (Float3, f32, f32, f32) {
    let color = if data[0] == -1.0 { vertex_color } else { [data[0],data[1],data[2]] };
    let enc = data[3].to_bits();
    let alpha = ((enc >> 16) & 0xFF) as f32 / 255.0;
    let roughness = ((enc >> 8) & 0xFF) as f32 / 255.0;
    let metallic = (enc & 0xFF) as f32 / 255.0;
    (color, alpha, roughness, metallic)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn material() {
        let w = f32::from_bits((255<<16)|(128<<8)|0);
        let (c,a,r,m) = material_data_get([1.0,0.0,0.0,w],[0.0;3]);
        assert_eq!(c,[1.0,0.0,0.0]); assert_eq!(a,1.0);
        assert!((r-128.0/255.0).abs()<1e-6); assert_eq!(m,0.0);
        let (c,_,_,_) = material_data_get([-1.0,0.0,0.0,w],[0.2,0.3,0.4]);
        assert_eq!(c,[0.2,0.3,0.4]);
    }
}

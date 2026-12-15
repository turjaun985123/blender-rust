//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_antialiasing.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_antialiasing.bsl.hh";
pub const ORIGINAL_LINES: u32 = 264;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ShaderStage{Vertex,Fragment,Compute,Geometry,Library,Method}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct Binding{pub kind:&'static str,pub slot:&'static str,pub decl:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct PipelineDef{pub name:&'static str,pub kind:&'static str,pub args:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct PassDef{pub name:&'static str,pub kind:&'static str,pub field:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct StructDef{pub name:&'static str,pub fields:&'static [&'static str]}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct EnumDef{pub name:&'static str,pub variants:&'static [&'static str]}
pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub fn clamp01(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn variant_name(base:&str,clipped:bool,selectable:bool)->String{let mut s=base.to_string();if selectable{s+="_selectable";}if clipped{s+="_clipped";}s}
pub fn pipeline_named(name:&str)->Option<&'static PipelineDef>{PIPELINES.iter().find(|p|p.name==name)}
pub fn state_flag_bit(index:usize)->u64{1u64<<index.min(63)}

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "gpu_shader_fullscreen.bsl.hh", "overlay_common.bsl.hh", "overlay_shader_shared.hh"];
pub const NAMESPACES: &[&str] = &["overlay::antialiasing"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main"), (ShaderStage::Library,"furthest_texel"), (ShaderStage::Library,"center_kernel"), (ShaderStage::Library,"neighbor_kernel")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"sampler",slot:"0",decl:"const sampler2DDepth depth_tx"},
    Binding{kind:"sampler",slot:"1",decl:"const sampler2D color_tx"},
    Binding{kind:"sampler",slot:"2",decl:"const sampler2D line_tx"},
    Binding{kind:"push_constant",slot:"",decl:"const bool do_smooth_lines"},
    Binding{kind:"push_constant",slot:"",decl:"const bool do_background_fetch"},
    Binding{kind:"frag_color",slot:"0",decl:"float4 color"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"pipeline",kind:"PipelineGraphic",args:"vert_main, frag_main"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"Line",fields:&["float2 dir", "float dist", "float dist_raw", "float dist_raw = data.y == 1.0f ? 0.0f : data.y", "Line line = {.dist_raw = dist_raw}", "return line", "return dist_raw != 0.0f && dist_raw != 1.0f", "bool is_ofs_horizontal = offset.x != 0", "dist = 1e10f", "return"]},
    StructDef{name:"TexelData",fields:&["float4 color", "float depth", "Line line"]},
    StructDef{name:"Resources",fields:&["[[push_constant]] const bool do_smooth_lines", "[[push_constant]] const bool do_background_fetch", "int2 texel_actual = texel + offset", "}", "return data"]},
    StructDef{name:"FragOut",fields:&[]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_antialiasing.bsl.hh
// vertex fn vert_main
// fragment fn frag_main
// library fn furthest_texel
// library fn center_kernel
// library fn neighbor_kernel
// pipeline pipeline: vert_main, frag_main
// binding sampler(0) const sampler2DDepth depth_tx
// binding sampler(1) const sampler2D color_tx
// binding sampler(2) const sampler2D line_tx
// binding push_constant() const bool do_smooth_lines
// binding push_constant() const bool do_background_fetch
// binding frag_color(0) float4 color
"#;

#[derive(Clone,Copy,Debug,PartialEq)] pub struct Texel{pub color:Float4,pub depth:f32}
pub fn furthest_texel(center:Texel,neighbors:[Texel;4])->Texel{let mut best=center;let mut bd=0.0f32;for n in neighbors{let d=(n.depth-center.depth).abs();if d>bd{bd=d;best=n;}}best}
pub fn blend_factor(distance:f32,radius:f32)->f32{if radius<=0.0{0.0}else{clamp01(1.0-distance/radius)}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,264);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

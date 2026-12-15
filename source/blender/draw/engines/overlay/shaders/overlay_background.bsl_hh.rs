//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_background.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_background.bsl.hh";
pub const ORIGINAL_LINES: u32 = 192;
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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "gpu_shader_fullscreen.bsl.hh", "gpu_shader_math_constants.bsl.hh", "overlay_common.bsl.hh"];
pub const NAMESPACES: &[&str] = &["overlay::background"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"background_vert"), (ShaderStage::Fragment,"background_frag"), (ShaderStage::Vertex,"clip_bound_vert"), (ShaderStage::Fragment,"clip_bound_frag"), (ShaderStage::Library,"dither")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"frag_color",slot:"0",decl:"float4 color"},
    Binding{kind:"sampler",slot:"0",decl:"sampler2D color_buffer"},
    Binding{kind:"sampler",slot:"1",decl:"sampler2DDepth depth_buffer"},
    Binding{kind:"push_constant",slot:"",decl:"int bg_type"},
    Binding{kind:"push_constant",slot:"",decl:"float4 color_override"},
    Binding{kind:"push_constant",slot:"",decl:"bool vignette_enabled"},
    Binding{kind:"push_constant",slot:"",decl:"float vignette_aperture"},
    Binding{kind:"push_constant",slot:"",decl:"float4 color"},
    Binding{kind:"uniform",slot:"0",decl:"const float4 (&boundbox)[8]"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"overlay_background",kind:"PipelineGraphic",args:"overlay::background::background_vert, overlay::background::background_frag"},
    PipelineDef{name:"overlay_clipbound",kind:"PipelineGraphic",args:"overlay::background::clip_bound_vert, overlay::background::clip_bound_frag"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"FragOut",fields:&[]},
    StructDef{name:"Background",fields:&["[[push_constant]] int bg_type", "[[push_constant]] float4 color_override", "[[push_constant]] bool vignette_enabled", "[[push_constant]] float vignette_aperture"]},
    StructDef{name:"ClipBound",fields:&["[[push_constant]] float4 color"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_background.bsl.hh
// vertex fn background_vert
// fragment fn background_frag
// vertex fn clip_bound_vert
// fragment fn clip_bound_frag
// library fn dither
// pipeline overlay_background: overlay::background::background_vert, overlay::background::background_frag
// pipeline overlay_clipbound: overlay::background::clip_bound_vert, overlay::background::clip_bound_frag
// binding frag_color(0) float4 color
// binding sampler(0) sampler2D color_buffer
// binding sampler(1) sampler2DDepth depth_buffer
// binding push_constant() int bg_type
// binding push_constant() float4 color_override
// binding push_constant() bool vignette_enabled
// binding push_constant() float vignette_aperture
// binding push_constant() float4 color
// binding uniform(0) const float4 (&boundbox)[8]
"#;

pub const BAYER4: [[u32;4];4]=[[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]];
pub fn dither(frag_co:Float2)->f32{let x=(frag_co[0] as i32).rem_euclid(4) as usize;let y=(frag_co[1] as i32).rem_euclid(4) as usize;(((BAYER4[x][y] as f32+0.5)/16.0)-0.5)/255.0}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BackgroundType{Solid,Gradient,Radial,Checker,Mask,SolidChecker}
pub fn resolve_bg(t:BackgroundType,depth:f32)->BackgroundType{if t==BackgroundType::SolidChecker{if depth==1.0{BackgroundType::Solid}else{BackgroundType::Checker}}else{t}}
pub fn checker(frag_co:Float2,size:f32)->bool{let p=[(frag_co[0]/size).floor() as i32,(frag_co[1]/size).floor() as i32];p[0].rem_euclid(2)==p[1].rem_euclid(2)}
pub fn gradient(low:Float3,high:Float3,y:f32)->Float3{let g=1.0/2.2;let mut o=[0.0;3];for i in 0..3{o[i]=mix(low[i].powf(g),high[i].powf(g),y).powf(2.2);}o}
pub fn vignette_alpha(uv:Float2,aperture:f32)->f32{let d=((uv[0]-0.5).powi(2)+(uv[1]-0.5).powi(2)).sqrt();smoothstep(aperture,aperture+0.15,d)}
pub fn clip_bound_z(w:f32)->f32{w-2.4e-7}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,192);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

#[test] fn bg(){assert!(checker([0.0,0.0],10.0));assert!(!checker([10.0,0.0],10.0));assert_eq!(resolve_bg(BackgroundType::SolidChecker,1.0),BackgroundType::Solid);assert_eq!(resolve_bg(BackgroundType::SolidChecker,0.5),BackgroundType::Checker);}
}

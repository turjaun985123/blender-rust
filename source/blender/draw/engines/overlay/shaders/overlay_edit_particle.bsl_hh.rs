//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_edit_particle.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_edit_particle.bsl.hh";
pub const ORIGINAL_LINES: u32 = 102;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh"];
pub const NAMESPACES: &[&str] = &["overlay", "overlay::edit_particle"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float selection"},
    Binding{kind:"push_constant",slot:"",decl:"bool use_weight"},
    Binding{kind:"push_constant",slot:"",decl:"bool skip_unselected"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"edit_particle_legacy_point",kind:"PipelineGraphic",args:"edit_particle::vert_main, point_frag, edit_particle::Resources{.is_point = true}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"edit_particle_legacy_point_clipped",kind:"PipelineGraphic",args:"edit_particle::vert_main, point_frag, edit_particle::Resources{.is_point = true}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"edit_particle_legacy_strand",kind:"PipelineGraphic",args:"edit_particle::vert_main, wire_frag_smooth, edit_particle::Resources{.is_point = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"edit_particle_legacy_strand_clipped",kind:"PipelineGraphic",args:"edit_particle::vert_main, wire_frag_smooth, edit_particle::Resources{.is_point = false}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"VertIn",fields:&[]},
    StructDef{name:"Resources",fields:&["[[compilation_constant]] bool is_point", "[[push_constant]] bool use_weight", "[[push_constant]] bool skip_unselected"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_edit_particle.bsl.hh
// vertex fn vert_main
// pipeline edit_particle_legacy_point: edit_particle::vert_main, point_frag, edit_particle::Resources{.is_point = true}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline edit_particle_legacy_point_clipped: edit_particle::vert_main, point_frag, edit_particle::Resources{.is_point = true}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline edit_particle_legacy_strand: edit_particle::vert_main, wire_frag_smooth, edit_particle::Resources{.is_point = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline edit_particle_legacy_strand_clipped: edit_particle::vert_main, wire_frag_smooth, edit_particle::Resources{.is_point = false}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// binding attribute(0) float3 pos
// binding attribute(1) float selection
// binding push_constant() bool use_weight
// binding push_constant() bool skip_unselected
"#;

pub fn particle_color(selected:bool,sel:Float4,base:Float4)->Float4{if selected{sel}else{base}}
pub fn strand_alpha(is_point:bool)->f32{if is_point{1.0}else{0.8}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,102);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

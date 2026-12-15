//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_edit_lattice.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_edit_lattice.bsl.hh";
pub const ORIGINAL_LINES: u32 = 130;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_shader_shared.hh", "draw_view.bsl.hh", "gpu_shader_utildefines.bsl.hh", "overlay_common.bsl.hh", "overlay_shader_shared.hh"];
pub const NAMESPACES: &[&str] = &["overlay::edit_lattice"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"wire_vert"), (ShaderStage::Vertex,"point_vert")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"uint data"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float weight"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"point",kind:"PipelineGraphic",args:"point_vert, point_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"point_clipped",kind:"PipelineGraphic",args:"point_vert, point_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"wire",kind:"PipelineGraphic",args:"wire_vert, wire_frag_smooth, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"wire_clipped",kind:"PipelineGraphic",args:"wire_vert, wire_frag_smooth, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"Resources",fields:&["[[resource_table]] Uniform uni", "[[resource_table]] Clipping clip", "[[resource_table]] draw::View views", "[[resource_table]] draw::Model models", "[[resource_table]] draw::Resource resources", "const UniformData &theme = uni.uniform_buf", "return theme.colors.vert_select", "return theme.colors.edit_mesh_active", "return theme.colors.vert"]},
    StructDef{name:"VertEditData",fields:&[]},
    StructDef{name:"VertWeight",fields:&[]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_edit_lattice.bsl.hh
// vertex fn wire_vert
// vertex fn point_vert
// pipeline point: point_vert, point_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline point_clipped: point_vert, point_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline wire: wire_vert, wire_frag_smooth, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline wire_clipped: wire_vert, wire_frag_smooth, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// binding attribute(0) float3 pos
// binding attribute(1) uint data
// binding attribute(0) float3 pos
// binding attribute(1) float weight
"#;

pub fn weight_color(weight:f32,low:Float4,high:Float4)->Float4{mix4(low,high,clamp01(weight))}
pub fn lattice_point_visible(selected:bool,show_all:bool)->bool{selected||show_all}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,130);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

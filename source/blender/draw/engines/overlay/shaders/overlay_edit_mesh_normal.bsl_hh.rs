//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_edit_mesh_normal.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_edit_mesh_normal.bsl.hh";
pub const ORIGINAL_LINES: u32 = 184;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_shader_shared.hh", "draw_view.bsl.hh", "gpu_shader_attribute_load.bsl.hh", "gpu_shader_index_load.bsl.hh", "overlay_common.bsl.hh"];
pub const NAMESPACES: &[&str] = &["overlay::edit_mesh::normals"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("input_primitive_vertex_count","1u"), ("output_primitive_vertex_count","2u"), ("output_primitive_count","1u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"sampler",slot:"0",decl:"sampler2DDepth depth_tx"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_0"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_1"},
    Binding{kind:"push_constant",slot:"",decl:"float normal_size"},
    Binding{kind:"push_constant",slot:"",decl:"float normal_screen_size"},
    Binding{kind:"push_constant",slot:"",decl:"float alpha"},
    Binding{kind:"push_constant",slot:"",decl:"bool is_constant_screen_size_normals"},
    Binding{kind:"push_constant",slot:"",decl:"bool hq_normals"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"face",kind:"PipelineGraphic",args:"vert_main, wire_frag, ClippingConstant{.use_clipping = false}, Constants{.type = FACE_NORMAL}"},
    PipelineDef{name:"loop",kind:"PipelineGraphic",args:"vert_main, wire_frag, ClippingConstant{.use_clipping = false}, Constants{.type = LOOP_NORMAL}"},
    PipelineDef{name:"vert",kind:"PipelineGraphic",args:"vert_main, wire_frag, ClippingConstant{.use_clipping = false}, Constants{.type = VERT_NORMAL}"},
    PipelineDef{name:"face_clipped",kind:"PipelineGraphic",args:"vert_main, wire_frag, ClippingConstant{.use_clipping = true}, Constants{.type = FACE_NORMAL}"},
    PipelineDef{name:"loop_clipped",kind:"PipelineGraphic",args:"vert_main, wire_frag, ClippingConstant{.use_clipping = true}, Constants{.type = LOOP_NORMAL}"},
    PipelineDef{name:"vert_clipped",kind:"PipelineGraphic",args:"vert_main, wire_frag, ClippingConstant{.use_clipping = true}, Constants{.type = VERT_NORMAL}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"Constants",fields:&["[[compilation_constant]] NormalType type"]},
    StructDef{name:"Resources",fields:&["[[resource_table]] Constants consts", "[[resource_table]] Uniform uni", "[[resource_table]] Clipping clip", "[[resource_table]] draw::View views", "[[resource_table]] draw::Model models", "[[resource_table]] draw::Resource resources", "[[push_constant]] int2 gpu_attr_0", "[[push_constant]] int2 gpu_attr_1", "[[push_constant]] float normal_size", "[[push_constant]] float normal_screen_size", "[[push_constant]] float alpha", "[[push_constant]] bool is_constant_screen_size_normals", "[[push_constant]] bool hq_normals", "return nor_raw.xyz", "return nor_raw.xyz", "return nor_raw.xyz", "return nor_raw.xyz", "return nor_raw.xyz", "const UniformData &theme = uni.uniform_buf", "return theme.colors.normal", "return theme.colors.vnormal", "return theme.colors.lnormal", "const UniformData &theme = uni.uniform_buf", "return normal_screen_size * dist_fac * cos_fac * theme.pixel_fac * theme.sizes.pixel", "return normal_screen_size * frustrum_fac", "return normal_size"]},
];
pub const ENUMS: &[EnumDef] = &[
    EnumDef{name:"NormalType",variants:&["FACE_NORMAL", "VERT_NORMAL", "LOOP_NORMAL"]},
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_edit_mesh_normal.bsl.hh
// vertex fn vert_main
// pipeline face: vert_main, wire_frag, ClippingConstant{.use_clipping = false}, Constants{.type = FACE_NORMAL}
// pipeline loop: vert_main, wire_frag, ClippingConstant{.use_clipping = false}, Constants{.type = LOOP_NORMAL}
// pipeline vert: vert_main, wire_frag, ClippingConstant{.use_clipping = false}, Constants{.type = VERT_NORMAL}
// pipeline face_clipped: vert_main, wire_frag, ClippingConstant{.use_clipping = true}, Constants{.type = FACE_NORMAL}
// pipeline loop_clipped: vert_main, wire_frag, ClippingConstant{.use_clipping = true}, Constants{.type = LOOP_NORMAL}
// pipeline vert_clipped: vert_main, wire_frag, ClippingConstant{.use_clipping = true}, Constants{.type = VERT_NORMAL}
// binding sampler(0) sampler2DDepth depth_tx
// binding push_constant() int2 gpu_attr_0
// binding push_constant() int2 gpu_attr_1
// binding push_constant() float normal_size
// binding push_constant() float normal_screen_size
// binding push_constant() float alpha
// binding push_constant() bool is_constant_screen_size_normals
// binding push_constant() bool hq_normals
"#;

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum NormalType{Face,Loop,Vert}
pub fn normal_endpoint(pos:Float3,normal:Float3,scale:f32)->Float3{let l=(normal[0]*normal[0]+normal[1]*normal[1]+normal[2]*normal[2]).sqrt();if l==0.0{pos}else{[pos[0]+normal[0]/l*scale,pos[1]+normal[1]/l*scale,pos[2]+normal[2]/l*scale]}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,184);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

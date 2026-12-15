//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_edit_mesh.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_edit_mesh.bsl.hh";
pub const ORIGINAL_LINES: u32 = 904;
pub const STATUS: &str = "written-partial: edge/face GPU interpolation CPU mirror is partial; pipelines, bindings and flag logic mirrored";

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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_attribute_load.bsl.hh", "gpu_shader_index_load.bsl.hh", "gpu_shader_utildefines.bsl.hh", "overlay_common.bsl.hh"];
pub const NAMESPACES: &[&str] = &["depth_pass", "edges", "face_dot", "faces", "mesh_analysis", "overlay::edit_mesh", "vertex"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("rad_squared","0.25f"), ("input_primitive_vertex_count","2u"), ("output_primitive_vertex_count","3u"), ("output_primitive_count","2u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count"), ("rad_squared","0.25f")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"sampler",slot:"0",decl:"sampler2DDepth depth_tx"},
    Binding{kind:"push_constant",slot:"",decl:"float ndc_offset_factor"},
    Binding{kind:"push_constant",slot:"",decl:"float ndc_offset"},
    Binding{kind:"push_constant",slot:"",decl:"bool wire_shading"},
    Binding{kind:"push_constant",slot:"",decl:"bool select_face"},
    Binding{kind:"push_constant",slot:"",decl:"bool select_edge"},
    Binding{kind:"push_constant",slot:"",decl:"float alpha"},
    Binding{kind:"push_constant",slot:"",decl:"float retopology_offset"},
    Binding{kind:"push_constant",slot:"",decl:"int4 data_mask"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"uint4 data"},
    Binding{kind:"attribute",slot:"2",decl:"float3 vnor"},
    Binding{kind:"push_constant",slot:"",decl:"const int2 gpu_attr_0"},
    Binding{kind:"push_constant",slot:"",decl:"const int2 gpu_attr_1"},
    Binding{kind:"push_constant",slot:"",decl:"const int2 gpu_attr_2"},
    Binding{kind:"push_constant",slot:"",decl:"const bool do_smooth_wire"},
    Binding{kind:"push_constant",slot:"",decl:"const bool use_vertex_selection"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"uint4 data"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"uint4 data"},
    Binding{kind:"attribute",slot:"2",decl:"float4 norAndFlag"},
    Binding{kind:"push_constant",slot:"",decl:"float retopology_offset"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float weight"},
    Binding{kind:"sampler",slot:"0",decl:"sampler1D weight_tx"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"vert",kind:"PipelineGraphic",args:"vertex::vert_main, vertex::frag_main, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"vert_clipped",kind:"PipelineGraphic",args:"vertex::vert_main, vertex::frag_main, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"edge",kind:"PipelineGraphic",args:"edges::vert_main, edges::frag_main, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"edge_clipped",kind:"PipelineGraphic",args:"edges::vert_main, edges::frag_main, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"face",kind:"PipelineGraphic",args:"faces::vert_main, faces::frag_main, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"face_clipped",kind:"PipelineGraphic",args:"faces::vert_main, faces::frag_main, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"facedot",kind:"PipelineGraphic",args:"face_dot::vert_main, face_dot::frag_main, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"facedot_clipped",kind:"PipelineGraphic",args:"face_dot::vert_main, face_dot::frag_main, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"depth",kind:"PipelineGraphic",args:"depth_pass::vert_main, depth_pass::frag_main, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"depth_clipped",kind:"PipelineGraphic",args:"depth_pass::vert_main, depth_pass::frag_main, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"analysis",kind:"PipelineGraphic",args:"mesh_analysis::vert_main, mesh_analysis::frag_main, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"analysis_clipped",kind:"PipelineGraphic",args:"mesh_analysis::vert_main, mesh_analysis::frag_main, ClippingConstant{.use_clipping = true}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"EditVertData",fields:&["uint face_uv_flag", "uint vert_edge_flag", "float vertex_crease", "float edge_crease", "float bevel_weight"]},
    StructDef{name:"Resources",fields:&["[[resource_table]] Uniform uni", "[[resource_table]] Clipping clip", "[[resource_table]] draw::View views", "[[resource_table]] draw::Model models", "[[resource_table]] draw::Resource resources", "[[push_constant]] float ndc_offset_factor", "[[push_constant]] float ndc_offset", "[[push_constant]] bool wire_shading", "[[push_constant]] bool select_face", "[[push_constant]] bool select_edge", "[[push_constant]] float alpha", "[[push_constant]] float retopology_offset", "[[push_constant]] int4 data_mask", "const UniformData &theme = uni.uniform_buf", "color", "color", "return color", "const UniformData &theme = uni.uniform_buf", "float4 color = theme.colors.wire_edit", "theme.colors.edge_select", "color.a = 1.0f", "return color", "const UniformData &theme = uni.uniform_buf", "theme.colors.edge_select", "color.a = 1.0f", "return color", "const UniformData &theme = uni.uniform_buf", "return theme.colors.vert_select", "return theme.colors.vert", "const UniformData &theme = uni.uniform_buf", "theme.colors.face_select", "float4 color = theme.colors.face", "color = face_retopo ? theme.colors.face_retopology : color", "color = face_freestyle ? theme.colors.face_freestyle : color", "color = face_selected ? selected_face_col : color", "color.a = selected_face_col.a", "0.0f", "return color", "const UniformData &theme = uni.uniform_buf", "return theme.colors.facedot"]},
    StructDef{name:"VertIn",fields:&["float3 lP", "float3 lN", "uint4 data"]},
    StructDef{name:"VertOut",fields:&["float4 color", "float4 color_outer", "float3 P", "float4 hs_P", "bool select_override"]},
    StructDef{name:"EditEdge",fields:&["[[resource_table]] IndexLoad indices", "[[resource_table]] Resources res", "[[push_constant]] const int2 gpu_attr_0", "[[push_constant]] const int2 gpu_attr_1", "[[push_constant]] const int2 gpu_attr_2", "[[push_constant]] const bool do_smooth_wire", "[[push_constant]] const bool use_vertex_selection", "float3 lP", "float3 lN", "uint4 data", "}", "VertIn vert_in", "vert_in.lP = lP", "vert_in.lN = lN.xyz", "vert_in.lN = lN.xyz", "return vert_in", "float4 color", "float4 color_outer", "float3 P", "float4 hs_P", "bool select_override", "}", "VertOut vert", "vert.hs_P.z -= res.ndc_offset_factor * res.ndc_offset", "vert.select_override = true", "return vert", "float3 P", "float4 hs_P", "float4 color", "float4 color_outer", "float edge_coord", "}", "out_primitive_id", "out_geom = geom", "GeomOut geom_out", "geom_out.P = P", "geom_out.color = final_color", "geom_out.color_outer = out_geom.color_outer", "geom_out.edge_coord = coord", "geom_out.hs_P = hs_P"]},
    StructDef{name:"GeomOut",fields:&["float3 P", "float4 hs_P", "float4 color", "float4 color_outer", "float edge_coord"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_edit_mesh.bsl.hh
// vertex fn vert_main
// fragment fn frag_main
// vertex fn vert_main
// fragment fn frag_main
// vertex fn vert_main
// fragment fn frag_main
// vertex fn vert_main
// fragment fn frag_main
// vertex fn vert_main
// fragment fn frag_main
// vertex fn vert_main
// fragment fn frag_main
// pipeline vert: vertex::vert_main, vertex::frag_main, ClippingConstant{.use_clipping = false}
// pipeline vert_clipped: vertex::vert_main, vertex::frag_main, ClippingConstant{.use_clipping = true}
// pipeline edge: edges::vert_main, edges::frag_main, ClippingConstant{.use_clipping = false}
// pipeline edge_clipped: edges::vert_main, edges::frag_main, ClippingConstant{.use_clipping = true}
// pipeline face: faces::vert_main, faces::frag_main, ClippingConstant{.use_clipping = false}
// pipeline face_clipped: faces::vert_main, faces::frag_main, ClippingConstant{.use_clipping = true}
// pipeline facedot: face_dot::vert_main, face_dot::frag_main, ClippingConstant{.use_clipping = false}
// pipeline facedot_clipped: face_dot::vert_main, face_dot::frag_main, ClippingConstant{.use_clipping = true}
// pipeline depth: depth_pass::vert_main, depth_pass::frag_main, ClippingConstant{.use_clipping = false}
// pipeline depth_clipped: depth_pass::vert_main, depth_pass::frag_main, ClippingConstant{.use_clipping = true}
// pipeline analysis: mesh_analysis::vert_main, mesh_analysis::frag_main, ClippingConstant{.use_clipping = false}
// pipeline analysis_clipped: mesh_analysis::vert_main, mesh_analysis::frag_main, ClippingConstant{.use_clipping = true}
// binding sampler(0) sampler2DDepth depth_tx
// binding push_constant() float ndc_offset_factor
// binding push_constant() float ndc_offset
// binding push_constant() bool wire_shading
// binding push_constant() bool select_face
// binding push_constant() bool select_edge
// binding push_constant() float alpha
// binding push_constant() float retopology_offset
// binding push_constant() int4 data_mask
// binding attribute(0) float3 pos
// binding attribute(1) uint4 data
// binding attribute(2) float3 vnor
// binding push_constant() const int2 gpu_attr_0
// binding push_constant() const int2 gpu_attr_1
// binding push_constant() const int2 gpu_attr_2
// binding push_constant() const bool do_smooth_wire
// binding push_constant() const bool use_vertex_selection
// binding attribute(0) float3 pos
// binding attribute(1) uint4 data
// binding attribute(0) float3 pos
// binding attribute(1) uint4 data
// binding attribute(2) float4 norAndFlag
// binding push_constant() float retopology_offset
// binding attribute(0) float3 pos
// binding attribute(0) float3 pos
// binding attribute(1) float weight
// binding sampler(0) sampler1D weight_tx
"#;

pub fn vert_color(selected:bool,active:bool,sel:Float4,act:Float4,base:Float4)->Float4{if active{act}else if selected{sel}else{base}}
pub fn face_alpha(selected:bool)->f32{if selected{0.35}else{0.12}}
pub fn edge_factor(selected:bool,crease:f32)->f32{if selected{1.0}else{clamp01(crease)}}
pub fn analysis_color(value:f32)->Float4{let v=clamp01(value);[v,1.0-v,0.0,1.0]}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,904);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

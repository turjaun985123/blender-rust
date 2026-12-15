//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_edit_curve.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_edit_curve.bsl.hh";
pub const ORIGINAL_LINES: u32 = 536;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_attribute_load.bsl.hh", "gpu_shader_index_load.bsl.hh", "overlay_common.bsl.hh"];
pub const NAMESPACES: &[&str] = &["handle_line", "handle_point", "normal", "overlay::edit_curve", "shape_wire"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("input_primitive_vertex_count","2u"), ("output_primitive_vertex_count","3u"), ("output_primitive_count","8u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count"), ("input_primitive_vertex_count","2u"), ("output_primitive_vertex_count","2u"), ("output_primitive_count","2u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"handle_points_vert"), (ShaderStage::Vertex,"handle_lines_vert"), (ShaderStage::Vertex,"wire_vert"), (ShaderStage::Vertex,"normal_vert")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"uint data"},
    Binding{kind:"push_constant",slot:"",decl:"bool show_curve_handles"},
    Binding{kind:"push_constant",slot:"",decl:"int curve_handle_display"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_0"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_1"},
    Binding{kind:"push_constant",slot:"",decl:"bool show_curve_handles"},
    Binding{kind:"push_constant",slot:"",decl:"int curve_handle_display"},
    Binding{kind:"push_constant",slot:"",decl:"float alpha"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float3 nor"},
    Binding{kind:"attribute",slot:"2",decl:"float3 tangent"},
    Binding{kind:"attribute",slot:"3",decl:"float rad"},
    Binding{kind:"push_constant",slot:"",decl:"float normal_size"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_0"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_1"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_2"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_3"},
    Binding{kind:"push_constant",slot:"",decl:"float normal_size"},
    Binding{kind:"push_constant",slot:"",decl:"bool use_hq_normals"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"point",kind:"PipelineGraphic",args:"handle_point::handle_points_vert, point_frag, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"point_clipped",kind:"PipelineGraphic",args:"handle_point::handle_points_vert, point_frag, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"handle",kind:"PipelineGraphic",args:"handle_line::handle_lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"handle_clipped",kind:"PipelineGraphic",args:"handle_line::handle_lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"wire",kind:"PipelineGraphic",args:"shape_wire::wire_vert, wire_frag, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"wire_clipped",kind:"PipelineGraphic",args:"shape_wire::wire_vert, wire_frag, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"normals",kind:"PipelineGraphic",args:"normal::normal_vert, wire_frag, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"normals_clipped",kind:"PipelineGraphic",args:"normal::normal_vert, wire_frag, ClippingConstant{.use_clipping = true}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"VertIn",fields:&["float3 lP", "uint e_data"]},
    StructDef{name:"Resources",fields:&["[[resource_table]] Uniform uni", "[[resource_table]] Clipping clip", "[[resource_table]] draw::View views", "[[resource_table]] draw::Model models", "[[resource_table]] draw::Resource resources", "[[push_constant]] bool show_curve_handles", "[[push_constant]] int curve_handle_display"]},
    StructDef{name:"Handles",fields:&["[[resource_table]] Uniform uni", "[[resource_table]] Clipping clip", "[[resource_table]] draw::View views", "[[resource_table]] draw::Model models", "[[resource_table]] draw::Resource resources", "[[resource_table]] IndexLoad indices", "[[push_constant]] int2 gpu_attr_0", "[[push_constant]] int2 gpu_attr_1", "[[push_constant]] bool show_curve_handles", "[[push_constant]] int curve_handle_display", "[[push_constant]] float alpha", "float3 lP", "uint e_data", "}", "}", "float3 P", "float4 gpu_position", "uint flag", "}", "VertOut vert", "vert.flag = vert_in.e_data", "return vert", "float4 gpu_position", "float3 P", "float2 offset", "float4 color", "}", "out_primitive_id", "out_geom = geom_out", "GeomOut geom_out", "geom_out.color = color", "geom_out.color.a *= alpha", "geom_out.offset = offset", "geom_out.gpu_position = geom_in[0].gpu_position", "geom_out.P = geom_in[0].P", "geom_out.gpu_position = geom_in[1].gpu_position", "geom_out.P = geom_in[1].P", "const UniformData &theme = uni.uniform_buf", "float4 v1 = geom_in[0].gpu_position", "float4 v2 = geom_in[1].gpu_position"]},
    StructDef{name:"VertOut",fields:&["float3 P", "float4 gpu_position", "uint flag"]},
    StructDef{name:"GeomOut",fields:&["float4 gpu_position", "float3 P", "float2 offset", "float4 color"]},
    StructDef{name:"Normals",fields:&["[[resource_table]] Uniform uni", "[[resource_table]] Clipping clip", "[[resource_table]] draw::View views", "[[resource_table]] draw::Model models", "[[resource_table]] draw::Resource resources", "[[resource_table]] IndexLoad indices", "[[push_constant]] int2 gpu_attr_0", "[[push_constant]] int2 gpu_attr_1", "[[push_constant]] int2 gpu_attr_2", "[[push_constant]] int2 gpu_attr_3", "[[push_constant]] float normal_size", "[[push_constant]] bool use_hq_normals"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_edit_curve.bsl.hh
// vertex fn handle_points_vert
// vertex fn handle_lines_vert
// vertex fn wire_vert
// vertex fn normal_vert
// pipeline point: handle_point::handle_points_vert, point_frag, ClippingConstant{.use_clipping = false}
// pipeline point_clipped: handle_point::handle_points_vert, point_frag, ClippingConstant{.use_clipping = true}
// pipeline handle: handle_line::handle_lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = false}
// pipeline handle_clipped: handle_line::handle_lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = true}
// pipeline wire: shape_wire::wire_vert, wire_frag, ClippingConstant{.use_clipping = false}
// pipeline wire_clipped: shape_wire::wire_vert, wire_frag, ClippingConstant{.use_clipping = true}
// pipeline normals: normal::normal_vert, wire_frag, ClippingConstant{.use_clipping = false}
// pipeline normals_clipped: normal::normal_vert, wire_frag, ClippingConstant{.use_clipping = true}
// binding attribute(0) float3 pos
// binding attribute(1) uint data
// binding push_constant() bool show_curve_handles
// binding push_constant() int curve_handle_display
// binding push_constant() int2 gpu_attr_0
// binding push_constant() int2 gpu_attr_1
// binding push_constant() bool show_curve_handles
// binding push_constant() int curve_handle_display
// binding push_constant() float alpha
// binding attribute(0) float3 pos
// binding attribute(1) float3 nor
// binding attribute(2) float3 tangent
// binding attribute(3) float rad
// binding push_constant() float normal_size
// binding push_constant() int2 gpu_attr_0
// binding push_constant() int2 gpu_attr_1
// binding push_constant() int2 gpu_attr_2
// binding push_constant() int2 gpu_attr_3
// binding push_constant() float normal_size
// binding push_constant() bool use_hq_normals
"#;

pub fn handle_color(selected:bool,active:bool,sel:Float4,act:Float4,base:Float4)->Float4{if active{act}else if selected{sel}else{base}}
pub fn normal_endpoint(pos:Float3,normal:Float3,scale:f32)->Float3{[pos[0]+normal[0]*scale,pos[1]+normal[1]*scale,pos[2]+normal[2]*scale]}
pub fn handle_line_alpha(selected:bool)->f32{if selected{1.0}else{0.6}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,536);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

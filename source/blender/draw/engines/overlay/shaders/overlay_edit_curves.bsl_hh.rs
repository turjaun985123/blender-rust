//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_edit_curves.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_edit_curves.bsl.hh";
pub const ORIGINAL_LINES: u32 = 515;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_attribute_load.bsl.hh", "gpu_shader_index_load.bsl.hh", "gpu_shader_math_constants.bsl.hh", "overlay_common.bsl.hh"];
pub const NAMESPACES: &[&str] = &["handle_lines", "handle_points", "lines", "overlay::edit_curves"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("M_TAN_PI_BY_8","0.41421356237309503f"), ("M_TAN_3_PI_BY_8","2.4142135623730951f"), ("input_primitive_vertex_count","2u"), ("output_primitive_vertex_count","3u"), ("output_primitive_count","8u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count"), ("M_TAN_PI_BY_8","tan(M_PI / 8)` constants. */")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"handle_lines_vert"), (ShaderStage::Vertex,"points_vert"), (ShaderStage::Vertex,"lines_vert")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_0"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_1"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_2"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_3"},
    Binding{kind:"push_constant",slot:"",decl:"int curve_handle_display"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float rad"},
    Binding{kind:"attribute",slot:"2",decl:"uint data"},
    Binding{kind:"attribute",slot:"3",decl:"float selection"},
    Binding{kind:"attribute",slot:"4",decl:"uint vflag"},
    Binding{kind:"push_constant",slot:"",decl:"bool do_stroke_endpoints"},
    Binding{kind:"push_constant",slot:"",decl:"bool use_weight"},
    Binding{kind:"push_constant",slot:"",decl:"bool use_grease_pencil"},
    Binding{kind:"push_constant",slot:"",decl:"int curve_handle_display"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float selection"},
    Binding{kind:"push_constant",slot:"",decl:"bool use_weight"},
    Binding{kind:"push_constant",slot:"",decl:"bool use_grease_pencil"},
    Binding{kind:"push_constant",slot:"",decl:"bool skip_unselected"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"handle",kind:"PipelineGraphic",args:"handle_lines::handle_lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"handle_clipped",kind:"PipelineGraphic",args:"handle_lines::handle_lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"point",kind:"PipelineGraphic",args:"handle_points::points_vert, point_frag, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"point_clipped",kind:"PipelineGraphic",args:"handle_points::points_vert, point_frag, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"line",kind:"PipelineGraphic",args:"lines::lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"line_clipped",kind:"PipelineGraphic",args:"lines::lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = true}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"Handles",fields:&["[[resource_table]] Uniform uni", "[[resource_table]] Clipping clip", "[[resource_table]] draw::View views", "[[resource_table]] draw::Model models", "[[resource_table]] draw::Resource resources", "[[resource_table]] IndexLoad indices", "[[push_constant]] int2 gpu_attr_0", "[[push_constant]] int2 gpu_attr_1", "[[push_constant]] int2 gpu_attr_2", "[[push_constant]] int2 gpu_attr_3", "[[push_constant]] int curve_handle_display", "float3 lP", "float radius", "uint e_data", "float sel", "}", "}", "float3 P", "float4 gpu_position", "uint flag", "float sel", "}", "VertOut vert", "vert.flag = vert_in.e_data", "vert.sel = vert_in.sel", "return vert", "float4 gpu_position", "float3 P", "float2 offset", "float4 color", "}", "out_primitive_id", "out_geom = geom_out", "GeomOut geom_out", "geom_out.color = color", "geom_out.offset = offset", "geom_out.gpu_position = geom_in[0].gpu_position", "geom_out.P = geom_in[0].P", "geom_out.gpu_position = geom_in[1].gpu_position", "geom_out.P = geom_in[1].P"]},
    StructDef{name:"VertIn",fields:&["float3 lP", "float radius", "uint e_data", "float sel"]},
    StructDef{name:"VertOut",fields:&["float3 P", "float4 gpu_position", "uint flag", "float sel"]},
    StructDef{name:"GeomOut",fields:&["float4 gpu_position", "float3 P", "float2 offset", "float4 color"]},
    StructDef{name:"Resources",fields:&["[[push_constant]] bool do_stroke_endpoints", "[[push_constant]] bool use_weight", "[[push_constant]] bool use_grease_pencil", "[[push_constant]] int curve_handle_display"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_edit_curves.bsl.hh
// vertex fn handle_lines_vert
// vertex fn points_vert
// vertex fn lines_vert
// pipeline handle: handle_lines::handle_lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = false}
// pipeline handle_clipped: handle_lines::handle_lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = true}
// pipeline point: handle_points::points_vert, point_frag, ClippingConstant{.use_clipping = false}
// pipeline point_clipped: handle_points::points_vert, point_frag, ClippingConstant{.use_clipping = true}
// pipeline line: lines::lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = false}
// pipeline line_clipped: lines::lines_vert, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = true}
// binding push_constant() int2 gpu_attr_0
// binding push_constant() int2 gpu_attr_1
// binding push_constant() int2 gpu_attr_2
// binding push_constant() int2 gpu_attr_3
// binding push_constant() int curve_handle_display
// binding attribute(0) float3 pos
// binding attribute(1) float rad
// binding attribute(2) uint data
// binding attribute(3) float selection
// binding attribute(4) uint vflag
// binding push_constant() bool do_stroke_endpoints
// binding push_constant() bool use_weight
// binding push_constant() bool use_grease_pencil
// binding push_constant() int curve_handle_display
// binding attribute(0) float3 pos
// binding attribute(1) float selection
// binding push_constant() bool use_weight
// binding push_constant() bool use_grease_pencil
// binding push_constant() bool skip_unselected
"#;

pub fn point_size(selected:bool,base:f32)->f32{if selected{base*1.25}else{base}}
pub fn line_color(selected:bool,sel:Float4,base:Float4)->Float4{if selected{sel}else{base}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,515);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

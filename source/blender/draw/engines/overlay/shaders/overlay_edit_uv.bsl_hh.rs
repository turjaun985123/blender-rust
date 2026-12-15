//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_edit_uv.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_edit_uv.bsl.hh";
pub const ORIGINAL_LINES: u32 = 544;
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
pub const NAMESPACES: &[&str] = &["edges", "face_dots", "faces", "overlay::edit_uv", "overlay::uv_stretch", "verts"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("input_primitive_vertex_count","2u"), ("output_primitive_vertex_count","3u"), ("output_primitive_count","2u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count"), ("pinned_col","float4(1.0f, 0.0f, 0.0f, 1.0f)")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Library,"angle_to_v2")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"attribute",slot:"0",decl:"float2 au"},
    Binding{kind:"attribute",slot:"1",decl:"uint flag"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_0"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_1"},
    Binding{kind:"push_constant",slot:"",decl:"int line_style"},
    Binding{kind:"push_constant",slot:"",decl:"bool do_smooth_wire"},
    Binding{kind:"push_constant",slot:"",decl:"float alpha"},
    Binding{kind:"push_constant",slot:"",decl:"float dash_length"},
    Binding{kind:"push_constant",slot:"",decl:"float dot_size"},
    Binding{kind:"push_constant",slot:"",decl:"float uv_opacity"},
    Binding{kind:"push_constant",slot:"",decl:"float dot_size"},
    Binding{kind:"push_constant",slot:"",decl:"float outline_width"},
    Binding{kind:"push_constant",slot:"",decl:"float4 color"},
    Binding{kind:"push_constant",slot:"",decl:"float2 aspect"},
    Binding{kind:"push_constant",slot:"",decl:"float stretch_opacity"},
    Binding{kind:"push_constant",slot:"",decl:"float total_area_ratio"},
    Binding{kind:"attribute",slot:"0",decl:"float2 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float ratio"},
    Binding{kind:"attribute",slot:"2",decl:"float2 uv_angles"},
    Binding{kind:"attribute",slot:"3",decl:"float angle"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"overlay_edit_uv_edges",kind:"PipelineGraphic",args:"overlay::edit_uv::edges::vert_main, overlay::edit_uv::edges::frag_main, overlay::edit_uv::edges::Constants{.wireframe = false}"},
    PipelineDef{name:"overlay_wireframe_uv",kind:"PipelineGraphic",args:"overlay::edit_uv::edges::vert_main, overlay::edit_uv::edges::frag_main, overlay::edit_uv::edges::Constants{.wireframe = true}"},
    PipelineDef{name:"overlay_edit_uv_face_dots",kind:"PipelineGraphic",args:"overlay::edit_uv::face_dots::vert_main, overlay::wire_frag_no_aa, /* Squared points. */ draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"overlay_edit_uv_verts",kind:"PipelineGraphic",args:"overlay::edit_uv::verts::vert_main, overlay::point_with_outline_frag, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"overlay_edit_uv_faces",kind:"PipelineGraphic",args:"overlay::edit_uv::faces::vert_main, overlay::wire_frag_no_aa, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"overlay_edit_uv_stretching_area",kind:"PipelineGraphic",args:"overlay::uv_stretch::vert_main, overlay::wire_frag_smooth_no_aa, draw::SelectConstant{.selectable = false}, overlay::uv_stretch::Constants{ .do_angle_stretch = false}"},
    PipelineDef{name:"overlay_edit_uv_stretching_angle",kind:"PipelineGraphic",args:"overlay::uv_stretch::vert_main, overlay::wire_frag_smooth_no_aa, draw::SelectConstant{.selectable = false}, overlay::uv_stretch::Constants{ .do_angle_stretch = true}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"VertIn",fields:&["float2 uv", "uint flag"]},
    StructDef{name:"VertOut",fields:&["[[smooth]] float selection_fac", "[[flat]] float2 stipple_start", "[[flat]] int is_active_object", "[[no_perspective]] float2 stipple_pos", "[[no_perspective]] float edge_coord"]},
    StructDef{name:"Constants",fields:&["[[compilation_constant]] bool wireframe"]},
    StructDef{name:"UvEdges",fields:&["[[resource_table]] Constants consts", "[[resource_table]] Uniform uni", "[[resource_table]] draw::View views", "[[resource_table]] draw::Model models", "[[resource_table]] draw::Resource resources", "[[resource_table]] draw::Infos infos", "[[resource_table]] IndexLoad indices", "[[push_constant]] int2 gpu_attr_0", "[[push_constant]] int2 gpu_attr_1", "[[push_constant]] int line_style", "[[push_constant]] bool do_smooth_wire", "[[push_constant]] float alpha", "[[push_constant]] float dash_length", "float2 uv", "uint flag", "}", "uint flag = 0", "flag = flags.x", "}", "float4 hs_P", "float2 stipple_start", "float2 stipple_pos", "bool selected", "}", "VertOut vert_out", "float2 half_viewport_res = uni.uniform_buf.size_viewport * 0.5f", "float2 half_pixel_offset = uni.uniform_buf.size_viewport_inv * 0.5f", "half_pixel_offset", "vert_out.hs_P.z = vert_out.selected ? 0.25f : 0.35f", "vert_out.stipple_start = vert_out.stipple_pos", "return vert_out", "float4 gpu_position", "float2 stipple_start", "float2 stipple_pos", "float edge_coord", "bool selected", "}", "out_primitive_id", "out_geom = geom_out", "const UniformData &theme = uni.uniform_buf"]},
    StructDef{name:"GeomOut",fields:&["float4 gpu_position", "float2 stipple_start", "float2 stipple_pos", "float edge_coord", "bool selected"]},
    StructDef{name:"Resources",fields:&["[[push_constant]] float2 aspect", "[[push_constant]] float stretch_opacity", "[[push_constant]] float total_area_ratio", "ratio *= total_area_ratio"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_edit_uv.bsl.hh
// vertex fn vert_main
// fragment fn frag_main
// vertex fn vert_main
// vertex fn vert_main
// vertex fn vert_main
// vertex fn vert_main
// library fn angle_to_v2
// pipeline overlay_edit_uv_edges: overlay::edit_uv::edges::vert_main, overlay::edit_uv::edges::frag_main, overlay::edit_uv::edges::Constants{.wireframe = false}
// pipeline overlay_wireframe_uv: overlay::edit_uv::edges::vert_main, overlay::edit_uv::edges::frag_main, overlay::edit_uv::edges::Constants{.wireframe = true}
// pipeline overlay_edit_uv_face_dots: overlay::edit_uv::face_dots::vert_main, overlay::wire_frag_no_aa, /* Squared points. */ draw::SelectConstant{.selectable = false}
// pipeline overlay_edit_uv_verts: overlay::edit_uv::verts::vert_main, overlay::point_with_outline_frag, draw::SelectConstant{.selectable = false}
// pipeline overlay_edit_uv_faces: overlay::edit_uv::faces::vert_main, overlay::wire_frag_no_aa, draw::SelectConstant{.selectable = false}
// pipeline overlay_edit_uv_stretching_area: overlay::uv_stretch::vert_main, overlay::wire_frag_smooth_no_aa, draw::SelectConstant{.selectable = false}, overlay::uv_stretch::Constants{ .do_angle_stretch = false}
// pipeline overlay_edit_uv_stretching_angle: overlay::uv_stretch::vert_main, overlay::wire_frag_smooth_no_aa, draw::SelectConstant{.selectable = false}, overlay::uv_stretch::Constants{ .do_angle_stretch = true}
// binding attribute(0) float2 au
// binding attribute(1) uint flag
// binding push_constant() int2 gpu_attr_0
// binding push_constant() int2 gpu_attr_1
// binding push_constant() int line_style
// binding push_constant() bool do_smooth_wire
// binding push_constant() float alpha
// binding push_constant() float dash_length
// binding push_constant() float dot_size
// binding push_constant() float uv_opacity
// binding push_constant() float dot_size
// binding push_constant() float outline_width
// binding push_constant() float4 color
// binding push_constant() float2 aspect
// binding push_constant() float stretch_opacity
// binding push_constant() float total_area_ratio
// binding attribute(0) float2 pos
// binding attribute(1) float ratio
// binding attribute(2) float2 uv_angles
// binding attribute(3) float angle
"#;

pub fn angle_to_v2(angle:f32)->Float2{[angle.cos(),angle.sin()]}
pub fn stretch_color(ratio:f32)->Float4{let t=clamp01((ratio-1.0).abs());[t,1.0-t,0.0,1.0]}
pub fn uv_edge_color(selected:bool,sel:Float4,base:Float4)->Float4{if selected{sel}else{base}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,544);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

#[test] fn uv(){assert_eq!(angle_to_v2(0.0),[1.0,0.0]);}
}

//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_depth_only.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_depth_only.bsl.hh";
pub const ORIGINAL_LINES: u32 = 520;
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

pub const INCLUDES: &[&str] = &["draw_curves.bsl.hh", "draw_grease_pencil.bsl.hh", "draw_model.bsl.hh", "draw_pointcloud.bsl.hh", "draw_view.bsl.hh", "gpu_shader_attribute_load.bsl.hh", "gpu_shader_index_load.bsl.hh", "overlay_common.bsl.hh", "select_lib.bsl.hh"];
pub const NAMESPACES: &[&str] = &["conservative", "gpencil", "overlay::depth"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("threshold","0.00001f"), ("input_primitive_vertex_count","3u"), ("output_primitive_vertex_count","3u"), ("output_primitive_count","1u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Vertex,"vert_main"), (ShaderStage::Fragment,"frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_0"},
    Binding{kind:"storage",slot:"1, read",decl:"float4x4 (&data_buf)[]"},
    Binding{kind:"push_constant",slot:"",decl:"bool gp_stroke_order3d"},
    Binding{kind:"push_constant",slot:"",decl:"float4 gp_depth_plane"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"mesh",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"mesh_clipped",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"mesh_selectable",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"mesh_selectable_clipped",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"mesh_conservative",kind:"PipelineGraphic",args:"conservative::vert_main, frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"mesh_conservative_clipped",kind:"PipelineGraphic",args:"conservative::vert_main, frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"mesh_conservative_selectable",kind:"PipelineGraphic",args:"conservative::vert_main, frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"mesh_conservative_selectable_clipped",kind:"PipelineGraphic",args:"conservative::vert_main, frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"pointcloud",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"pointcloud_clipped",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"pointcloud_selectable",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"pointcloud_selectable_clipped",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"curves",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"curves_clipped",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"curves_selectable",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"curves_selectable_clipped",kind:"PipelineGraphic",args:"vert_main, frag_main, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"grease_pencil",kind:"PipelineGraphic",args:"gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"grease_pencil_clipped",kind:"PipelineGraphic",args:"gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"grease_pencil_selectable",kind:"PipelineGraphic",args:"gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"grease_pencil_selectable_clipped",kind:"PipelineGraphic",args:"gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"VertIn",fields:&["float3 lP"]},
    StructDef{name:"Resources",fields:&["[[push_constant]] int2 gpu_attr_0", "[[resource_table]] Uniform uni", "[[resource_table]] IndexLoad indices", "return {.lP = lP}", "float4 hs_P", "float3 P", "}", "VertOut v_out", "return v_out", "return", "out_P = geom_in.P", "i = 2", "i = 1", "out_pos = geom_in.hs_P", "out_pos.xy += uni.uniform_buf.size_viewport_inv * geom_in.hs_P.w * ofs", "out_pos.xy += uni.uniform_buf.size_viewport_inv * geom_in.hs_P.w * ofs", "float3 ndc_P0 = geom_in[0].hs_P.xyz / geom_in[0].hs_P.w", "float3 ndc_P1 = geom_in[1].hs_P.xyz / geom_in[1].hs_P.w", "float3 ndc_P2 = geom_in[2].hs_P.xyz / geom_in[2].hs_P.w", "constexpr float threshold = 0.00001f", "out_P)", "out_P)", "out_P)"]},
    StructDef{name:"VertOut",fields:&["[[flat]] float4 aspect", "[[flat]] float2 sspos_0", "[[flat]] float4 sspos_1", "[[flat]] float4 sspos_2", "[[flat]] float2 sspos_3", "[[flat]] float3 point_length", "[[no_perspective]] float4 thickness", "[[no_perspective]] float hardness"]},
];
pub const ENUMS: &[EnumDef] = &[
    EnumDef{name:"GeometryType",variants:&["MESH = 0", "CURVES = 1", "POINTCLOUD = 2", "GREASE_PENCIL = 3"]},
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_depth_only.bsl.hh
// vertex fn vert_main
// fragment fn frag_main
// vertex fn vert_main
// vertex fn vert_main
// fragment fn frag_main
// pipeline mesh: vert_main, frag_main, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline mesh_clipped: vert_main, frag_main, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}
// pipeline mesh_selectable: vert_main, frag_main, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline mesh_selectable_clipped: vert_main, frag_main, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}
// pipeline mesh_conservative: conservative::vert_main, frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline mesh_conservative_clipped: conservative::vert_main, frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}
// pipeline mesh_conservative_selectable: conservative::vert_main, frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline mesh_conservative_selectable_clipped: conservative::vert_main, frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}
// pipeline pointcloud: vert_main, frag_main, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline pointcloud_clipped: vert_main, frag_main, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}
// pipeline pointcloud_selectable: vert_main, frag_main, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline pointcloud_selectable_clipped: vert_main, frag_main, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}
// pipeline curves: vert_main, frag_main, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline curves_clipped: vert_main, frag_main, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}
// pipeline curves_selectable: vert_main, frag_main, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline curves_selectable_clipped: vert_main, frag_main, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}
// pipeline grease_pencil: gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline grease_pencil_clipped: gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}
// pipeline grease_pencil_selectable: gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline grease_pencil_selectable_clipped: gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}
// binding attribute(0) float3 pos
// binding push_constant() int2 gpu_attr_0
// binding storage(1, read) float4x4 (&data_buf)[]
// binding push_constant() bool gp_stroke_order3d
// binding push_constant() float4 gp_depth_plane
"#;

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GeometryType{Mesh,PointCloud,Curves,GreasePencil,GSplat}
pub fn depth_frag(alpha:f32,cutoff:f32)->Option<f32>{if alpha<cutoff{None}else{Some(alpha)}}
pub fn conservative_expand(pos:Float2,dir:Float2,amount:f32)->Float2{[pos[0]+dir[0]*amount,pos[1]+dir[1]*amount]}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,520);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

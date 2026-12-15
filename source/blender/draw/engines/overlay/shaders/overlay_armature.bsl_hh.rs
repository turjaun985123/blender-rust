//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_armature.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_armature.bsl.hh";
pub const ORIGINAL_LINES: u32 = 1744;
pub const STATUS: &str = "written-partial: envelope/shape/sphere vertex deformation CPU mirror is partial; pipelines, bindings and core helpers mirrored";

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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "gpu_shader_attribute_load.bsl.hh", "gpu_shader_index_load.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh", "gpu_shader_math_safe.bsl.hh", "gpu_shader_utildefines.bsl.hh", "overlay_common.bsl.hh"];
pub const NAMESPACES: &[&str] = &["degrees_of_freedom", "envelope", "outline", "overlay::armature", "shape", "solid", "sphere", "stick_bone", "wire", "wire_bone"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("half_pi","3.1415926f * 0.5f"), ("sinb","0.0f"), ("s","0.2f"), ("input_primitive_vertex_count","4u"), ("output_primitive_vertex_count","2u"), ("output_primitive_count","1u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count"), ("vL","float3(0.1f, 0.1f, 0.8f)"), ("s","0.2f"), ("output_primitive_vertex_count","3u"), ("output_primitive_count","2u"), ("output_invocation_count","1u"), ("output_vertex_count_per_invocation","output_primitive_count * output_primitive_vertex_count"), ("output_vertex_count_per_input_primitive","output_vertex_count_per_invocation * output_invocation_count"), ("half_pi","3.1415926f * 0.5f"), ("rad","0.05f"), ("rad","0.05f"), ("half_pi","3.1415926f * 0.5f"), ("sphere_radius","0.05f"), ("sphere_radius_sqr","sphere_radius * sphere_radius"), ("s","0.2f")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Vertex,"vert"), (ShaderStage::Fragment,"frag"), (ShaderStage::Vertex,"vert"), (ShaderStage::Vertex,"vert"), (ShaderStage::Fragment,"frag"), (ShaderStage::Vertex,"vert"), (ShaderStage::Vertex,"vert"), (ShaderStage::Fragment,"frag"), (ShaderStage::Vertex,"vert"), (ShaderStage::Fragment,"frag"), (ShaderStage::Vertex,"vert"), (ShaderStage::Vertex,"vert"), (ShaderStage::Fragment,"frag"), (ShaderStage::Vertex,"vert"), (ShaderStage::Fragment,"frag"), (ShaderStage::Vertex,"vert"), (ShaderStage::Library,"sphere_project"), (ShaderStage::Library,"compute_mat"), (ShaderStage::Library,"bone_blend_starts"), (ShaderStage::Library,"get_outline_point"), (ShaderStage::Library,"edge_step")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"push_constant",slot:"",decl:"float alpha"},
    Binding{kind:"storage",slot:"0, read",decl:"const ExtraInstanceData (&data_buf)[]"},
    Binding{kind:"attribute",slot:"0",decl:"float2 pos"},
    Binding{kind:"storage",slot:"0, read",decl:"const BoneEnvelopeData (&data_buf)[]"},
    Binding{kind:"attribute",slot:"0",decl:"float2 pos0"},
    Binding{kind:"attribute",slot:"1",decl:"float2 pos1"},
    Binding{kind:"attribute",slot:"2",decl:"float2 pos2"},
    Binding{kind:"storage",slot:"0, read",decl:"const BoneEnvelopeData (&data_buf)[]"},
    Binding{kind:"push_constant",slot:"",decl:"bool is_distance"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_0"},
    Binding{kind:"storage",slot:"1, read",decl:"float4x4 (&data_buf)[]"},
    Binding{kind:"attribute",slot:"0",decl:"float3 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float3 nor"},
    Binding{kind:"storage",slot:"0, read",decl:"const float4x4 (&data_buf)[]"},
    Binding{kind:"storage",slot:"1, read",decl:"float4x4 (&data_buf)[]"},
    Binding{kind:"push_constant",slot:"",decl:"int2 gpu_attr_0"},
    Binding{kind:"push_constant",slot:"",decl:"bool use_arrow_drawing"},
    Binding{kind:"push_constant",slot:"",decl:"bool do_smooth_wire"},
    Binding{kind:"attribute",slot:"0",decl:"float2 pos"},
    Binding{kind:"storage",slot:"0, read",decl:"const float4x4 (&data_buf)[]"},
    Binding{kind:"attribute",slot:"0",decl:"float2 pos"},
    Binding{kind:"attribute",slot:"1",decl:"float4 color"},
    Binding{kind:"storage",slot:"0, read",decl:"const float4x4 (&data_buf)[]"},
    Binding{kind:"attribute",slot:"0",decl:"float2 pos"},
    Binding{kind:"attribute",slot:"1",decl:"int vclass"},
    Binding{kind:"storage",slot:"0, read",decl:"const BoneStickData (&data_buf)[]"},
    Binding{kind:"storage",slot:"0, read",decl:"const VertexData (&data_buf)[]"},
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef{name:"dof",kind:"PipelineGraphic",args:"degrees_of_freedom::vert, degrees_of_freedom::frag, ClippingConstant{.use_clipping = false}"},
    PipelineDef{name:"dof_clipped",kind:"PipelineGraphic",args:"degrees_of_freedom::vert, degrees_of_freedom::frag, ClippingConstant{.use_clipping = true}"},
    PipelineDef{name:"envelope_outline",kind:"PipelineGraphic",args:"envelope::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"envelope_outline_clipped",kind:"PipelineGraphic",args:"envelope::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"envelope_outline_selectable",kind:"PipelineGraphic",args:"envelope::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"envelope_outline_selectable_clipped",kind:"PipelineGraphic",args:"envelope::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"envelope_solid",kind:"PipelineGraphic",args:"envelope::solid::vert, envelope::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"envelope_solid_clipped",kind:"PipelineGraphic",args:"envelope::solid::vert, envelope::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"envelope_solid_selectable",kind:"PipelineGraphic",args:"envelope::solid::vert, envelope::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"envelope_solid_selectable_clipped",kind:"PipelineGraphic",args:"envelope::solid::vert, envelope::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"shape_outline",kind:"PipelineGraphic",args:"shape::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"shape_outline_selectable",kind:"PipelineGraphic",args:"shape::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"shape_outline_clipped",kind:"PipelineGraphic",args:"shape::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"shape_outline_selectable_clipped",kind:"PipelineGraphic",args:"shape::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"shape_solid",kind:"PipelineGraphic",args:"shape::solid::vert, shape::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"shape_solid_selectable",kind:"PipelineGraphic",args:"shape::solid::vert, shape::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"shape_solid_clipped",kind:"PipelineGraphic",args:"shape::solid::vert, shape::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"shape_solid_selectable_clipped",kind:"PipelineGraphic",args:"shape::solid::vert, shape::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"shape_wire",kind:"PipelineGraphic",args:"shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"shape_wire_selectable",kind:"PipelineGraphic",args:"shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"shape_wire_clipped",kind:"PipelineGraphic",args:"shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = false}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"shape_wire_selectable_clipped",kind:"PipelineGraphic",args:"shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = false}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"shape_wire_strip",kind:"PipelineGraphic",args:"shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = true}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"shape_wire_strip_selectable",kind:"PipelineGraphic",args:"shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = true}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"shape_wire_strip_clipped",kind:"PipelineGraphic",args:"shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = true}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"shape_wire_strip_selectable_clipped",kind:"PipelineGraphic",args:"shape::wire::vert, shape::wire::frag, shape::wire::Constants{ .from_line_strip = true}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"sphere_outline",kind:"PipelineGraphic",args:"sphere::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"sphere_outline_selectable",kind:"PipelineGraphic",args:"sphere::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"sphere_outline_clipped",kind:"PipelineGraphic",args:"sphere::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"sphere_outline_selectable_clipped",kind:"PipelineGraphic",args:"sphere::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"sphere_solid",kind:"PipelineGraphic",args:"sphere::solid::vert, sphere::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"sphere_solid_selectable",kind:"PipelineGraphic",args:"sphere::solid::vert, sphere::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"sphere_solid_clipped",kind:"PipelineGraphic",args:"sphere::solid::vert, sphere::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"sphere_solid_selectable_clipped",kind:"PipelineGraphic",args:"sphere::solid::vert, sphere::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"stick",kind:"PipelineGraphic",args:"stick_bone::vert, stick_bone::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"stick_selectable",kind:"PipelineGraphic",args:"stick_bone::vert, stick_bone::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"stick_clipped",kind:"PipelineGraphic",args:"stick_bone::vert, stick_bone::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"stick_selectable_clipped",kind:"PipelineGraphic",args:"stick_bone::vert, stick_bone::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"wire",kind:"PipelineGraphic",args:"wire_bone::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"wire_selectable",kind:"PipelineGraphic",args:"wire_bone::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}"},
    PipelineDef{name:"wire_clipped",kind:"PipelineGraphic",args:"wire_bone::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}"},
    PipelineDef{name:"wire_selectable_clipped",kind:"PipelineGraphic",args:"wire_bone::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}"},
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"Armature",fields:&["[[push_constant]] float alpha"]},
    StructDef{name:"Resources",fields:&["[[resource_table]] Uniform uni", "[[resource_table]] IndexLoad indices", "[[push_constant]] int2 gpu_attr_0", "[[push_constant]] bool use_arrow_drawing", "[[push_constant]] bool do_smooth_wire", "return {.lP = lP, .inst_matrix = inst_matrix}", "float4 bone_color, state_color", "VertOut v_out", "float3 vpos = v_in.lP", "v_out.final_color.a = 1.0f", "v_out.wire_width = bone_color.a * WIRE_WIDTH_COMPRESSION", "return v_out", "out_primitive_id", "return", "v_out.final_color = color", "v_out.edge_coord = coord", "out_pos = hs_P", "out_pos.xy += offset * 2.0f * hs_P.w", "out_P = P", "float4 hs_P0 = geom_in[0].gpu_position", "float4 hs_P1 = geom_in[1].gpu_position", "return", "float4 hs_P01 = hs_P0 - hs_P1", "hs_P1 += hs_P01 * ofs", "float2 ndc_pos[2]", "ndc_pos[0] = hs_P0.xy / hs_P0.w", "ndc_pos[1] = hs_P1.xy / hs_P1.w", "half_size += 0.5f", "float4 final_color = geom_in[0].final_color", "out_P)", "out_P)", "out_P)", "out_P)"]},
    StructDef{name:"VertIn",fields:&["float3 lP", "float4x4 inst_matrix"]},
    StructDef{name:"Bone",fields:&["float3 vec", "float sinb"]},
    StructDef{name:"VertOut",fields:&["[[flat]] float3 final_state_color", "[[flat]] float3 final_bone_color", "[[flat]] float4 sphere_matrix0", "[[flat]] float4 sphere_matrix1", "[[flat]] float4 sphere_matrix2", "[[flat]] float4 sphere_matrix3", "[[smooth]] float3 vP"]},
    StructDef{name:"GeomOut",fields:&["[[flat]] float4 final_color", "[[flat]] float wire_width", "[[no_perspective]] float edge_coord"]},
    StructDef{name:"Constants",fields:&["[[compilation_constant]] bool from_line_strip"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_armature.bsl.hh
// vertex fn vert
// fragment fn frag
// vertex fn vert
// vertex fn vert
// fragment fn frag
// vertex fn vert
// vertex fn vert
// fragment fn frag
// vertex fn vert
// fragment fn frag
// vertex fn vert
// vertex fn vert
// fragment fn frag
// vertex fn vert
// fragment fn frag
// vertex fn vert
// library fn sphere_project
// library fn compute_mat
// library fn bone_blend_starts
// library fn get_outline_point
// library fn edge_step
// pipeline dof: degrees_of_freedom::vert, degrees_of_freedom::frag, ClippingConstant{.use_clipping = false}
// pipeline dof_clipped: degrees_of_freedom::vert, degrees_of_freedom::frag, ClippingConstant{.use_clipping = true}
// pipeline envelope_outline: envelope::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline envelope_outline_clipped: envelope::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline envelope_outline_selectable: envelope::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline envelope_outline_selectable_clipped: envelope::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline envelope_solid: envelope::solid::vert, envelope::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline envelope_solid_clipped: envelope::solid::vert, envelope::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline envelope_solid_selectable: envelope::solid::vert, envelope::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline envelope_solid_selectable_clipped: envelope::solid::vert, envelope::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline shape_outline: shape::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline shape_outline_selectable: shape::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline shape_outline_clipped: shape::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline shape_outline_selectable_clipped: shape::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline shape_solid: shape::solid::vert, shape::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline shape_solid_selectable: shape::solid::vert, shape::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline shape_solid_clipped: shape::solid::vert, shape::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline shape_solid_selectable_clipped: shape::solid::vert, shape::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline shape_wire: shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline shape_wire_selectable: shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline shape_wire_clipped: shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = false}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline shape_wire_selectable_clipped: shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = false}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline shape_wire_strip: shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = true}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline shape_wire_strip_selectable: shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = true}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline shape_wire_strip_clipped: shape::wire::vert, shape::wire::frag, shape::wire::Constants{.from_line_strip = true}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline shape_wire_strip_selectable_clipped: shape::wire::vert, shape::wire::frag, shape::wire::Constants{ .from_line_strip = true}, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline sphere_outline: sphere::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline sphere_outline_selectable: sphere::outline::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline sphere_outline_clipped: sphere::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline sphere_outline_selectable_clipped: sphere::outline::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline sphere_solid: sphere::solid::vert, sphere::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline sphere_solid_selectable: sphere::solid::vert, sphere::solid::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline sphere_solid_clipped: sphere::solid::vert, sphere::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline sphere_solid_selectable_clipped: sphere::solid::vert, sphere::solid::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline stick: stick_bone::vert, stick_bone::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline stick_selectable: stick_bone::vert, stick_bone::frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline stick_clipped: stick_bone::vert, stick_bone::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline stick_selectable_clipped: stick_bone::vert, stick_bone::frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// pipeline wire: wire_bone::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}
// pipeline wire_selectable: wire_bone::vert, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}
// pipeline wire_clipped: wire_bone::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}
// pipeline wire_selectable_clipped: wire_bone::vert, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}
// binding push_constant() float alpha
// binding storage(0, read) const ExtraInstanceData (&data_buf)[]
// binding attribute(0) float2 pos
// binding storage(0, read) const BoneEnvelopeData (&data_buf)[]
// binding attribute(0) float2 pos0
// binding attribute(1) float2 pos1
// binding attribute(2) float2 pos2
// binding storage(0, read) const BoneEnvelopeData (&data_buf)[]
// binding push_constant() bool is_distance
// binding attribute(0) float3 pos
// binding push_constant() int2 gpu_attr_0
// binding storage(1, read) float4x4 (&data_buf)[]
// binding attribute(0) float3 pos
// binding attribute(1) float3 nor
// binding storage(0, read) const float4x4 (&data_buf)[]
// binding storage(1, read) float4x4 (&data_buf)[]
// binding push_constant() int2 gpu_attr_0
// binding push_constant() bool use_arrow_drawing
// binding push_constant() bool do_smooth_wire
// binding attribute(0) float2 pos
// binding storage(0, read) const float4x4 (&data_buf)[]
// binding attribute(0) float2 pos
// binding attribute(1) float4 color
// binding storage(0, read) const float4x4 (&data_buf)[]
// binding attribute(0) float2 pos
// binding attribute(1) int vclass
// binding storage(0, read) const BoneStickData (&data_buf)[]
// binding storage(0, read) const VertexData (&data_buf)[]
"#;

pub fn sphere_project(ax:f32,az:f32)->Float3{let r=(1.0-ax*ax-az*az).max(0.0).sqrt();[ax,r,az]}
pub fn edge_step(smooth:bool,dist:f32)->f32{if smooth{smoothstep(0.0,1.0,dist)}else{if dist>0.0{1.0}else{0.0}}}
#[derive(Clone,Copy,Debug)] pub struct BoneSpan{pub head:Float3,pub tail:Float3,pub radius_head:f32,pub radius_tail:f32}
pub fn bone_blend_starts(p:Float3,b:BoneSpan)->bool{let d=[p[0]-b.head[0],p[1]-b.head[1],p[2]-b.head[2]];(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt()<=b.radius_head}
pub fn envelope_radius(b:BoneSpan,t:f32)->f32{mix(b.radius_head,b.radius_tail,clamp01(t))}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,1744);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

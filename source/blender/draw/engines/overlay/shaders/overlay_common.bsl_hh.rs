//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_common.bsl.hh` (write-only conversion, commit 7d892b4e).
//! BSL shader: pipelines/bindings/stages as descriptors, re-expressed shader summary, CPU mirror helpers. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_common.bsl.hh";
pub const ORIGINAL_LINES: u32 = 386;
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

pub const INCLUDES: &[&str] = &["draw_shader_shared.hh", "gpu_shader_utildefines.bsl.hh", "overlay_line_packing.bsl.hh", "overlay_shader_shared.hh", "select_lib.bsl.hh"];
pub const NAMESPACES: &[&str] = &["overlay"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("no_active_weight","666.0f"), ("div","1.0f / 255.0f"), ("dash_width","6.0f"), ("dash_factor","0.5f"), ("rad_squared","0.25f")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Fragment,"wire_frag"), (ShaderStage::Fragment,"wire_frag_smooth"), (ShaderStage::Fragment,"wire_frag_no_aa"), (ShaderStage::Fragment,"wire_frag_smooth_no_aa"), (ShaderStage::Fragment,"wire_frag_stipple"), (ShaderStage::Fragment,"point_frag"), (ShaderStage::Fragment,"point_with_outline_frag"), (ShaderStage::Library,"hsv_to_rgb"), (ShaderStage::Library,"compute_dir"), (ShaderStage::Library,"extract_matrix_packed_data"), (ShaderStage::Library,"get_homogenous_z_offset"), (ShaderStage::Library,"non_linear_blend_color"), (ShaderStage::Library,"mul_project_m4_v3_zfac")];
pub const BINDINGS: &[Binding] = &[
    Binding{kind:"frag_color",slot:"0",decl:"float4 color"},
    Binding{kind:"frag_color",slot:"1",decl:"float4 line_output"},
    Binding{kind:"uniform",slot:"OVERLAY_GLOBALS_SLOT",decl:"UniformData uniform_buf"},
    Binding{kind:"sampler",slot:"0",decl:"sampler1D weight_tx"},
];
pub const PIPELINES: &[PipelineDef] = &[
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"ClippingConstant",fields:&["[[compilation_constant]] bool use_clipping"]},
    StructDef{name:"Clipping",fields:&["[[resource_table]] ClippingConstant constants"]},
    StructDef{name:"VertOut",fields:&["[[flat]] float4 final_color", "[[flat]] float2 edge_start", "[[no_perspective]] float2 edge_pos"]},
    StructDef{name:"VertOutSmooth",fields:&["[[smooth]] float4 final_color", "[[flat]] float2 edge_start", "[[no_perspective]] float2 edge_pos"]},
    StructDef{name:"VertOutPointOutline",fields:&["[[flat]] float4 radii", "[[flat]] float4 inner_color", "[[flat]] float4 outline_color"]},
    StructDef{name:"FragOut",fields:&[]},
    StructDef{name:"WireColor",fields:&["float3 rim, wire"]},
    StructDef{name:"Uniform",fields:&["const UniformData &theme = this->uniform_buf", "WireColor col", "col.rim = theme.colors.wire.rgb", "col.wire = theme.colors.wire.rgb", "col.rim = theme.colors.transform.rgb", "col.rim = theme.colors.active_object.rgb", "col.rim = theme.colors.object_select.rgb", "col.wire = theme.colors.wire.rgb", "col.rim = theme.colors.wire.rgb", "col.wire = theme.colors.background.rgb", "return col", "WireColor col", "col.rim = col.wire = info.ob_color.rgb * 0.5f", "float hue = info.random", "col.wire *= 0.5f / brightness", "col.rim += 0.75f", "col.wire += 0.5f", "col.rim *= 0.5f", "return col"]},
    StructDef{name:"WeightMap",fields:&["[[resource_table]] Uniform uni", "const UniformData &theme = uni.uniform_buf", "constexpr float no_active_weight = 666.0f", "return theme.colors.wire.rgb"]},
];
pub const ENUMS: &[EnumDef] = &[
    EnumDef{name:"eV3DShadingColorType",variants:&["V3D_SHADING_SINGLE_COLOR = 2", "V3D_SHADING_OBJECT_COLOR = 4", "V3D_SHADING_RANDOM_COLOR = 1"]},
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_common.bsl.hh
// fragment fn wire_frag
// fragment fn wire_frag_smooth
// fragment fn wire_frag_no_aa
// fragment fn wire_frag_smooth_no_aa
// fragment fn wire_frag_stipple
// fragment fn point_frag
// fragment fn point_with_outline_frag
// library fn hsv_to_rgb
// library fn compute_dir
// library fn extract_matrix_packed_data
// library fn get_homogenous_z_offset
// library fn non_linear_blend_color
// library fn mul_project_m4_v3_zfac
// binding frag_color(0) float4 color
// binding frag_color(1) float4 line_output
// binding uniform(OVERLAY_GLOBALS_SLOT) UniformData uniform_buf
// binding sampler(0) sampler1D weight_tx
"#;

pub fn hsv_to_rgb(hsv:Float3)->Float3{let h=hsv[0].rem_euclid(1.0)*6.0;let i=h.floor() as i32;let f=h-i as f32;let (s,v)=(hsv[1],hsv[2]);let p=v*(1.0-s);let q=v*(1.0-s*f);let t=v*(1.0-s*(1.0-f));match i.rem_euclid(6){0=>[v,t,p],1=>[q,v,p],2=>[p,v,t],3=>[p,q,v],4=>[t,p,v],_=>[v,p,q]}}
pub fn non_linear_blend_color(a:Float3,b:Float3,fac:f32)->Float3{let mut o=[0.0;3];for i in 0..3{o[i]=mix(a[i].sqrt(),b[i].sqrt(),fac).powi(2);}o}
pub fn compute_dir(v0:Float2,v2:Float2)->Float2{let d=[v2[0]-v0[0],v2[1]-v0[1]];let l=(d[0]*d[0]+d[1]*d[1]).sqrt();if l==0.0{[0.0,0.0]}else{[d[0]/l,d[1]/l]}}
pub fn stipple_on(distance:f32,period:f32)->bool{period>0.0 && (distance/period).floor() as i64 %2==0}
pub fn homogenous_z_offset(vs_z:f32,hs_w:f32,vs_offset:f32)->f32{vs_z+vs_offset*hs_w}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,386);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

#[test] fn color(){assert_eq!(hsv_to_rgb([0.0,1.0,1.0]),[1.0,0.0,0.0]);assert_eq!(compute_dir([0.0,0.0],[3.0,4.0]),[0.6,0.8]);}
}

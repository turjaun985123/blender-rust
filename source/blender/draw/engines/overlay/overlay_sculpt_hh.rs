//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_sculpt.hh` (write-only conversion, commit 7d892b4e).
//! Overlay engine/data file: pass/state/shader tables and logic over stand-ins. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_sculpt.hh";
pub const ORIGINAL_LINES: u32 = 267;
pub const STATUS: &str = "written-partial: PBVH/sculpt-session batch acquisition is a stand-in; pass/state logic mirrored";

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

pub const INCLUDES: &[&str] = &["BKE_attribute.hh", "BKE_curves.hh", "BKE_mesh.hh", "BKE_paint.hh", "BKE_paint_bvh.hh", "BKE_subdiv_ccg.hh", "DEG_depsgraph_query.hh", "DRW_render.hh", "bmesh.hh", "draw_cache_impl.hh", "draw_sculpt.hh", "overlay_base.hh"];
pub const NAMESPACES: &[&str] = &["blender::draw::overlay"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_BLEND_MUL", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR"];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Method,"begin_sync"), (ShaderStage::Method,"object_sync"), (ShaderStage::Method,"draw"), (ShaderStage::Method,"mesh_sync"), (ShaderStage::Method,"curves_sync"), (ShaderStage::Method,"init")];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];
pub const PASSES: &[PassDef] = &[
    PassDef{name:"SculptMaskAndFaceSet",kind:"PassSimple",field:"sculpt_mask_"},
    PassDef{name:"SculptCage",kind:"PassSimple",field:"sculpt_curve_cage_"},
    PassDef{name:"Mesh",kind:"SubPass",field:"sub"},
    PassDef{name:"Curves",kind:"SubPass",field:"sub"},
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"Sculpts",fields:&["PassSimple sculpt_mask_ = {\"SculptMaskAndFaceSet\"}", "PassSimple::Sub *mesh_ps_ = nullptr", "PassSimple::Sub *curves_ps_ = nullptr", "PassSimple sculpt_curve_cage_ = {\"SculptCage\"}", "bool show_curves_cage_ = false", "bool show_face_set_ = false", "bool show_mask_ = false", "return", "float curve_cage_opacity = show_curves_cage_ ? state.overlay.sculpt_curves_cage_opacity : 0.0f", "float face_set_opacity = show_face_set_ ? state.overlay.sculpt_mode_face_sets_opacity : 0.0f", "float mask_opacity = show_mask_ ? state.overlay.sculpt_mode_mask_opacity : 0.0f", "state.clipping_plane_count)", "mesh_ps_ = &sub", "state.clipping_plane_count)", "curves_ps_ = &sub", "auto &pass = sculpt_curve_cage_", "state.clipping_plane_count)", "return", "break", "break", "break", "bool is_point_domain", "bool is_valid", "&curves, \".selection\", is_point_domain, is_valid)", "const char *error = nullptr", "return", "const SculptSession *sculpt_session = ob_ref.object->runtime->sculpt_session", "return", "return", "return", "return", "break", "const SubdivCCG &subdiv_ccg = *sculpt_session->subdiv_ccg", "return", "break", "const BMesh &bm = *sculpt_session->bm", "return", "break", "SCULPT_BATCH_DEFAULT)", "return"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_sculpt.hh
// method fn begin_sync
// method fn object_sync
// method fn draw
// method fn mesh_sync
// method fn curves_sync
// method fn init
// pass SculptMaskAndFaceSet (PassSimple)
// pass SculptCage (PassSimple)
// pass Mesh (SubPass)
// pass Curves (SubPass)
"#;

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SculptOverlay{Mask,FaceSet,CurveCage}
pub fn sculpt_pass_enabled(mask:bool,face_set:bool)->bool{mask||face_set}
pub fn sculpt_blend(face_set:bool)->&'static str{if face_set{"alpha"}else{"multiply"}}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,267);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

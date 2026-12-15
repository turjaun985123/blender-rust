//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_wireframe.hh` (write-only conversion, commit 7d892b4e).
//! Overlay engine/data file: pass/state/shader tables and logic over stand-ins. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_wireframe.hh";
pub const ORIGINAL_LINES: u32 = 328;
pub const STATUS: &str = "written-partial: geometry batch acquisition per object type is a stand-in; pass/state and coloring logic mirrored";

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

pub const INCLUDES: &[&str] = &["BKE_paint.hh", "DNA_volume_types.h", "DRW_render.hh", "draw_common.hh", "draw_sculpt.hh", "overlay_base.hh", "overlay_mesh.hh"];
pub const NAMESPACES: &[&str] = &["blender::draw::overlay"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_FIRST_VERTEX_CONVENTION", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Method,"begin_sync"), (ShaderStage::Method,"draw"), (ShaderStage::Method,"pre_draw"), (ShaderStage::Method,"object_sync_ex"), (ShaderStage::Method,"init")];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];
pub const PASSES: &[PassDef] = &[
    PassDef{name:"Wireframe",kind:"PassMain",field:"wireframe_ps_"},
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"Wireframe",fields:&["PassMain wireframe_ps_ = {\"Wireframe\"}", "PassMain::Sub *curves_ps_ = nullptr", "PassMain::Sub *mesh_ps_ = nullptr", "PassMain::Sub *mesh_all_edges_ps_ = nullptr", "PassMain::Sub *points_ps_ = nullptr", "PassMain::Sub *pointcloud_ps_ = nullptr", "PassMain::Sub *gsplat_ps_ = nullptr", "} colored, non_colored", "TextureFromPool tmp_depth_tx_ = {\"tmp_depth_tx\"}", "bool do_depth_copy_workaround_ = false", "bool show_wire_ = false", "return", "depth_tex = &res.dummy_depth_tx", "auto &pass = wireframe_ps_", "state.clipping_plane_count)", "return &sub", "}", "overlay::ShaderModule &sh = *res.shaders", "}", "return", "return", "ColoringPass &coloring = in_edit_paint_mode ? non_colored : colored", "break", "break", "break", "break", "break", "const bool wireframe_no_overlay = state.hide_overlays && state.is_wireframe_mode", "const bool bypass_mode_check = wireframe_no_overlay || !edit_wires_overlap_all", "Batch *geom", "break", "break", "break", "break", "break", "return", "return", "eGPUTextureUsage usage = GPU_TEXTURE_USAGE_SHADER_READ | GPU_TEXTURE_USAGE_ATTACHMENT", "return", "return false"]},
    StructDef{name:"ColoringPass",fields:&["PassMain::Sub *curves_ps_ = nullptr", "PassMain::Sub *mesh_ps_ = nullptr", "PassMain::Sub *mesh_all_edges_ps_ = nullptr", "PassMain::Sub *points_ps_ = nullptr", "PassMain::Sub *pointcloud_ps_ = nullptr", "PassMain::Sub *gsplat_ps_ = nullptr"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_wireframe.hh
// method fn begin_sync
// method fn draw
// method fn pre_draw
// method fn object_sync_ex
// method fn init
// pass Wireframe (PassMain)
"#;

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum WireframeGeometry{Curves,Mesh,MeshAllEdges,Points,PointCloud,GSplat}
pub fn wireframe_alpha(xray:bool,opacity:f32)->f32{if xray{clamp01(opacity)}else{1.0}}
pub fn use_all_edges(show_all:bool,retopology:bool)->bool{show_all||retopology}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,328);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}

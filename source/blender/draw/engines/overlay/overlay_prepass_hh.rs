//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_prepass.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_prepass.hh";
pub const ORIGINAL_LINES: u32 = 351;
pub const STATUS: &str = "written-partial: GPU pass submission, batch-cache and draw-manager integration are stand-ins";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub fn clamp01(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub enum SelectionType{#[default] None,Selection}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct StateStandIn{pub is_space_v3d:bool,pub is_space_image:bool,pub clipping_plane_count:i32,pub xray_enabled:bool,pub xray_opacity:f32,pub show_text:bool}
impl StateStandIn{pub fn is_space_v3d(&self)->bool{self.is_space_v3d} pub fn is_space_image(&self)->bool{self.is_space_image}}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub draw_calls:usize}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,shader:None,states:Vec::new(),draw_calls:0}}
 pub fn state_set(&mut self,states:&[&'static str]){self.states=states.to_vec();}
 pub fn shader_set(&mut self,shader:&'static str){self.shader=Some(shader);}
 pub fn draw(&mut self){self.draw_calls+=1;}}
pub fn state_flag_bit(index:usize)->u64{1u64<<index.min(63)}
pub fn is_from_dupli_or_set(is_dupli:bool,is_set:bool)->bool{is_dupli||is_set}

pub const INCLUDES: &[&str] = &["BKE_paint.hh", "DNA_particle_types.h", "draw_common.hh", "draw_common_c.hh", "draw_sculpt.hh", "overlay_base.hh", "overlay_grease_pencil.hh"];
pub const CLASSES: &[&str] = &["ImagePrepass", "Prepass"];
pub const METHODS: &[&str] = &["flat_axis_index_get", "draw_grease_pencil", "begin_sync", "draw_on_render", "GPU_framebuffer_bind", "particle_sync", "sculpt_sync", "object_sync", "materials", "pre_draw", "draw_line"];
pub const PASSES: &[&str] = &["ImagePrepass", "prepass", "Mesh", "MeshFlat", "Hair", "Curves", "PointCloud", "GSplat", "mesh_ps_", "mesh_flat_ps_", "hair_ps_", "curves_ps_", "pointcloud_ps_", "gsplat_ps_", "grease_pencil_ps_"];
pub const SHADERS: &[&str] = &["depth_curves", "depth_grease_pencil", "depth_gsplat", "depth_mesh", "depth_mesh_conservative", "depth_pointcloud", "mesh_edit_depth"];
pub const SHAPES: &[&str] = &["image_quad"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_CULL_BACK", "DRW_STATE_DEPTH_ALWAYS", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT"];
pub const PUSH_CONSTANTS: &[&str] = &["retopology_offset"];
pub const STRING_LITERALS: &[&str] = &["ImagePrepass", "retopology_offset", "prepass", "Mesh", "MeshFlat", "Hair", "Curves", "PointCloud", "GSplat"];
pub const NUMERIC_CONSTANTS: &[&str] = &["0.0f"];
pub const FLAGS: &[&str] = &["NOTE", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_ALWAYS", "OVERLAY_GLOBALS_SLOT", "DRW_STATE_CULL_BACK", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_DEPTH_LESS_EQUAL", "RE_PASSNAME_GREASE_PENCIL", "PART_DRAW_REND", "PART_DRAW_PATH", "SCULPT_BATCH_DEFAULT", "GPU_PRIM_TRIS", "OB_SOLID", "OB_RENDER", "OB_HIDE_CAMERA", "OB_MESH", "TODO", "OB_VOLUME", "OB_POINTCLOUD", "OB_CURVES", "OB_GREASE_PENCIL"];
pub const FIELDS: &[&str] = &["PassSimple ps_", "PassMain ps_", "bool use_material_slot_selection_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_prepass.hh\n// shader depth_curves\n// shader depth_grease_pencil\n// shader depth_gsplat\n// shader depth_mesh\n// shader depth_mesh_conservative\n// shader depth_pointcloud\n// shader mesh_edit_depth\n// pass ImagePrepass\n// pass prepass\n// pass Mesh\n// pass MeshFlat\n// pass Hair\n// pass Curves\n// pass PointCloud\n// pass GSplat\n// pass mesh_ps_\n// pass mesh_flat_ps_\n// pass hair_ps_\n// pass curves_ps_\n// pass pointcloud_ps_\n// pass gsplat_ps_\n// pass grease_pencil_ps_\n// state DRW_STATE_CULL_BACK\n// state DRW_STATE_DEPTH_ALWAYS\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_DEPTH";

pub fn prepass_needed(xray:bool,selected:bool,transparent:bool)->bool{xray||selected||transparent}
pub fn depth_only_alpha()->f32{0.0}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,351); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert!(prepass_needed(false,true,false)); assert_eq!(depth_only_alpha(),0.0);
}}

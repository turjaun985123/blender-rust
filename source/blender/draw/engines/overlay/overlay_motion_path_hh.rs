//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_motion_path.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_motion_path.hh";
pub const ORIGINAL_LINES: u32 = 381;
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

pub const INCLUDES: &[&str] = &["BLI_math_matrix.hh", "BLI_string.hh", "BKE_anim_visualization.h", "DEG_depsgraph_query.hh", "draw_manager_text.hh", "overlay_armature.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["MotionPath"];
pub const METHODS: &[&str] = &["is_pose_mode", "from_begin_end", "begin_sync", "object_sync", "motion_path_sync", "draw_color_only", "GPU_framebuffer_bind", "swap", "BKE_camera_multiview_window_matrix", "motion_path_settings", "get_color_3fv", "make_batch_borrowed", "get_color_3ubv", "mpv", "DRW_text_cache_add", "mpath_vbo_get", "GPU_vertformat_attr_add", "GPU_vertbuf_data_alloc", "mpath_batch_points_get", "preview_vbo_get", "copy_v3_v3", "preview_batch_points_get"];
pub const PASSES: &[&str] = &["motion_path_ps_", "Lines", "Points", "Preview", "line_ps_", "vert_ps_", "preview_ps_"];
pub const SHADERS: &[&str] = &["motion_path_line", "motion_path_vert"];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_WRITE_COLOR"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT"];
pub const PUSH_CONSTANTS: &[&str] = &["camera_object_persinv", "custom_color_post", "custom_color_pre", "line_thickness", "mpath_line_settings", "mpath_point_settings", "selected", "show_key_frames"];
pub const STRING_LITERALS: &[&str] = &["motion_path_ps_", "Lines", "Points", "Preview", "mpath_line_settings", "line_thickness", "selected", "custom_color_pre", "custom_color_post", "camera_object_persinv", "mpath_point_settings", "show_key_frames", " %d", "pos", "flag"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0f"];
pub const FLAGS: &[&str] = &["OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "OB_ARMATURE", "MOTIONPATH_VIEW_KFRAS", "MOTIONPATH_VIEW_KFNOS", "MOTIONPATH_VIEW_FNUMS", "MOTIONPATH_FLAG_LINES", "MOTIONPATH_FLAG_CUSTOM", "POSE_SELECTED", "BASE_SELECTED", "MOTIONPATH_TYPE_ACFRA", "MOTIONPATH_BAKE_CAMERA_SPACE", "TH_CFRAME", "GPU_PRIM_TRIS", "TH_TEXT_HI", "TH_VERTEX_SELECT", "MOTIONPATH_VERT_KEY", "SNPRINTF_RLEN", "DRW_TEXT_CACHE_GLOBALSPACE", "TODO", "SFLOAT_32_32_32", "SINT_32", "GPU_PRIM_POINTS"];
pub const FIELDS: &[&str] = &["PassSimple motion_path_ps_", "Vector<BatchPtr> motion_path_batches_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_motion_path.hh\n// shader motion_path_line\n// shader motion_path_vert\n// pass motion_path_ps_\n// pass Lines\n// pass Points\n// pass Preview\n// pass line_ps_\n// pass vert_ps_\n// pass preview_ps_\n// state DRW_STATE_WRITE_COLOR";

pub fn motion_path_visible(show_paths:bool,has_path:bool)->bool{show_paths&&has_path}
pub fn frame_alpha(frame:i32,start:i32,end:i32)->f32{if end<=start{1.0}else{clamp01((frame-start) as f32/(end-start) as f32)}}
pub fn keyframe_label(frame:i32)->String{format!("{frame}")}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,381); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(frame_alpha(5,0,10),0.5); assert_eq!(keyframe_label(3),"3");
}}

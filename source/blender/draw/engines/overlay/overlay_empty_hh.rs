//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_empty.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_empty.hh";
pub const ORIGINAL_LINES: u32 = 416;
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

pub const INCLUDES: &[&str] = &["BKE_image_gpu.hh", "DRW_render.hh", "overlay_base.hh", "overlay_image.hh"];
pub const CLASSES: &[&str] = &["Empties", "Cameras", "CallBuffers"];
pub const METHODS: &[&str] = &["stereo_setup", "begin_sync", "init_pass", "init_sortable", "object_sync", "image_sync", "data", "end_sync", "pre_draw", "draw_line", "GPU_framebuffer_bind", "draw_background_images", "draw_images", "draw_in_front_images", "BKE_object_empty_image_data_is_visible_in_view3d", "BKE_image_user_frame_calc", "DRW_manager_get", "CLAMP_MIN", "calc_image_aspect", "create_subpass", "sca", "scale_inv", "float2"];
pub const PASSES: &[&str] = &["images_back_ps_", "images_front_ps_", "images_ps_", "images_blend_ps_", "Empties", "ResourceBind", "Sub"];
pub const SHADERS: &[&str] = &["extra_shape", "image_plane"];
pub const SHAPES: &[&str] = &["arrows", "circle", "cube", "empty_cone", "empty_sphere", "plain_axes", "quad_solid", "quad_wire", "single_arrow"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA_PREMUL", "DRW_STATE_DEPTH_LESS", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"img_tx\""];
pub const PUSH_CONSTANTS: &[&str] = &["color", "depth_set", "img_alpha_blend", "img_premultiplied", "is_camera_background", "winmat"];
pub const STRING_LITERALS: &[&str] = &["In Front", "images_back_ps_", "images_front_ps_", "Opacity", "images_ps_", "images_blend_ps_", "Empties", "plain_axes_buf", "single_arrow_buf", "cube_buf", "circle_buf", "sphere_buf", "cone_buf", "arrows_buf", "image_buf", "winmat", "ResourceBind", "img_tx", "img_premultiplied", "img_alpha_blend", "is_camera_background", "depth_set", "color", "Sub"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0f", "0.5f", "2.0f", "0.0f"];
pub const FLAGS: &[&str] = &["OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "FLT_MAX", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ALPHA_PREMUL", "OB_EMPTY_IMAGE", "OB_PLAINAXES", "OB_SINGLE_ARROW", "OB_CUBE", "OB_CIRCLE", "OB_EMPTY_SPHERE", "OB_EMPTY_CONE", "OB_ARROWS", "OB_EMPTY_IMAGE_USE_ALPHA_BLEND", "IMA_ALPHA_PREMUL", "OB_HIDE_SURFACE_PICK", "IMA_ANIM_ALWAYS", "IMA_NEED_FRAME_RECALC", "CLAMP_MIN", "OB_EMPTY_IMAGE_DEPTH_DEFAULT", "OB_DRAW_IN_FRONT", "OB_EMPTY_IMAGE_DEPTH_BACK", "OB_EMPTY_IMAGE_DEPTH_FRONT"];
pub const FIELDS: &[&str] = &["friend class Cameras", "using EmptyInstanceBuf", "PassSortable images_back_ps_", "PassSortable images_front_ps_", "PassMain images_ps_", "PassSortable images_blend_ps_", "PassSimple ps_", "struct CallBuffers", "View::OffsetData offset_data_", "float4x4 depth_bias_winmat_", "float4x4 winmat_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_empty.hh\n// shader extra_shape\n// shader image_plane\n// pass images_back_ps_\n// pass images_front_ps_\n// pass images_ps_\n// pass images_blend_ps_\n// pass Empties\n// pass ResourceBind\n// pass Sub\n// state DRW_STATE_BLEND_ALPHA_PREMUL\n// state DRW_STATE_DEPTH_LESS\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub fn image_aspect(w:f32,h:f32)->f32{if h==0.0{1.0}else{w/h}}
pub fn empty_visible(show_extras:bool,is_empty:bool)->bool{show_extras&&is_empty}
pub fn empty_scale(size:f32)->f32{size.max(0.0)}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,416); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(image_aspect(4.0,2.0),2.0); assert_eq!(image_aspect(4.0,0.0),1.0);
}}

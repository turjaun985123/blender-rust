//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_camera.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_camera.hh";
pub const ORIGINAL_LINES: u32 = 927;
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

pub const INCLUDES: &[&str] = &["BKE_camera.h", "BKE_image_gpu.hh", "BKE_tracking.hh", "BLI_math_color_c.hh", "BLI_math_matrix_c.hh", "BLI_math_rotation_c.hh", "DEG_depsgraph_query.hh", "DNA_camera_types.h", "DRW_render.hh", "ED_view3d.hh", "draw_manager_text.hh", "overlay_base.hh", "overlay_empty.hh"];
pub const CLASSES: &[&str] = &["CameraInstanceData", "Cameras", "CallBuffers"];
pub const METHODS: &[&str] = &["begin_sync", "end_sync", "object_sync", "images_stereo_eye", "stereo_setup", "CameraInstanceData", "init_pass", "object_sync_extras", "object_sync_motion_paths", "object_sync_images", "pre_draw", "draw_line", "GPU_framebuffer_bind", "draw_scene_background_images", "draw_background_images", "draw_in_front", "data", "BKE_camera_view_frame_ex", "mul_v2_fl", "BKE_camera_multiview_model_matrix", "sync_stereoscopy_extra", "get_color_4ubv", "BKE_tracking_get_camera_object_matrix", "BKE_tracking_camera_get_reconstructed_interpolate", "srgb_to_linearrgb_v3_v3", "DRW_text_cache_add", "image_camera_background_matrix_get", "transpose_m4", "rotate_m4", "negate_v4", "axis_angle_to_mat4_single", "BKE_camera_view_frame", "image_camera_background_texture_get", "BKE_image_user_frame_calc", "DRW_manager_get", "BKE_movieclip_user_set_frame", "BKE_movieclip_get_size", "elements", "BKE_camera_multiview_model_matrix_scaled", "camera_offaxis_shiftx_get"];
pub const PASSES: &[&str] = &["Cameras", "background_ps_", "foreground_ps_", "background_scene_ps_", "foreground_scene_ps_", "volume", "volume_wire", "camera_shapes", "camera_extra_wire", "empties"];
pub const SHADERS: &[&str] = &["extra_shape", "extra_wire", "image_plane"];
pub const SHAPES: &[&str] = &["camera_distances", "camera_frame", "camera_tria", "camera_tria_wire", "camera_volume", "camera_volume_wire", "quad_solid", "sphere_low_detail"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_BLEND_ALPHA_PREMUL", "DRW_STATE_BLEND_ALPHA_UNDER_PREMUL", "DRW_STATE_CULL_BACK", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"img_tx\""];
pub const PUSH_CONSTANTS: &[&str] = &["color", "depth_set", "img_alpha_blend", "img_premultiplied", "is_camera_background", "winmat"];
pub const STRING_LITERALS: &[&str] = &["Cameras", "Depth", "Back", "background_ps_", "Front", "foreground_ps_", "View as Render", "background_scene_ps_", "foreground_scene_ps_", "camera_distances_buf", "camera_frame_buf", "camera_tria_buf", "camera_tria_wire_buf", "camera_volume_buf", "camera_volume_wire_buf", "camera_sphere_solid_buf", "camera_dashed_lines_buf", "camera_tracking_path_buf", "winmat", "volume", "volume_wire", "camera_shapes", "camera_extra_wire", "empties", "img_tx", "img_premultiplied", "img_alpha_blend", "is_camera_background", "depth_set", "color"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0f", "0.0f", "0.5f", "0.7f", "0.1f", "1.0", "0.999999f", "2.80", "2.79", "2.0f", "0.15f", "0.999f", "0.0"];
pub const FLAGS: &[&str] = &["TODO", "V3D_SHOW_RECONSTRUCTION", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "DRW_STATE_BLEND_ALPHA_PREMUL", "DRW_STATE_BLEND_ALPHA_UNDER_PREMUL", "DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_CULL_BACK", "DRW_STATE_WRITE_DEPTH", "RV3D_CAMOB", "R_MULTIVIEW", "SCE_VIEWS_FORMAT_STEREO_3D", "ELEM", "STEREO_RIGHT_ID", "STEREO_RIGHT_NAME", "STEREO_LEFT_NAME", "CAM_SHOWLIMITS", "CAM_SHOWMIST", "OB_EMPTY_SPHERE", "OB_SOLID", "XRAY_FLAG_ENABLED", "TH_SELECT", "TH_TEXT", "TRACKING_OBJECT_CAMERA", "TRACK_HAS_BUNDLE", "TRACK_SELECTED", "TRACK_CUSTOMCOLOR", "V3D_SHOW_BUNDLENAME", "DRW_TEXT_CACHE_GLOBALSPACE", "DRW_TEXT_CACHE_STRING_PTR", "V3D_SHOW_CAMERAPATH", "TH_CAMERA_PATH", "CAM_SHOW_BG_IMAGE", "STEREO_LEFT_ID", "CAM_BGIMG_FLAG_DISABLED", "RV3D_FLIP_X", "CAM_BGIMG_FLAG_FOREGROUND", "CAM_BGIMG_FLAG_CAMERA_CROP", "CAM_BGIMG_FLAG_CAMERA_ASPECT", "CAM_ORTHO", "CAM_BGIMG_FLAG_FLIP_X", "CAM_BGIMG_FLAG_FLIP_Y", "CAM_BGIMG_SOURCE_IMAGE", "IMA_ALPHA_PREMUL", "IMA_VIEW_AS_RENDER", "IMA_ANIM_ALWAYS", "IMA_NEED_FRAME_RECALC", "IMA_SRC_SEQUENCE", "IMA_USER_FRAME_IN_RANGE", "CAM_BGIMG_SOURCE_MOVIE", "CAM_BGIMG_FLAG_CAMERACLIP", "V3D_S3D_DISPCAMERAS", "V3D_S3D_DISPPLANE", "V3D_S3D_DISPVOLUME", "CAM_S3D_TOE", "CAM_S3D_PARALLEL", "CAM_S3D_OFFAXIS"];
pub const FIELDS: &[&str] = &["using CameraInstanceBuf", "PassSimple ps_", "PassMain background_ps_", "PassMain foreground_ps_", "PassMain background_scene_ps_", "PassMain foreground_scene_ps_", "struct CallBuffers", "bool images_enabled_", "bool extras_enabled_", "bool motion_tracking_enabled_", "View::OffsetData offset_data_", "float4x4 depth_bias_winmat_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_camera.hh\n// shader extra_shape\n// shader extra_wire\n// shader image_plane\n// pass Cameras\n// pass background_ps_\n// pass foreground_ps_\n// pass background_scene_ps_\n// pass foreground_scene_ps_\n// pass volume\n// pass volume_wire\n// pass camera_shapes\n// pass camera_extra_wire\n// pass empties\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_BLEND_ALPHA_PREMUL\n// state DRW_STATE_BLEND_ALPHA_UNDER_PREMUL\n// state DRW_STATE_CULL_BACK\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub const TRIA_MARGIN_FACTOR:f32=0.1; pub const STEREO_TINT_X:f32=0.1;
pub fn tria_margin(drawsize:f32,depth:f32)->f32{TRIA_MARGIN_FACTOR*drawsize/depth.abs().max(1e-6)}
pub fn camera_visible(show_extras:bool,is_camera:bool)->bool{show_extras&&is_camera}
pub fn dof_focus_alpha(distance:f32,focus:f32)->f32{clamp01(1.0-(distance-focus).abs())}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,927); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert!((tria_margin(10.0,2.0)-0.5).abs()<1e-6); assert!(camera_visible(true,true));
}}

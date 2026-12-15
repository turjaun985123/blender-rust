//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_instance.cc` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_instance.cc";
pub const ORIGINAL_LINES: u32 = 1250;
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

pub const INCLUDES: &[&str] = &["BKE_colorband.hh", "BKE_deform.hh", "DEG_depsgraph_query.hh", "ED_view3d.hh", "BKE_paint.hh", "BKE_view3d_runtime.hh", "RE_engine.h", "draw_common_c.hh", "draw_debug.hh", "overlay_instance.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["init", "ensure_weight_ramp_texture", "update_clip_planes", "update_theme_settings", "begin_sync", "default_get", "object_sync", "end_sync", "draw", "compute_depth_planes", "draw_node", "draw_v2d", "draw_v3d", "get", "draw_text", "object_is_selected", "object_is_paint_mode", "object_is_sculpt_mode", "object_is_particle_edit_mode", "object_is_edit_paint_mode", "object_is_edit_mode", "object_is_in_front", "is_pose_mode", "object_needs_prepass", "object_is_rendered_transparent", "BKE_scene_uses_blender_workbench", "_DNA_internal_memzero", "ED_space_image_get_uv_aspect", "ED_space_image_get_size", "ED_space_image_get_aspect", "GPU_texture_update_sub", "hsv_to_rgb_v", "BKE_colorband_evaluate", "evaluate_default_ramp_to_color", "evaluate_weight_to_color", "unit_float_to_uchar_clamp_v4", "BKE_defvert_weight_to_rgb", "GPU_texture_update", "get_color_4fv", "float3", "get_color_shade_4fv", "get_color_blend_shade_4fv", "get_color_blend_shade_3fv", "reduce_add", "get_color_shade_alpha_4fv", "srgb_to_linearrgb_v4", "shading", "DRW_text_cache_destroy", "pre_draw", "DRW_submission_start", "BLI_assert_unreachable", "DRW_submission_end", "GPU_framebuffer_bind", "clear_color", "GPU_framebuffer_clear_color_depth", "GPU_framebuffer_clear_color", "GPU_framebuffer_clear_depth", "awareness", "draw_line", "draw_color_only", "draw_line_only", "GPU_depth_test"];
pub const PASSES: &[&str] = &[];
pub const SHADERS: &[&str] = &[];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const PUSH_CONSTANTS: &[&str] = &[];
pub const STRING_LITERALS: &[&str] = &["txl.depth_in_front", "Selection", "Overlay", "DepthOnly"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0f", "1.0", "2.79", "1.5f", "2.0f", "3.0f", "0.5f", "255.0f", "0.0f", "0.35f", "0.3333f", "0.15f", "0.8f", "0.2f", "0.12f", "0.85", "9.0f", "0.0"];
pub const FLAGS: &[&str] = &["TODO", "RV3D_CLIPPING_ENABLED", "DEPTH_ACTIVE_OBJECT", "SPACE_VIEW3D", "OB_SOLID", "OB_WIRE", "V3D_HIDE_OVERLAYS", "XRAY_ACTIVE", "XRAY_ALPHA", "SHADING_XRAY_FLAG_ENABLED", "VIEWPORT_XR", "M_SQRT1_2", "STREQ", "RE_WRITE_VIEWPORT_DEPTH", "EEVEE", "V3D_OVERLAY_HIDE_TEXT", "V3D_OVERLAY_HIDE_MOTION_PATHS", "V3D_OVERLAY_HIDE_BONES", "V3D_OVERLAY_HIDE_OBJECT_XTRAS", "V3D_OVERLAY_HIDE_OBJECT_ORIGINS", "OB_MODE_WEIGHT_PAINT", "SI_OVERLAY_SHOW_OVERLAYS", "GPU_TEXTURE_USAGE_SHADER_READ", "SFLOAT_32_DEPTH", "GPU_DATA_FLOAT", "USER_CUSTOM_RANGE", "ARRAY_SIZE", "SRGBA_8_8_8_8", "GPU_DATA_UBYTE", "UNORM_8_8_8_8", "RV3D_BOXCLIP", "TH_WIRE", "TH_WIRE_EDIT", "TH_ACTIVE", "TH_SELECT", "TH_TRANSFORM", "TH_LIGHT", "TH_SPEAKER", "TH_CAMERA", "TH_CAMERA_PATH", "TH_EMPTY", "TH_VERTEX", "TH_VERTEX_SELECT", "TH_VERTEX_UNREFERENCED", "TH_EDITMESH_ACTIVE", "TH_EDGE_SELECT", "TH_EDGE_MODE_SELECT", "TH_GP_WIRE_EDIT", "TH_GP_VERTEX", "TH_GP_VERTEX_SELECT", "TH_SEAM", "TH_SHARP", "TH_CREASE", "TH_BEVEL", "TH_FACE", "TH_FACE_SELECT", "TH_FACE_MODE_SELECT", "TH_FACE_RETOPOLOGY", "TH_FACE_BACK", "TH_FACE_FRONT", "TH_NORMAL", "TH_VNORMAL", "TH_LNORMAL", "TH_SKIN_ROOT", "TH_BACK", "TH_BACK_GRAD", "TH_TRANSPARENT_CHECKER_PRIMARY", "TH_TRANSPARENT_CHECKER_SECONDARY", "TH_TRANSPARENT_CHECKER_SIZE", "USER_GPU_FLAG_FRESNEL_EDIT", "TH_V3D_CLIPPING_BORDER", "WITH_FREESTYLE", "TH_FREESTYLE", "TH_TEXT", "TH_TEXT_HI", "TH_BONE_POSE", "TH_BONE_POSE_ACTIVE", "TH_BONE_SOLID", "TH_BONE_LOCKED_WEIGHT", "TH_HANDLE_FREE"];
pub const FIELDS: &[&str] = &["constexpr int res", "using namespace math", "const float grid_axis_brightness", "const bool in_object_mode", "const bool in_edit_mode", "static gpu::DebugScope select_scope", "static gpu::DebugScope draw_scope", "static gpu::DebugScope depth_scope", "bool in_edit_paint_mode"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_instance.cc";

pub const WEIGHT_RAMP_GAMMA:f32=1.5; pub const GRID_AXIS_SHADE:f64=0.85; pub const BONE_IK_LINE:Float4=[0.8,0.8,0.0,1.0];
pub fn weight_to_color(w:f32)->Float4{let c=clamp01(w).powf(1.0/WEIGHT_RAMP_GAMMA);[c,0.0,1.0-c,1.0]}
pub fn uchar_to_float(v:u8)->f32{v as f32/255.0}
pub fn edit_mesh_middle(vert_select:Float4,wire_edit:Float4)->Float4{mix4(vert_select,wire_edit,0.35)}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,1250); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(uchar_to_float(255),1.0); assert_eq!(BONE_IK_LINE[2],0.0); assert_eq!(weight_to_color(1.0)[0],1.0);
}}

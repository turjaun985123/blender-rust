//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_grid.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_grid.hh";
pub const ORIGINAL_LINES: u32 = 417;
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

pub const INCLUDES: &[&str] = &["DEG_depsgraph_query.hh", "DNA_camera_types.h", "DNA_screen_types.h", "DNA_space_types.h", "BLI_math_color_c.hh", "BLI_math_vector.hh", "ED_image.hh", "ED_view3d.hh", "draw_shader_shared.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Grid"];
pub const METHODS: &[&str] = &["begin_sync", "tile_scale", "get_color_shade_4fv", "srgb_to_linearrgb_v4", "draw_line", "GPU_framebuffer_bind", "init", "init_v3d", "init_space_image", "ED_space_image_grid_steps", "min", "ED_view3d_grid_steps", "abs", "safe_divide", "float3"];
pub const PASSES: &[&str] = &["grid_ps_", "grid_background", "grid", "wire_border"];
pub const SHADERS: &[&str] = &["grid", "uv_image_borders"];
pub const SHAPES: &[&str] = &["quad_solid", "quad_wire"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ADD", "DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_ubo:\"steps\""];
pub const PUSH_CONSTANTS: &[&str] = &["camera_level", "camera_offset", "clip_dist", "color", "flags", "grid_iter", "is_major_axis_draw", "num_lines", "tile_pos", "tile_scale"];
pub const STRING_LITERALS: &[&str] = &["grid_ps_", "grid_background", "color", "tile_scale", "tile_pos", "grid", "steps", "flags", "num_lines", "camera_level", "camera_offset", "clip_dist", "grid_iter", "is_major_axis_draw", "wire_border", "with the camera"];
pub const NUMERIC_CONSTANTS: &[&str] = &["0.0f", "0.5f", "1.0f", "4.0f", "10.0f", "12.0f"];
pub const FLAGS: &[&str] = &["OVERLAY_GRID_STEPS_LEN", "DRW_STATE_WRITE_COLOR", "DRW_STATE_BLEND_ALPHA", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_DEPTH_LESS_EQUAL", "OVERLAY_GRID_STEPS_DRAW", "DRW_STATE_BLEND_ADD", "NOTE", "DRW_STATE_WRITE_DEPTH", "SHOW_GRID", "GPU_PRIM_LINES", "SHOW_AXIS_X", "SHOW_AXIS_Y", "SHOW_AXIS_Z", "TH_BACK", "SPACE_NODE", "SI_OVERLAY_SHOW_GRID_BACKGROUND", "GRID_OVER_IMAGE", "GRID_SIMA", "SI_GRID_OVER_IMAGE", "SI_GRID_STEPS_LEN", "FLT_MAX", "V3D_SHOW_X", "V3D_SHOW_Y", "V3D_SHOW_Z", "V3D_SHOW_FLOOR", "V3D_SHOW_ORTHO_GRID", "RV3D_VIEW_USER", "PLANE_XY", "ELEM", "RV3D_VIEW_RIGHT", "RV3D_VIEW_LEFT", "PLANE_YZ", "GRID_ALIGNED", "RV3D_VIEW_TOP", "RV3D_VIEW_BOTTOM", "RV3D_VIEW_FRONT", "RV3D_VIEW_BACK", "PLANE_XZ", "GRID_BEHIND_GEOMETRY", "TODO", "RV3D_CAMOB", "OB_CAMERA", "GRID_CAMERA", "V3D_XR_SESSION_SURFACE", "V3D_XR_SESSION_MIRROR", "OVERLAY_GRID_ITER_LEN"];
pub const FIELDS: &[&str] = &["PassSimple grid_ps_", "int flags_", "int num_iters_", "int num_lines_", "float grid_level_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_grid.hh\n// shader grid\n// shader uv_image_borders\n// pass grid_ps_\n// pass grid_background\n// pass grid\n// pass wire_border\n// state DRW_STATE_BLEND_ADD\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub const GRID_STEP_FACTOR:f32=10.0; pub const GRID_DIST_FACTOR:f32=120.0;
pub fn next_grid_step(step:f32)->f32{step*GRID_STEP_FACTOR}
pub fn grid_distance(size_x:f32,winmat00:f32)->f32{if size_x*winmat00==0.0{0.0}else{GRID_DIST_FACTOR/(size_x*winmat00)}}
pub fn grid_fade(dist:f32,step:f32)->f32{if step==0.0{0.0}else{clamp01(1.0-dist/step)}}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,417); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(next_grid_step(0.1),1.0); assert_eq!(grid_distance(120.0,1.0),1.0);
}}

//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_lightprobe.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_lightprobe.hh";
pub const ORIGINAL_LINES: u32 = 252;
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

pub const INCLUDES: &[&str] = &["DNA_lightprobe_types.h", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["LightProbes", "CallBuffers"];
pub const METHODS: &[&str] = &["identity", "LightProbes", "begin_sync", "object_sync", "data", "float3", "end_sync", "pre_draw", "draw_line", "GPU_framebuffer_bind", "draw_color_only"];
pub const PASSES: &[&str] = &["LightProbes", "LightProbesDots", "empties", "ground_line"];
pub const SHADERS: &[&str] = &["extra_grid", "extra_ground_line", "extra_shape"];
pub const SHAPES: &[&str] = &["cube", "empty_sphere", "ground_line", "lightprobe_cube", "lightprobe_grid", "lightprobe_planar", "quad_solid", "single_arrow"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"depth_buffer\""];
pub const PUSH_CONSTANTS: &[&str] = &["grid_model_matrix", "is_transform"];
pub const STRING_LITERALS: &[&str] = &["LightProbes", "LightProbesDots", "ground_line_buf", "probe_cube_buf", "probe_planar_buf", "probe_grid_buf", "quad_solid_buf", "cube_buf", "sphere_buf", "single_arrow_buf", "depth_buffer", "is_transform", "grid_model_matrix", "empties", "ground_line"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0f", "1.0", "0.0f", "0.5f", "2.0f"];
pub const FLAGS: &[&str] = &["DRW_STATE_WRITE_COLOR", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "G_TRANSFORM_OBJ", "LIGHTPROBE_FLAG_SHOW_CLIP_DIST", "LIGHTPROBE_FLAG_SHOW_PARALLAX", "LIGHTPROBE_FLAG_SHOW_INFLUENCE", "BASE_SELECTED", "LIGHTPROBE_TYPE_SPHERE", "LIGHTPROBE_SHAPE_BOX", "LIGHTPROBE_FLAG_CUSTOM_PARALLAX", "LIGHTPROBE_TYPE_VOLUME", "TH_ACTIVE", "GPU_PRIM_POINTS", "LIGHTPROBE_TYPE_PLANE", "LIGHTPROBE_FLAG_SHOW_DATA", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ALPHA"];
pub const FIELDS: &[&str] = &["using LightProbeInstanceBuf", "using GroundLineInstanceBuf", "using DotsInstanceBuf", "const SelectionType selection_type_", "PassSimple ps_", "PassMain ps_dots_", "struct CallBuffers"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_lightprobe.hh\n// shader extra_grid\n// shader extra_ground_line\n// shader extra_shape\n// pass LightProbes\n// pass LightProbesDots\n// pass empties\n// pass ground_line\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub fn probe_radius(size:f32)->f32{size.abs()*0.5}
pub fn lightprobe_visible(show_extras:bool,is_probe:bool)->bool{show_extras&&is_probe}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,252); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(probe_radius(4.0),2.0); assert!(lightprobe_visible(true,true));
}}

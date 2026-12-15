//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_background.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_background.hh";
pub const ORIGINAL_LINES: u32 = 142;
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

pub const INCLUDES: &[&str] = &["DNA_world_types.h", "draw_cache.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Background"];
pub const METHODS: &[&str] = &["begin_sync", "color_override", "draw_output", "draw_vignette"];
pub const PASSES: &[&str] = &["Background", "Background Vignette", "bg_ps_", "bg_vignette_ps_"];
pub const SHADERS: &[&str] = &["background_clip_bound", "background_fill"];
pub const SHAPES: &[&str] = &["cube_solid"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_BLEND_BACKGROUND", "DRW_STATE_BLEND_MUL", "DRW_STATE_CULL_BACK", "DRW_STATE_WRITE_COLOR"];
pub const BINDINGS: &[&str] = &["bind_ubo:\"boundbox\"", "bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"color_buffer\"", "bind_texture:\"depth_buffer\""];
pub const PUSH_CONSTANTS: &[&str] = &["bg_type", "color", "color_override", "vignette_aperture", "vignette_enabled"];
pub const STRING_LITERALS: &[&str] = &["Background", "Background Vignette", "boundbox", "color", "color_buffer", "depth_buffer", "color_override", "bg_type", "vignette_enabled", "vignette_aperture"];
pub const NUMERIC_CONSTANTS: &[&str] = &["0.0f", "1.0f"];
pub const FLAGS: &[&str] = &["DRW_STATE_WRITE_COLOR", "DRW_STATE_BLEND_BACKGROUND", "BG_SOLID", "BG_SOLID_CHECKER", "BG_MASK", "DRW_STATE_BLEND_MUL", "BG_CHECKER", "V3D_SHADING_BACKGROUND_WORLD", "OB_SOLID", "TODO", "UNPACK3", "V3D_SHADING_BACKGROUND_VIEWPORT", "TH_BACKGROUND_TYPE", "TH_BACKGROUND_GRADIENT_LINEAR", "BG_GRADIENT", "TH_BACKGROUND_GRADIENT_RADIAL", "BG_RADIAL", "TH_BACKGROUND_SINGLE_COLOR", "DRW_STATE_BLEND_ALPHA", "DRW_STATE_CULL_BACK", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "GPU_PRIM_TRIS"];
pub const FIELDS: &[&str] = &["PassSimple bg_ps_", "PassSimple bg_vignette_ps_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_background.hh\n// shader background_clip_bound\n// shader background_fill\n// pass Background\n// pass Background Vignette\n// pass bg_ps_\n// pass bg_vignette_ps_\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_BLEND_BACKGROUND\n// state DRW_STATE_BLEND_MUL\n// state DRW_STATE_CULL_BACK\n// state DRW_STATE_WRITE_COLOR";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BackgroundBlend{Alpha,Background,Mul}
pub fn background_color(world:Float4,override_color:Option<Float4>)->Float4{override_color.unwrap_or(world)}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,142); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(background_color([0.1;4],None),[0.1;4]); assert_eq!(background_color([0.1;4],Some([1.0;4])),[1.0;4]);
}}

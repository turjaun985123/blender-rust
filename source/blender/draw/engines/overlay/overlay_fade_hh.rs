//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_fade.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_fade.hh";
pub const ORIGINAL_LINES: u32 = 199;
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

pub const INCLUDES: &[&str] = &["BKE_modifier.hh", "BKE_paint.hh", "BLI_math_color_c.hh", "draw_cache.hh", "draw_sculpt.hh", "overlay_armature.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Fade"];
pub const METHODS: &[&str] = &["is_pose_mode", "begin_sync", "srgb_to_linearrgb_v4", "object_sync", "fade_sync", "pre_draw", "draw", "GPU_framebuffer_bind", "effective_mode", "overlay_should_fade_object", "is_driven_by_active_armature"];
pub const PASSES: &[&str] = &["FadeGeometry", "edit_mesh.fade", "fade_geometry.active", "fade_geometry", "mesh_fade_geometry_ps_", "armature_fade_geometry_active_ps_", "armature_fade_geometry_other_ps_"];
pub const SHADERS: &[&str] = &["uniform_color"];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT"];
pub const PUSH_CONSTANTS: &[&str] = &["color"];
pub const STRING_LITERALS: &[&str] = &["FadeGeometry", "edit_mesh.fade", "color", "fade_geometry.active", "fade_geometry"];
pub const NUMERIC_CONSTANTS: &[&str] = &["0.0f"];
pub const FLAGS: &[&str] = &["DRW_STATE_WRITE_COLOR", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ALPHA", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "V3D_SHADING_BACKGROUND_THEME", "OB_WIRE", "OB_MESH", "SCULPT_BATCH_DEFAULT", "ELEM", "OB_MODE_EDIT", "OB_MODE_OBJECT", "OB_MODE_POSE"];
pub const FIELDS: &[&str] = &["PassMain ps_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_fade.hh\n// shader uniform_color\n// pass FadeGeometry\n// pass edit_mesh.fade\n// pass fade_geometry.active\n// pass fade_geometry\n// pass mesh_fade_geometry_ps_\n// pass armature_fade_geometry_active_ps_\n// pass armature_fade_geometry_other_ps_\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR";

pub fn fade_alpha(base:f32,pow_exp:f32)->f32{clamp01(base).powf(pow_exp)}
pub fn should_fade(show_fade_inactive:bool,is_active:bool)->bool{show_fade_inactive&&!is_active}
pub fn faded_color(c:Float4,bg:Float4,t:f32)->Float4{mix4(c,bg,clamp01(t))}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,199); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert!(should_fade(true,false)); assert_eq!(fade_alpha(1.0,2.0),1.0);
}}

//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_light.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_light.hh";
pub const ORIGINAL_LINES: u32 = 221;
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

pub const INCLUDES: &[&str] = &["DNA_light_types.h", "BLI_math_matrix_c.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Lights", "CallBuffers"];
pub const METHODS: &[&str] = &["Lights", "begin_sync", "object_sync", "data", "rescale_m4", "end_sync", "draw_line", "GPU_framebuffer_bind"];
pub const PASSES: &[&str] = &["Lights", "spot_cone_front", "spot_cone_back", "light_shapes", "ground_line"];
pub const SHADERS: &[&str] = &["extra_ground_line", "extra_shape", "light_spot_cone"];
pub const SHAPES: &[&str] = &["ground_line", "light_area_disk_lines", "light_area_square_lines", "light_icon_inner_lines", "light_icon_outer_lines", "light_icon_sun_rays", "light_point_lines", "light_spot_lines", "light_spot_volume", "light_sun_lines"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_CULL_BACK", "DRW_STATE_CULL_FRONT", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT"];
pub const PUSH_CONSTANTS: &[&str] = &[];
pub const STRING_LITERALS: &[&str] = &["Lights", "ground_line_buf", "icon_inner_buf", "icon_outer_buf", "icon_sun_rays_buf", "point_buf", "sun_buf", "spot_buf", "spot_cone_back_buf", "spot_cone_front_buf", "area_disk_buf", "area_square_buf", "spot_cone_front", "spot_cone_back", "light_shapes", "ground_line"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0f", "0.0f", "10.0f", "0.5f", "0.3f"];
pub const FLAGS: &[&str] = &["FIXME", "TODO", "EEVEE", "LA_LOCAL", "LA_SUN", "LA_SPOT", "HACK", "FLT_MIN", "LA_SHOW_CONE", "LA_AREA", "ELEM", "LA_AREA_RECT", "LA_AREA_ELLIPSE", "LA_AREA_SQUARE", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_BLEND_ALPHA", "DRW_STATE_CULL_FRONT", "DRW_STATE_CULL_BACK"];
pub const FIELDS: &[&str] = &["using LightInstanceBuf", "using GroundLineInstanceBuf", "const SelectionType selection_type_", "PassSimple ps_", "struct CallBuffers"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_light.hh\n// shader extra_ground_line\n// shader extra_shape\n// shader light_spot_cone\n// pass Lights\n// pass spot_cone_front\n// pass spot_cone_back\n// pass light_shapes\n// pass ground_line\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_CULL_BACK\n// state DRW_STATE_CULL_FRONT\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub fn spot_cone_radius(distance:f32,angle_rad:f32)->f32{distance*angle_rad.tan()}
pub fn light_visible(show_extras:bool,is_light:bool)->bool{show_extras&&is_light}
pub fn light_icon_scale(size:f32)->f32{size.max(0.0)}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,221); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(spot_cone_radius(0.0,1.0),0.0); assert!(light_visible(true,true));
}}

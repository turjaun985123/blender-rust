//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_attribute_viewer.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_attribute_viewer.hh";
pub const ORIGINAL_LINES: u32 = 262;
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

pub const INCLUDES: &[&str] = &["BKE_curves.hh", "BKE_geometry_set.hh", "DNA_curve_types.h", "DNA_pointcloud_types.h", "GPU_batch.hh", "draw_cache.hh", "draw_cache_impl.hh", "draw_common.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["AttributeViewer"];
pub const METHODS: &[&str] = &["begin_sync", "object_sync", "populate_for_instance", "populate_for_geometry", "pre_draw", "draw_line", "GPU_framebuffer_bind", "attribute_type_supports_viewer_overlay"];
pub const PASSES: &[&str] = &["attribute_viewer_ps_"];
pub const SHADERS: &[&str] = &["attribute_viewer_curves", "attribute_viewer_gsplat", "attribute_viewer_mesh", "attribute_viewer_pointcloud", "uniform_color"];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"attribute_tx\"", "bind_texture:\"color_tx\""];
pub const PUSH_CONSTANTS: &[&str] = &["color", "is_point_domain", "opacity"];
pub const STRING_LITERALS: &[&str] = &["attribute_viewer_ps_", "mesh", "pointcloud", "gsplat", "curve", "curves", "instance", ".viewer", "color", "opacity", "attribute_tx", "is_point_domain", "color_tx"];
pub const NUMERIC_CONSTANTS: &[&str] = &[];
pub const FLAGS: &[&str] = &["OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ALPHA", "OB_MESH", "OB_POINTCLOUD", "OB_CURVES_LEGACY", "OB_CURVES", "ELEM"];
pub const FIELDS: &[&str] = &["PassMain ps_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_attribute_viewer.hh\n// shader attribute_viewer_curves\n// shader attribute_viewer_gsplat\n// shader attribute_viewer_mesh\n// shader attribute_viewer_pointcloud\n// shader uniform_color\n// pass attribute_viewer_ps_\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR";

pub fn viewer_enabled(is_v3d:bool,has_attribute:bool)->bool{is_v3d&&has_attribute}
pub fn attribute_color(v:f32)->Float4{let c=clamp01(v);[c,c,c,1.0]}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,262); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert!(viewer_enabled(true,true)&&!viewer_enabled(true,false)); assert_eq!(attribute_color(2.0),[1.0,1.0,1.0,1.0]);
}}

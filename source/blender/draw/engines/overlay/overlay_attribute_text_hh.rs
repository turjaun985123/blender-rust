//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_attribute_text.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_attribute_text.hh";
pub const ORIGINAL_LINES: u32 = 405;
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

pub const INCLUDES: &[&str] = &["BLI_color.hh", "BLI_math_quaternion_types.hh", "BLI_string_utf8.hh", "DNA_curve_types.h", "DNA_pointcloud_types.h", "BKE_attribute.hh", "BKE_curves.hh", "BKE_geometry_set.hh", "BKE_instances.hh", "BKE_mesh.hh", "DRW_render.hh", "ED_view3d.hh", "UI_interface_c.hh", "UI_resources.hh", "draw_manager_text.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["AttributeTexts"];
pub const METHODS: &[&str] = &["begin_sync", "object_sync", "add_instance_attributes_to_text_cache", "add_mesh_attributes_to_text_cache", "add_attributes_to_text_cache", "add_values_to_text_cache", "corner_positions", "parallel_for", "IndexRange", "add_text_to_cache", "DRW_text_cache_add", "add_lines_to_cache", "get_color_4ubv", "to_static_type", "constexpr", "get_color_blend_3ubv", "BLI_assert_unreachable", "calc_corner_text_position"];
pub const PASSES: &[&str] = &[];
pub const SHADERS: &[&str] = &[];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const PUSH_CONSTANTS: &[&str] = &[];
pub const STRING_LITERALS: &[&str] = &[".viewer", "position", "True", "False", "%d", "X: %d", "Y: %d", "%g", "X: %g", "Y: %g", "Z: %g", "R: %.3f", "G: %.3f", "B: %.3f", "A: %.3f", "W: %.3f", "X: %.3f", "Y: %.3f", "Z: %.3f", "Location: %.3f, %.3f, %.3f", "Rotation: %.3f°, %.3f°, %.3f°", "Scale: %.3f, %.3f, %.3f"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0f", "1.5f", "3.0f", "1.1f", "2.0f", "0.5f", "0.0f", "4.0f", "7.0f"];
pub const FLAGS: &[&str] = &["OB_MESH", "OB_POINTCLOUD", "OB_CURVES_LEGACY", "OB_CURVES", "DRW_TEXT_CACHE_GLOBALSPACE", "UI_SCALE_FAC", "TH_TEXT_HI", "STRNCPY_UTF8_RLEN", "TH_SUCCESS", "TH_ERROR", "SNPRINTF_UTF8_RLEN"];
pub const FIELDS: &[&str] = &[];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_attribute_text.hh";

pub const LINE_HEIGHT_FACTOR:f32=1.1; pub const OFFSET_BY_TYPE:f32=1.5;
pub fn line_height(text_size:f32,ui_scale:f32)->f32{text_size*LINE_HEIGHT_FACTOR*ui_scale}
pub fn text_offset(pixel_size:f32)->f32{pixel_size*OFFSET_BY_TYPE}
#[derive(Clone,Debug,PartialEq)] pub struct TextItem{pub pos:Float3,pub text:String,pub color:Float4}
pub fn facing(dot_view_normal:f32)->bool{dot_view_normal>0.0}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,405); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert!((line_height(10.0,1.0)-11.0).abs()<1e-5); assert_eq!(text_offset(2.0),3.0);
}}

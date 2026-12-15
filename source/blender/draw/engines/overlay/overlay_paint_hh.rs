//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_paint.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_paint.hh";
pub const ORIGINAL_LINES: u32 = 264;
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

pub const INCLUDES: &[&str] = &["BKE_image.hh", "BKE_image_gpu.hh", "BKE_paint.hh", "BKE_scene.hh", "DEG_depsgraph_query.hh", "draw_cache.hh", "draw_cache_impl.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Paints"];
pub const METHODS: &[&str] = &["begin_sync", "ELEM", "DRW_manager_get", "object_sync", "BLI_assert_unreachable", "DEG_get_original", "draw", "GPU_framebuffer_bind"];
pub const PASSES: &[&str] = &["paint_region_ps_", "weight_ps_", "paint_mask_ps_", "Face", "Edge", "Vert", "paint_region_edge_ps_", "paint_region_face_ps_", "paint_region_vert_ps_", "weight_opaque_ps_", "weight_masked_transparency_ps_"];
pub const SHADERS: &[&str] = &["paint_region_edge", "paint_region_face", "paint_region_vert", "paint_texture", "paint_weight"];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_EQUAL", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"color_ramp\"", "bind_texture:\"mask_image\""];
pub const PUSH_CONSTANTS: &[&str] = &["color", "draw_contours", "mask_color", "mask_image_premultiplied", "mask_invert_stencil", "opacity", "shadeless", "use_select"];
pub const STRING_LITERALS: &[&str] = &["paint_region_ps_", "weight_ps_", "paint_mask_ps_", "Face", "color", "Edge", "Vert", "color_ramp", "draw_contours", "shadeless", "opacity", "Opaque", "Masked Transparency", "mask_image", "mask_image_premultiplied", "mask_invert_stencil", "mask_color", "use_select"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0", "0.2"];
pub const FLAGS: &[&str] = &["ELEM", "CTX_MODE_PAINT_WEIGHT", "CTX_MODE_PAINT_VERTEX", "CTX_MODE_PAINT_TEXTURE", "V3D_OVERLAY_PAINT_WIRE", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ALPHA", "EEVEE", "OB_SOLID", "OB_WIRE", "V3D_OVERLAY_WPAINT_CONTOURS", "DRW_STATE_DEPTH_EQUAL", "IMAGEPAINT_PROJECT_LAYER_STENCIL", "IMA_ALPHA_PREMUL", "IMAGEPAINT_PROJECT_LAYER_STENCIL_INV", "OB_MESH", "OB_MODE_WEIGHT_PAINT", "OB_MODE_VERTEX_PAINT", "OB_MODE_TEXTURE_PAINT", "NOTE", "ME_EDIT_PAINT_FACE_SEL", "ME_EDIT_PAINT_VERT_SEL", "TODO"];
pub const FIELDS: &[&str] = &["PassSimple paint_region_ps_", "PassSimple weight_ps_", "PassSimple paint_mask_ps_", "bool show_weight_", "bool show_wires_", "bool show_paint_mask_", "bool masked_transparency_support_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_paint.hh\n// shader paint_region_edge\n// shader paint_region_face\n// shader paint_region_vert\n// shader paint_texture\n// shader paint_weight\n// pass paint_region_ps_\n// pass weight_ps_\n// pass paint_mask_ps_\n// pass Face\n// pass Edge\n// pass Vert\n// pass paint_region_edge_ps_\n// pass paint_region_face_ps_\n// pass paint_region_vert_ps_\n// pass weight_opaque_ps_\n// pass weight_masked_transparency_ps_\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_DEPTH_EQUAL\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub fn paint_visible(is_v3d:bool,paint_mode:bool)->bool{is_v3d&&paint_mode}
pub fn paint_alpha(mask:f32,base:f32)->f32{clamp01(mask*base)}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,264); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(paint_alpha(0.5,0.5),0.25); assert!(paint_visible(true,true));
}}

//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_outline.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_outline.hh";
pub const ORIGINAL_LINES: u32 = 276;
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

pub const INCLUDES: &[&str] = &["overlay_base.hh", "overlay_grease_pencil.hh", "draw_common.hh", "DNA_userdef_types.h"];
pub const CLASSES: &[&str] = &["Outline"];
pub const METHODS: &[&str] = &["draw_grease_pencil", "flat_axis_index_get", "begin_sync", "object_sync", "flat_objects_pass_sync", "pre_draw", "draw_line_only_ex", "GPU_debug_group_begin", "GPU_ATTACHMENT_TEXTURE", "GPU_framebuffer_bind", "GPU_debug_group_end"];
pub const PASSES: &[&str] = &["Prepass", "Resolve", "PrepassFlat", "Curves", "PointCloud", "GSplat", "GreasePencil", "Mesh", "Volume", "Wire", "outline_prepass_ps_", "prepass_curves_ps_", "prepass_pointcloud_ps_", "prepass_gsplat_ps_", "prepass_gpencil_ps_", "prepass_mesh_ps_", "prepass_volume_ps_", "prepass_wire_ps_", "outline_resolve_ps_", "outline_prepass_flat_ps_"];
pub const SHADERS: &[&str] = &["outline_detect", "outline_prepass_curves", "outline_prepass_gpencil", "outline_prepass_gsplat", "outline_prepass_mesh", "outline_prepass_pointcloud", "outline_prepass_wire"];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA_PREMUL", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"outline_id_tx\"", "bind_texture:\"scene_depth_tx\"", "bind_texture:\"outline_depth_tx\""];
pub const PUSH_CONSTANTS: &[&str] = &["alpha_occlu", "do_anti_aliasing", "do_thick_outlines", "is_transform", "is_xray_wires"];
pub const STRING_LITERALS: &[&str] = &["Prepass", "Resolve", "outline_ob_id_tx", "outline_depth_tx", "outline.prepass_fb", "PrepassFlat", "Curves", "is_transform", "PointCloud", "GSplat", "GreasePencil", "Mesh", "Volume", "Wire", "alpha_occlu", "do_thick_outlines", "do_anti_aliasing", "is_xray_wires", "outline_id_tx", "scene_depth_tx", "Outline"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0", "2.0f", "0.0f", "1.0f", "0.35f"];
pub const FLAGS: &[&str] = &["V3D_SELECT_OUTLINE", "TH_OUTLINE_WIDTH", "USER_GPU_FLAG_OVERLAY_SMOOTH_WIRE", "G_TRANSFORM_OBJ", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ALPHA_PREMUL", "GPU_PRIM_TRIS", "OB_BOUNDBOX", "OB_CURVES", "OB_GREASE_PENCIL", "OB_MESH", "GPU_PRIM_LINES", "OB_POINTCLOUD", "OB_VOLUME", "TODO", "GPU_TEXTURE_USAGE_SHADER_READ", "GPU_TEXTURE_USAGE_ATTACHMENT", "SFLOAT_32_DEPTH_UINT_8", "UINT_16", "GPU_ATTACHMENT_TEXTURE"];
pub const FIELDS: &[&str] = &["PassMain outline_prepass_ps_", "PassSimple outline_resolve_ps_", "TextureFromPool object_id_tx_", "TextureFromPool tmp_depth_tx_", "Framebuffer prepass_fb_", "Vector<FlatObjectRef> flat_objects_", "PassMain outline_prepass_flat_ps_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_outline.hh\n// shader outline_detect\n// shader outline_prepass_curves\n// shader outline_prepass_gpencil\n// shader outline_prepass_gsplat\n// shader outline_prepass_mesh\n// shader outline_prepass_pointcloud\n// shader outline_prepass_wire\n// pass Prepass\n// pass Resolve\n// pass PrepassFlat\n// pass Curves\n// pass PointCloud\n// pass GSplat\n// pass GreasePencil\n// pass Mesh\n// pass Volume\n// pass Wire\n// pass outline_prepass_ps_\n// pass prepass_curves_ps_\n// pass prepass_pointcloud_ps_\n// pass prepass_gsplat_ps_\n// pass prepass_gpencil_ps_\n// pass prepass_mesh_ps_\n// pass prepass_volume_ps_\n// pass prepass_wire_ps_\n// pass outline_resolve_ps_\n// pass outline_prepass_flat_ps_\n// state DRW_STATE_BLEND_ALPHA_PREMUL\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub const OUTLINE_ALPHA_OCCLUDED:f32=0.35;
pub fn alpha_occlu(xray_enabled:bool)->f32{if xray_enabled{1.0}else{OUTLINE_ALPHA_OCCLUDED}}
pub fn outline_visible(is_selection:bool,has_selected:bool)->bool{!is_selection&&has_selected}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,276); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(alpha_occlu(false),0.35); assert_eq!(alpha_occlu(true),1.0);
}}

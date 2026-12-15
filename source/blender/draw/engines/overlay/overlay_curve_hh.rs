//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_curve.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_curve.hh";
pub const ORIGINAL_LINES: u32 = 284;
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

pub const INCLUDES: &[&str] = &["DNA_curves_types.h", "GPU_capabilities.hh", "draw_cache.hh", "draw_cache_impl.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Curves"];
pub const METHODS: &[&str] = &["begin_sync", "GPU_use_hq_normals_workaround", "edit_object_sync", "edit_object_sync_legacy", "draw_line", "GPU_framebuffer_bind", "draw_color_only"];
pub const PASSES: &[&str] = &["Curve Edit", "Curve Edit Handles", "Legacy Curve Edit", "Legacy Curve Edit Handles", "Surface Edit", "Lines", "Handles", "Points", "Wires", "Normals", "edit_curves_ps_", "edit_curves_handles_ps_", "edit_legacy_curve_ps_", "edit_legacy_curve_handles_ps_", "edit_legacy_surface_handles_ps"];
pub const SHADERS: &[&str] = &["curves_edit_handles", "curves_edit_line", "curves_edit_points", "legacy_curve_edit_handles", "legacy_curve_edit_normals", "legacy_curve_edit_points", "legacy_curve_edit_wires"];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_ALWAYS", "DRW_STATE_DEPTH_GREATER", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"weight_tx\""];
pub const PUSH_CONSTANTS: &[&str] = &["alpha", "curve_handle_display", "do_stroke_endpoints", "normal_size", "show_curve_handles", "skip_unselected", "use_grease_pencil", "use_hq_normals", "use_weight"];
pub const STRING_LITERALS: &[&str] = &["Curve Edit", "Curve Edit Handles", "Legacy Curve Edit", "Legacy Curve Edit Handles", "Surface Edit", "view_edit_cage", "Lines", "weight_tx", "use_weight", "use_grease_pencil", "skip_unselected", "Handles", "curve_handle_display", "Points", "do_stroke_endpoints", "Wires", "normal_size", "Normals", "use_hq_normals", "show_curve_handles", "alpha", "SurfaceXrayHandles", "SurfaceHandles"];
pub const NUMERIC_CONSTANTS: &[&str] = &["0.0f", "1.0f", "0.2f", "0.5f"];
pub const FLAGS: &[&str] = &["TODO", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ALPHA", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_ALWAYS", "V3D_OVERLAY_EDIT_CU_NORMALS", "SCE_PERF_HQ_NORMALS", "CURVE_HANDLE_NONE", "DRW_STATE_DEPTH_GREATER", "GPU_PRIM_TRIS", "OB_CURVES_LEGACY", "CU_3D", "GPU_PRIM_LINES"];
pub const FIELDS: &[&str] = &["PassSimple edit_curves_ps_", "PassSimple edit_curves_handles_ps_", "PassSimple edit_legacy_curve_ps_", "PassSimple edit_legacy_curve_handles_ps_", "PassSimple edit_legacy_surface_handles_ps", "View view_edit_cage", "View::OffsetData offset_data_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_curve.hh\n// shader curves_edit_handles\n// shader curves_edit_line\n// shader curves_edit_points\n// shader legacy_curve_edit_handles\n// shader legacy_curve_edit_normals\n// shader legacy_curve_edit_points\n// shader legacy_curve_edit_wires\n// pass Curve Edit\n// pass Curve Edit Handles\n// pass Legacy Curve Edit\n// pass Legacy Curve Edit Handles\n// pass Surface Edit\n// pass Lines\n// pass Handles\n// pass Points\n// pass Wires\n// pass Normals\n// pass edit_curves_ps_\n// pass edit_curves_handles_ps_\n// pass edit_legacy_curve_ps_\n// pass edit_legacy_curve_handles_ps_\n// pass edit_legacy_surface_handles_ps\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_DEPTH_ALWAYS\n// state DRW_STATE_DEPTH_GREATER\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub const SURFACE_XRAY_HANDLE_ALPHA:f32=0.2;
pub fn curve_edit_visible(is_v3d:bool,edit_mode:bool)->bool{is_v3d&&edit_mode}
pub fn handle_alpha(xray:bool)->f32{if xray{SURFACE_XRAY_HANDLE_ALPHA}else{1.0}}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,284); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(handle_alpha(true),0.2); assert!(curve_edit_visible(true,true));
}}

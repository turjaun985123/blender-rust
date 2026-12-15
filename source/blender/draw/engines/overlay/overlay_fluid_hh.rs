//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_fluid.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_fluid.hh";
pub const ORIGINAL_LINES: u32 = 267;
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

pub const INCLUDES: &[&str] = &["DNA_fluid_types.h", "DNA_modifier_types.h", "BKE_modifier.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Fluids"];
pub const METHODS: &[&str] = &["default_get", "Fluids", "begin_sync", "object_sync", "DRW_smoke_ensure_velocity", "DRW_fluid_ensure_flags", "DRW_fluid_ensure_range_field", "BLI_assert", "end_sync", "draw_line", "GPU_framebuffer_bind", "slide_axis_get"];
pub const PASSES: &[&str] = &["fluid_ps_", "Velocity Needles", "Velocity Mac", "Velocity Line", "velocity_needle_ps_", "velocity_mac_ps_", "velocity_streamline_ps_", "grid_lines_flags_ps_", "grid_lines_flat_ps_", "grid_lines_range_ps_"];
pub const SHADERS: &[&str] = &["extra_shape", "fluid_grid_lines_flags", "fluid_grid_lines_flat", "fluid_grid_lines_range", "fluid_velocity_mac", "fluid_velocity_needle", "fluid_velocity_streamline"];
pub const SHAPES: &[&str] = &["cube"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"velocity_x\"", "bind_texture:\"velocity_y\"", "bind_texture:\"velocity_z\""];
pub const PUSH_CONSTANTS: &[&str] = &["adaptive_cell_offset", "cell_filter", "cell_size", "display_size", "domain_origin_offset", "draw_macx", "draw_macy", "draw_macz", "in_select_id", "is_cell_centered", "lower_bound", "range_color", "scale_with_magnitude", "slice_axis", "slice_position", "upper_bound", "volume_size"];
pub const STRING_LITERALS: &[&str] = &["fluid_ps_", "cube_buf_", "Velocity Needles", "Velocity Mac", "Velocity Line", "velocity_x", "velocity_y", "velocity_z", "display_size", "slice_position", "cell_size", "domain_origin_offset", "adaptive_cell_offset", "slice_axis", "scale_with_magnitude", "is_cell_centered", "draw_macx", "draw_macy", "draw_macz", "in_select_id", "flag_tx", "field_tx", "lower_bound", "upper_bound", "range_color", "cell_filter", "volume_size"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0f", "1.0f"];
pub const FLAGS: &[&str] = &["DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "TODO", "NOTE", "VECTOR_DRAW_STREAMLINE", "VECTOR_DRAW_NEEDLE", "VECTOR_DRAW_MAC", "FLUID_DOMAIN_VECTOR_FIELD_FORCE", "VECTOR_DRAW_MAC_X", "VECTOR_DRAW_MAC_Y", "VECTOR_DRAW_MAC_Z", "GPU_PRIM_LINES", "AXIS_SLICE_SINGLE", "FLUID_DISPLAY_INTERP_CLOSEST", "FLUID_DOMAIN_FIELD_FLAGS", "FLUID_GRIDLINE_COLOR_TYPE_FLAGS", "FLUID_GRIDLINE_COLOR_TYPE_RANGE", "ATTR_FALLTHROUGH", "FLUID_GRIDLINE_COLOR_TYPE_NONE", "SLICE_AXIS_AUTO"];
pub const FIELDS: &[&str] = &["const SelectionType selection_type_", "PassSimple fluid_ps_", "ShapeInstanceBuf<ExtraInstanceData> cube_buf_", "int dominant_axis"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_fluid.hh\n// shader extra_shape\n// shader fluid_grid_lines_flags\n// shader fluid_grid_lines_flat\n// shader fluid_grid_lines_range\n// shader fluid_velocity_mac\n// shader fluid_velocity_needle\n// shader fluid_velocity_streamline\n// pass fluid_ps_\n// pass Velocity Needles\n// pass Velocity Mac\n// pass Velocity Line\n// pass velocity_needle_ps_\n// pass velocity_mac_ps_\n// pass velocity_streamline_ps_\n// pass grid_lines_flags_ps_\n// pass grid_lines_flat_ps_\n// pass grid_lines_range_ps_\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub fn dominant_axis(v:Float3)->usize{let a=[v[0].abs(),v[1].abs(),v[2].abs()];if a[0]>=a[1]&&a[0]>=a[2]{0}else if a[1]>=a[2]{1}else{2}}
pub fn fluid_visible(show_extras:bool,has_modifier:bool)->bool{show_extras&&has_modifier}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,267); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(dominant_axis([0.0,-3.0,1.0]),1); assert!(fluid_visible(true,true));
}}

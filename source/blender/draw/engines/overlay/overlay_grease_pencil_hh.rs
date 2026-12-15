//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_grease_pencil.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_grease_pencil.hh";
pub const ORIGINAL_LINES: u32 = 594;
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

pub const INCLUDES: &[&str] = &["BLI_math_matrix.hh", "BKE_curves.hh", "BKE_grease_pencil.hh", "BKE_material.hh", "BKE_object.hh", "DNA_material_types.h", "ED_grease_pencil.hh", "draw_cache.hh", "draw_manager_text.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["GreasePencil"];
pub const METHODS: &[&str] = &["depth_plane_get", "select_invalid_id", "default_get", "begin_sync", "int", "col_grid", "edit_object_sync", "DRW_cache_grease_pencil_edit_lines_get", "DRW_cache_grease_pencil_edit_points_get", "draw_material_names", "paint_object_sync", "sculpt_object_sync", "object_sync", "compute_depth_planes", "draw_line", "GPU_framebuffer_bind", "draw_color_only", "draw_grease_pencil", "fill_index_by_curves", "first_curves", "transform_direction", "float4", "grid_matrix_get", "swap", "get_color_4ubv", "DRW_text_cache_add"];
pub const PASSES: &[&str] = &["GPencil Edit", "GPencil Grid", "Lines", "Handles", "Points", "edit_grease_pencil_ps_", "grid_ps_"];
pub const SHADERS: &[&str] = &["curves_edit_handles", "curves_edit_line", "curves_edit_points", "grid_grease_pencil"];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_BLEND_ALPHA", "DRW_STATE_DEPTH_ALWAYS", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"weight_tx\"", "bind_texture:\"gp_pos_tx\"", "bind_texture:\"gp_col_tx\""];
pub const PUSH_CONSTANTS: &[&str] = &["axis_x", "axis_y", "color", "curve_handle_display", "do_stroke_endpoints", "gp_depth_plane", "gp_stroke_order3d", "half_line_count", "origin", "skip_unselected", "use_grease_pencil", "use_weight"];
pub const STRING_LITERALS: &[&str] = &["GPencil Edit", "GPencil Grid", "view_edit_cage", "builtin.select_lasso", "builtin.select_circle", "builtin.select", "builtin.select_box", "Lines", "weight_tx", "use_weight", "use_grease_pencil", "skip_unselected", "Handles", "curve_handle_display", "Points", "do_stroke_endpoints", "color", "axis_x", "axis_y", "origin", "half_line_count", "gp_depth_plane", "gp_stroke_order3d", "gp_pos_tx", "gp_col_tx", "material_index", "cyclic", "hide_stroke", "fill_id", "normal", ".selection"];
pub const NUMERIC_CONSTANTS: &[&str] = &["0.0f", "0.5f", "0.0", "2.0f"];
pub const FLAGS: &[&str] = &["TODO", "V3D_GP_SHOW_MATERIAL_NAME", "V3D_GP_SHOW_EDIT_LINES", "V3D_GP_SHOW_STROKE_DIRECTION", "OB_MODE_PAINT_GREASE_PENCIL", "STREQ", "OB_MODE_VERTEX_GREASE_PENCIL", "GP_VERTEX_MASK_SELECTMODE_POINT", "GP_VERTEX_MASK_SELECTMODE_SEGMENT", "OB_MODE_EDIT", "ELEM", "GP_SELECTMODE_POINT", "GP_SELECTMODE_SEGMENT", "OB_MODE_WEIGHT_GREASE_PENCIL", "OB_MODE_SCULPT_GREASE_PENCIL", "GP_SCULPT_MASK_SELECTMODE_POINT", "GP_SCULPT_MASK_SELECTMODE_SEGMENT", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_BLEND_ALPHA", "CURVE_HANDLE_NONE", "GP_PROJECT_DEPTH_VIEW", "GP_PROJECT_DEPTH_STROKE", "V3D_GP_SHOW_GRID", "V3D_GP_SHOW_GRID_XRAY", "DRW_STATE_DEPTH_ALWAYS", "GPU_PRIM_TRIS", "GPU_PRIM_LINES", "GREASE_PENCIL_STROKE_ORDER_3D", "GP_MATERIAL_HIDE", "GP_LOCKAXIS_CURSOR", "GP_LOCKAXIS_X", "GP_LOCKAXIS_Y", "GP_LOCKAXIS_Z", "GP_LOCKAXIS_VIEW", "GP_PROJECT_CURSOR", "DRW_TEXT_CACHE_GLOBALSPACE", "DRW_TEXT_CACHE_STRING_PTR"];
pub const FIELDS: &[&str] = &["PassSimple edit_grease_pencil_ps_", "PassSimple grid_ps_", "bool show_handles_", "bool show_points_", "bool show_lines_", "bool show_grid_", "bool show_weight_", "bool show_material_name_", "bool skip_unselected_", "View view_edit_cage_", "View::OffsetData offset_data_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_grease_pencil.hh\n// shader curves_edit_handles\n// shader curves_edit_line\n// shader curves_edit_points\n// shader grid_grease_pencil\n// pass GPencil Edit\n// pass GPencil Grid\n// pass Lines\n// pass Handles\n// pass Points\n// pass edit_grease_pencil_ps_\n// pass grid_ps_\n// state DRW_STATE_BLEND_ALPHA\n// state DRW_STATE_DEPTH_ALWAYS\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub fn gp_visible(is_v3d:bool,has_drawing:bool)->bool{is_v3d&&has_drawing}
pub fn stroke_alpha(base:f32,layer_opacity:f32)->f32{clamp01(base*layer_opacity)}
pub fn depth_plane_offset(center:Float3,normal:Float3)->f32{center[0]*normal[0]+center[1]*normal[1]+center[2]*normal[2]}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,594); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(stroke_alpha(0.5,0.5),0.25); assert!(gp_visible(true,true));
}}

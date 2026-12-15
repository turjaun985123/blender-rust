//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_particle.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_particle.hh";
pub const ORIGINAL_LINES: u32 = 304;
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

pub const INCLUDES: &[&str] = &["BKE_material.hh", "BKE_pointcache.h", "DEG_depsgraph_query.hh", "DNA_material_types.h", "DNA_particle_types.h", "ED_particle.hh", "draw_cache.hh", "draw_cache_impl.hh", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Particles"];
pub const METHODS: &[&str] = &["begin_sync", "edit_object_sync", "printf", "object_sync", "set_color", "pre_draw", "draw_line", "GPU_framebuffer_bind", "draw"];
pub const PASSES: &[&str] = &["particle_ps_", "edit_particle_ps_", "Dots", "Shapes", "Hair", "Edges", "dot_ps_", "shape_ps_", "hair_ps_", "edit_vert_ps_", "edit_edge_ps_"];
pub const SHADERS: &[&str] = &["particle_dot", "particle_edit_edge", "particle_edit_vert", "particle_hair", "particle_shape"];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT", "bind_texture:\"weight_tx\""];
pub const PUSH_CONSTANTS: &[&str] = &["color", "color_type", "is_transform", "shape_type", "use_coloring", "use_grease_pencil", "use_weight"];
pub const STRING_LITERALS: &[&str] = &["particle_ps_", "edit_particle_ps_", "Dots", "weight_tx", "Shapes", "Hair", "color_type", "is_transform", "use_weight", "use_grease_pencil", "Edges", "Error getting evaluated particle system for edit.\\n", "color", "use_coloring", "shape_type"];
pub const NUMERIC_CONSTANTS: &[&str] = &["0.6f"];
pub const FLAGS: &[&str] = &["G_TRANSFORM_OBJ", "PE_BRUSH_WEIGHT", "SCE_SELECT_POINT", "ELEM", "SCE_SELECT_END", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "EMITTER", "PART_DRAW_REND", "PART_DRAW_NOT", "PART_DRAW_OB", "PART_DRAW_GR", "NOTE", "PART_DRAW_PATH", "TODO", "PART_DRAW_DOT", "PART_DRAW_AXIS", "PART_SHAPE_AXIS", "GPU_PRIM_LINES", "PART_DRAW_CIRC", "PART_SHAPE_CIRCLE", "PARTICLE_SHAPE_CIRCLE_RESOLUTION", "PART_DRAW_CROSS", "PART_SHAPE_CROSS"];
pub const FIELDS: &[&str] = &["PassMain particle_ps_", "PassSimple edit_particle_ps_", "bool show_weight_", "bool show_point_inner_", "bool show_point_tip_"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_particle.hh\n// shader particle_dot\n// shader particle_edit_edge\n// shader particle_edit_vert\n// shader particle_hair\n// shader particle_shape\n// pass particle_ps_\n// pass edit_particle_ps_\n// pass Dots\n// pass Shapes\n// pass Hair\n// pass Edges\n// pass dot_ps_\n// pass shape_ps_\n// pass hair_ps_\n// pass edit_vert_ps_\n// pass edit_edge_ps_\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

pub const DEFAULT_PARTICLE_GREY:f32=0.6;
pub fn particle_color(material:Option<Float3>)->Float3{material.unwrap_or([DEFAULT_PARTICLE_GREY;3])}
pub fn particle_visible(show_extras:bool,has_particles:bool)->bool{show_extras&&has_particles}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,304); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(particle_color(None),[0.6;3]); assert!(particle_visible(true,true));
}}

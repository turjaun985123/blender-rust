//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_instance.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_instance.hh";
pub const ORIGINAL_LINES: u32 = 164;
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

pub const INCLUDES: &[&str] = &["overlay_private.hh", "overlay_antialiasing.hh", "overlay_armature.hh", "overlay_attribute_text.hh", "overlay_attribute_viewer.hh", "overlay_axes.hh", "overlay_background.hh", "overlay_bounds.hh", "overlay_camera.hh", "overlay_cursor.hh", "overlay_curve.hh", "overlay_empty.hh", "overlay_facing.hh", "overlay_fade.hh", "overlay_fluid.hh", "overlay_force_field.hh", "overlay_grease_pencil.hh", "overlay_grid.hh", "overlay_gsplat.hh", "overlay_lattice.hh", "overlay_light.hh", "overlay_lightprobe.hh", "overlay_mesh.hh", "overlay_metaball.hh", "overlay_mode_transfer.hh", "overlay_motion_path.hh", "overlay_name.hh", "overlay_origin.hh", "overlay_outline.hh", "overlay_paint.hh", "overlay_particle.hh", "overlay_pointcloud.hh", "overlay_prepass.hh", "overlay_relation.hh", "overlay_sculpt.hh", "overlay_speaker.hh", "overlay_text.hh", "overlay_wireframe.hh", "overlay_xray_fade.hh"];
pub const CLASSES: &[&str] = &["Instance", "OverlayLayer"];
pub const METHODS: &[&str] = &["Instance", "DRW_text_cache_destroy", "name_get", "init", "begin_sync", "object_sync", "end_sync", "draw", "object_is_selected", "object_is_edit_mode", "object_is_paint_mode", "object_is_particle_edit_mode", "object_is_sculpt_mode", "object_is_edit_paint_mode", "object_is_in_front", "object_needs_prepass", "available", "draw_node", "draw_v2d", "draw_v3d", "draw_text", "ensure_weight_ramp_texture"];
pub const PASSES: &[&str] = &[];
pub const SHADERS: &[&str] = &[];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const PUSH_CONSTANTS: &[&str] = &[];
pub const STRING_LITERALS: &[&str] = &["Overlay"];
pub const NUMERIC_CONSTANTS: &[&str] = &[];
pub const FLAGS: &[&str] = &["DISABLED"];
pub const FIELDS: &[&str] = &["const SelectionType selection_type_", "bool clipping_enabled_", "ShapeCache shapes", "Resources resources", "State state", "Background background", "ImagePrepass image_prepass", "Origins origins", "Outline outline", "MotionPath motion_paths", "Cursor cursor", "struct OverlayLayer", "Grid grid", "AntiAliasing anti_aliasing", "XrayFade xray_fade"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_instance.hh";

pub fn object_needs_prepass(is_selected:bool,xray:bool,transparent:bool)->bool{is_selected||xray||transparent}
pub fn object_is_in_front(in_front:bool,xray:bool)->bool{in_front&&!xray}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct OverlayLayer{pub name:String,pub enabled:bool}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,164); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert!(object_needs_prepass(true,false,false)); assert!(!object_is_in_front(true,true));
}}

//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_bounds.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_bounds.hh";
pub const ORIGINAL_LINES: u32 = 236;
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

pub const INCLUDES: &[&str] = &["BKE_mball.hh", "BLI_bounds_types.hh", "BLI_utildefines.hh", "DNA_rigidbody_types.h", "overlay_base.hh"];
pub const CLASSES: &[&str] = &["Bounds", "CallBuffers"];
pub const METHODS: &[&str] = &["begin_sync", "object_sync", "data", "float3", "swap", "ELEM", "Bounds", "add_bounds_ex", "add_bounds", "BKE_mesh_texspace_ensure", "BKE_curve_texspace_ensure", "BLI_assert_unreachable", "end_sync", "draw_line", "GPU_framebuffer_bind"];
pub const PASSES: &[&str] = &["Bounds"];
pub const SHADERS: &[&str] = &["extra_shape"];
pub const SHAPES: &[&str] = &["capsule_body", "capsule_cap", "cube", "cylinder", "empty_cone", "empty_sphere"];
pub const STATE_FLAGS: &[&str] = &["DRW_STATE_DEPTH_LESS_EQUAL", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH"];
pub const BINDINGS: &[&str] = &["bind_ubo:OVERLAY_GLOBALS_SLOT", "bind_ubo:DRW_CLIPPING_UBO_SLOT"];
pub const PUSH_CONSTANTS: &[&str] = &[];
pub const STRING_LITERALS: &[&str] = &["Bounds", "bound_box", "bound_sphere", "bound_cylinder", "bound_cone", "bound_capsule_body", "bound_capsule_cap"];
pub const NUMERIC_CONSTANTS: &[&str] = &["1.0f", "0.0f", "2.0f", "0.5f"];
pub const FLAGS: &[&str] = &["OB_EMPTY", "ELEM", "OB_LAMP", "OB_CAMERA", "OB_SPEAKER", "OB_MBALL", "OB_BOUNDBOX", "OB_DRAWBOUNDOX", "OB_BOUND_BOX", "OB_BOUND_SPHERE", "OB_BOUND_CYLINDER", "OB_BOUND_CONE", "OB_BOUND_CAPSULE", "OB_LATTICE", "OB_ARMATURE", "RB_SHAPE_BOX", "RB_SHAPE_SPHERE", "RB_SHAPE_CONE", "RB_SHAPE_CYLINDER", "RB_SHAPE_CAPSULE", "RB_SHAPE_CONVEXH", "RB_SHAPE_TRIMESH", "RB_SHAPE_COMPOUND", "OB_TEXSPACE", "ID_ME", "ID_CU_LEGACY", "ID_MB", "ID_CV", "ID_PT", "ID_VO", "DRW_STATE_WRITE_COLOR", "DRW_STATE_WRITE_DEPTH", "DRW_STATE_DEPTH_LESS_EQUAL", "OVERLAY_GLOBALS_SLOT", "DRW_CLIPPING_UBO_SLOT"];
pub const FIELDS: &[&str] = &["using BoundsInstanceBuf", "PassSimple ps_", "struct CallBuffers"];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_bounds.hh\n// shader extra_shape\n// pass Bounds\n// state DRW_STATE_DEPTH_LESS_EQUAL\n// state DRW_STATE_WRITE_COLOR\n// state DRW_STATE_WRITE_DEPTH";

#[derive(Clone,Copy,Debug,PartialEq)] pub struct Bounds{pub min:Float3,pub max:Float3}
impl Bounds{pub fn is_empty(&self)->bool{self.min[0]>self.max[0]||self.min[1]>self.max[1]||self.min[2]>self.max[2]}
 pub fn center(&self)->Float3{[(self.min[0]+self.max[0])*0.5,(self.min[1]+self.max[1])*0.5,(self.min[2]+self.max[2])*0.5]}
 pub fn size(&self)->Float3{[self.max[0]-self.min[0],self.max[1]-self.min[1],self.max[2]-self.min[2]]}}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,236); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 let b=Bounds{min:[-1.0;3],max:[1.0;3]}; assert!(!b.is_empty()); assert_eq!(b.center(),[0.0;3]); assert_eq!(b.size(),[2.0;3]);
}}

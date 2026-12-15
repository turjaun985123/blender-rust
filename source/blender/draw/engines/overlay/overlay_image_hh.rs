//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_image.hh` (write-only conversion, commit 7d892b4e).
//! Overlay pass/state/shader tables and logic over stand-ins; CPU mirror of the gating/colour/geometry decisions. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_image.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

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

pub const INCLUDES: &[&str] = &["DNA_scene_types.h", "BKE_image.hh"];
pub const CLASSES: &[&str] = &["Images"];
pub const METHODS: &[&str] = &["images_stereo_eye", "eStereoViews", "stereo_setup", "BKE_image_multiview_index"];
pub const PASSES: &[&str] = &[];
pub const SHADERS: &[&str] = &[];
pub const SHAPES: &[&str] = &[];
pub const STATE_FLAGS: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const PUSH_CONSTANTS: &[&str] = &[];
pub const STRING_LITERALS: &[&str] = &[];
pub const NUMERIC_CONSTANTS: &[&str] = &[];
pub const FLAGS: &[&str] = &["R_MULTIVIEW", "STEREO_LEFT_ID", "STEREO_3D_ID", "IMA_SHOW_STEREO"];
pub const FIELDS: &[&str] = &[];
pub const SHADER_SOURCE: &str = "// re-expressed equivalent (not verbatim): overlay_image.hh";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum StereoEye{Left,Right}
pub fn images_stereo_eye(multiview:bool,stereo_camera:Option<StereoEye>,multiview_eye:StereoEye)->StereoEye{
 if !multiview{return StereoEye::Left;} if let Some(e)=stereo_camera{return e;} multiview_eye}
pub fn stereo_flag(is_stereo:bool,flag:u32,show_stereo_bit:u32)->u32{if is_stereo{flag|show_stereo_bit}else{flag&!show_stereo_bit}}

#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_and_logic(){
 assert_eq!(ORIGINAL_LINES,49); assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
 assert_eq!(smoothstep(0.0,1.0,0.5),0.5); assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
 let mut p=PassStandIn::new("p"); p.state_set(STATE_FLAGS); p.draw(); assert_eq!(p.draw_calls,1);
 assert_eq!(images_stereo_eye(false,Some(StereoEye::Right),StereoEye::Right),StereoEye::Left); assert_eq!(images_stereo_eye(true,None,StereoEye::Right),StereoEye::Right); assert_eq!(stereo_flag(false,0b11,0b10),0b01);
}}

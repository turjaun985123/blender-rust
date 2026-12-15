//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_deferred_tile_classify.bsl.hh";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "fragment with subpass input of gbuffer header: classify pixel by closure count plus transmission bit, either exporting stencil reference or discarding per current-bit fallback pass";

pub type Vec2=[f32;2]; pub type Vec3=[f32;3]; pub type Vec4=[f32;4];
pub type IVec2=[i32;2]; pub type UVec2=[u32;2]; pub type UVec3=[u32;3];
pub fn saturate(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn dot3(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn len3(a:Vec3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Vec3)->Vec3{let l=len3(a);if l>1e-8{scale3(a,1.0/l)}else{[0.0,0.0,1.0]}}
pub fn clamp3(a:Vec3,lo:f32,hi:f32)->Vec3{[a[0].clamp(lo,hi),a[1].clamp(lo,hi),a[2].clamp(lo,hi)]}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Binding{pub slot:u32,pub kind:&'static str,pub name:&'static str,pub format:&'static str}
pub const fn binding(slot:u32,kind:&'static str,name:&'static str,format:&'static str)->Binding{Binding{slot,kind,name,format}}

pub const TRANSMISSION_BIT:i32=1<<2;
#[derive(Clone,Copy,Debug)]
pub struct TileClassification{pub use_stencil_ref_out:bool,pub current_bit:i32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ClassifyOutcome{StencilRef(i32),Keep,Discard}
pub fn fullscreen_vert(vert_id:i32)->Vec4{
 let v=vert_id.rem_euclid(3);[((v&1)<<2) as f32-1.0,((v&2)<<1) as f32-1.0,0.0,1.0]}
/// Classification value: closure count in low bits, transmission flag bit 2.
pub fn classification(closure_count:i32,has_transmission:bool)->i32{
 closure_count|(if has_transmission{TRANSMISSION_BIT}else{0})}
pub fn classify_tiles(srt:&TileClassification,closure_count:i32,has_transmission:bool)->ClassifyOutcome{
 let value=classification(closure_count,has_transmission);
 if srt.use_stencil_ref_out{ClassifyOutcome::StencilRef(value)}
 else if (srt.current_bit&value)==0{ClassifyOutcome::Discard}else{ClassifyOutcome::Keep}}
pub const PIPELINES:&[&str]=&["eevee_deferred_tile_classify (stencil export)",
 "eevee_deferred_tile_classify_fallback (bit-by-bit discard)"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn stencil_value(){let s=TileClassification{use_stencil_ref_out:true,current_bit:0};
  assert_eq!(classify_tiles(&s,2,true),ClassifyOutcome::StencilRef(6));}
 #[test] fn fallback_discards(){let s=TileClassification{use_stencil_ref_out:false,current_bit:1};
  assert_eq!(classify_tiles(&s,2,false),ClassifyOutcome::Discard);
  assert_eq!(classify_tiles(&s,3,false),ClassifyOutcome::Keep);}}

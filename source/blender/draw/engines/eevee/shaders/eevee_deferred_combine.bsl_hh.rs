//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_deferred_combine.bsl.hh";
pub const ORIGINAL_LINES: u32 = 329;
pub const STATUS: &str = "written-partial: closure re-evaluation for transmission/thin-film exit colour and radiance feedback history simplified";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "fragment: fullscreen combine reading gbuffer layers, direct radiance array and three indirect radiance textures, summing per-closure contributions into radiance plus feedback image";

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

pub const BINDINGS:&[Binding]=&[
 binding(2,"usampler2d_array","direct_radiance_txs","uint"),
 binding(4,"sampler2d","indirect_radiance_1_tx","float"),
 binding(5,"sampler2d","indirect_radiance_2_tx","float"),
 binding(6,"sampler2d","indirect_radiance_3_tx","float"),
 binding(5,"image_read_write","radiance_feedback_img","SFLOAT_16_16_16_16")];
#[derive(Clone,Copy,Debug,Default)]
pub struct CombineVertOut{pub screen_uv:Vec2}
pub fn combine_vert(vert_id:i32)->(Vec4,CombineVertOut){
 let v=vert_id.rem_euclid(3);let x=((v&1)<<2) as f32-1.0;let y=((v&2)<<1) as f32-1.0;
 ([x,y,0.0,1.0],CombineVertOut{screen_uv:[x*0.5+0.5,y*0.5+0.5]})}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ClosureKind{Diffuse,Reflection,Refraction,Translucent,ThinRefraction,Sheen,Subsurface}
impl ClosureKind{
 pub fn is_transmission(self)->bool{matches!(self,ClosureKind::Refraction|ClosureKind::ThinRefraction)}
 /// Indirect texture index (0..3) feeding this closure, if any.
 pub fn indirect_slot(self)->Option<usize>{match self{
  ClosureKind::Diffuse|ClosureKind::Subsurface|ClosureKind::Translucent=>Some(0),
  ClosureKind::Reflection|ClosureKind::Sheen=>Some(1),
  ClosureKind::Refraction|ClosureKind::ThinRefraction=>Some(2)}}
}
#[derive(Clone,Copy,Debug)]
pub struct ClosureLayer{pub kind:ClosureKind,pub color:Vec3,pub weight:f32}
#[derive(Clone,Copy,Debug,Default)]
pub struct CombineFragOut{pub radiance:Vec4}
/// Sum direct + indirect per layer. Thin surfaces (zero thickness) let
/// transmitted light exit tinted by closure colour; thick refraction uses
/// the stored indirect term as-is.
pub fn combine_frag(layers:&[ClosureLayer],direct:&[Vec3],indirect:&[Vec3;3],is_thin:bool)->CombineFragOut{
 let mut total=[0.0;3];
 for (i,layer) in layers.iter().enumerate(){
  let d=direct.get(i).copied().unwrap_or([0.0;3]);
  let ind=layer.kind.indirect_slot().map(|s|indirect[s]).unwrap_or([0.0;3]);
  let exit=if is_thin&&(layer.kind.is_transmission()||layer.kind==ClosureKind::Translucent){
    [ind[0]*layer.color[0],ind[1]*layer.color[1],ind[2]*layer.color[2]]}else{ind};
  total=add3(total,scale3(add3(d,exit),layer.weight));}
 CombineFragOut{radiance:[total[0],total[1],total[2],1.0]}}
/// Feedback for next-frame ray tracing: previous radiance damped toward new.
pub fn radiance_feedback(previous:Vec3,new:Vec3,blend:f32)->Vec3{mix3(previous,new,saturate(blend))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn sums_layers(){let l=[ClosureLayer{kind:ClosureKind::Diffuse,color:[1.0;3],weight:1.0}];
  let o=combine_frag(&l,&[[1.0,0.0,0.0]],&[[0.0,2.0,0.0],[0.0;3],[0.0;3]],false);
  assert_eq!(o.radiance,[1.0,2.0,0.0,1.0]);}
 #[test] fn thin_tints_exit(){let l=[ClosureLayer{kind:ClosureKind::ThinRefraction,color:[0.5,1.0,1.0],weight:1.0}];
  let o=combine_frag(&l,&[[0.0;3]],&[[0.0;3],[0.0;3],[2.0,2.0,2.0]],true);
  assert_eq!(o.radiance[0],1.0);}}

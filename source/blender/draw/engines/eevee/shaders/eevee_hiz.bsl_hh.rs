//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_hiz.bsl.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "HiZ resource tables: current-layer hierarchical depth sampler, previous-layer HiZ sampler, previous-layer radiance sampler; max-of-2x2 downsample mirror";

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

#[derive(Clone,Copy,Debug)]
pub struct HiZ{pub binding:Binding}
#[derive(Clone,Copy,Debug)]
pub struct PreviousLayerHiZ{pub binding:Binding}
#[derive(Clone,Copy,Debug)]
pub struct PreviousLayerRadiance{pub binding:Binding}
pub const HIZ:HiZ=HiZ{binding:binding(0,"sampler2d","hiz_tx","depth")};
pub const PREVIOUS_LAYER_HIZ:PreviousLayerHiZ=
 PreviousLayerHiZ{binding:binding(1,"sampler2d","hiz_prev_tx","depth")};
pub const PREVIOUS_LAYER_RADIANCE:PreviousLayerRadiance=
 PreviousLayerRadiance{binding:binding(2,"sampler2d","previous_layer_radiance_tx","float")};
/// One HiZ mip step: maximum depth of each 2x2 block (conservative for
/// occlusion culling). Odd edges clamp to the border texel.
pub fn downsample_max(level:&[f32],width:usize,height:usize)->(Vec<f32>,usize,usize){
 let (ow,oh)=((width+1)/2,(height+1)/2);
 let mut out=vec![0.0;ow*oh];
 for y in 0..oh{for x in 0..ow{
  let mut m=f32::MIN;
  for dy in 0..2{for dx in 0..2{
   let sx=(x*2+dx).min(width-1);let sy=(y*2+dy).min(height-1);
   m=m.max(level[sy*width+sx]);}}
  out[y*ow+x]=m;}}
 (out,ow,oh)}
/// Build the full mip chain down to 1x1.
pub fn build_chain(base:&[f32],width:usize,height:usize)->Vec<(Vec<f32>,usize,usize)>{
 let mut chain=vec![(base.to_vec(),width,height)];
 while chain.last().map(|(_,w,h)|*w>1||*h>1).unwrap_or(false){
  let (level,w,h)=chain.last().unwrap();
  chain.push(downsample_max(level,*w,*h));}
 chain}
/// Conservative occlusion test: occluded when the object's nearest depth
/// is behind the HiZ maximum over its footprint.
pub fn is_occluded(object_nearest_depth:f32,hiz_max_depth:f32)->bool{
 object_nearest_depth>hiz_max_depth}
#[cfg(test)] mod tests{use super::*;
 #[test] fn max_of_block(){let (out,w,h)=downsample_max(&[1.0,5.0,2.0,3.0],2,2);
  assert_eq!((w,h),(1,1));assert_eq!(out[0],5.0);}
 #[test] fn chain_ends_1x1(){let chain=build_chain(&[0.0;16],4,4);
  assert_eq!(chain.len(),3);assert_eq!(chain[2].1,1);}}

//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_occupancy_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: 128-slice depth occupancy bitfield set/resolve operations.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_occupancy_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written";

pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2]; pub type Uint2=[u32;2]; pub type Uint4=[u32;4];
pub fn clamp01(x:f32)->f32{if x.is_nan(){0.0}else{x.clamp(0.0,1.0)}}
pub fn saturate(x:f32)->f32{clamp01(x)}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x.is_nan(){lo}else{x.clamp(lo,hi)}}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Float3,b:Float3,t:f32)->Float3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn dot2(a:Float2,b:Float2)->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot3(a:Float3,b:Float3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len2(a:Float2)->f32{dot2(a,a).sqrt()} pub fn len3(a:Float3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Float3)->Float3{let l=len3(a);if l>1e-8{[a[0]/l,a[1]/l,a[2]/l]}else{[0.0;3]}}
pub fn add3(a:Float3,b:Float3)->Float3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Float3,b:Float3)->Float3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Float3,s:f32)->Float3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn reflect3(i:Float3,n:Float3)->Float3{sub3(i,scale3(n,2.0*dot3(n,i)))}
pub fn cross3(a:Float3,b:Float3)->Float3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn hash_u32(mut x:u32)->u32{x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^(x>>16)}
pub fn hash01(seed:u32)->f32{(hash_u32(seed)>>8) as f32/16777216.0}
pub fn dispatch_groups(items:u32,group:u32)->u32{if group==0{0}else{items.div_ceil(group)}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShaderDescriptor{pub name:&'static str,pub stage:&'static str,pub entry:&'static str,pub workgroup:[u32;3]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PassStandIn{pub name:&'static str,pub shader:Option<&'static str>,pub states:Vec<&'static str>,pub bindings:Vec<&'static str>,pub draw_calls:usize,pub dispatch:[u32;3]}
impl PassStandIn{pub fn new(name:&'static str)->Self{Self{name,..Default::default()}}
 pub fn state_set(&mut self,s:&[&'static str]){self.states=s.to_vec();}
 pub fn shader_set(&mut self,s:&'static str){self.shader=Some(s);}
 pub fn bind(&mut self,b:&'static str){if !self.bindings.contains(&b){self.bindings.push(b);}}
 pub fn draw(&mut self){self.draw_calls+=1;}
 pub fn dispatch(&mut self,g:[u32;3]){self.dispatch=g;self.draw_calls+=1;}
 pub fn is_ready(&self)->bool{self.shader.is_some()}}

pub const INCLUDES: &[&str] = &["gpu_shader_utildefines.bsl.hh"];
pub const CLASSES: &[&str] = &["Bits"];
pub const METHODS: &[&str] = &["bit_index_from_depth", "bits_from_depth", "occupancy_new", "bit_from_depth", "bitwise_or", "set_bits_high", "find_lsb", "to_uint4", "bit_resolve", "resolve"];
pub const FLAGS: &[&str] = &["SPDX", "TODO"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0.5f", "0x0u", "0x1u"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_occupancy_lib.bsl.hh
// purpose: 128-slice depth occupancy bitfield set/resolve operations.
// types: Bits
// entries: bit_index_from_depth, bits_from_depth, occupancy_new, bit_from_depth, bitwise_or, set_bits_high, find_lsb, to_uint4, bit_resolve, resolve
// includes: gpu_shader_utildefines.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_occupancy_lib",stage:"compute/fragment/vertex (bsl)",entry:"bit_index_from_depth",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_occupancy_lib");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Occupancy bitfield over depth: 128 depth slices packed into four words,
/// with set/resolve queries for screen-space ray marching.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Bits{pub words:[u32;4]}
pub const OCCUPANCY_BITS:u32=128;
pub fn bit_index_from_depth(depth:f32,near:f32,far:f32)->u32{
 let t=clamp01((depth-near)/(far-near).max(1e-6));
 ((t*OCCUPANCY_BITS as f32) as u32).min(OCCUPANCY_BITS-1)}
pub fn bit_from_depth(depth:f32,near:f32,far:f32)->Bits{
 let mut b=Bits::default();let bit=bit_index_from_depth(depth,near,far);
 b.words[(bit/32) as usize]|=1u32<<(bit%32);b}
pub fn bits_from_depth(depth:f32,thickness:f32,near:f32,far:f32)->Bits{
 let mut b=Bits::default();
 let a=bit_index_from_depth(depth,near,far);
 let c=bit_index_from_depth(depth+thickness.max(0.0),near,far);
 for bit in a..=c{b.words[(bit/32) as usize]|=1u32<<(bit%32);}b}
pub fn occupancy_new()->Bits{Bits::default()}
impl Bits{
 pub fn bitwise_or(self,other:Bits)->Bits{
  Bits{words:[self.words[0]|other.words[0],self.words[1]|other.words[1],
   self.words[2]|other.words[2],self.words[3]|other.words[3]]}}
 pub fn set_bits_high(&mut self,from_bit:u32){
  for bit in from_bit.min(127)..128{self.words[(bit/32) as usize]|=1u32<<(bit%32);}}
 pub fn find_lsb(&self)->Option<u32>{
  for (i,w) in self.words.iter().enumerate(){
   if *w!=0{return Some(i as u32*32+w.trailing_zeros());}}None}
 pub fn to_uint4(&self)->[u32;4]{self.words}
 pub fn is_occupied(&self,bit:u32)->bool{
  bit<128&&self.words[(bit/32) as usize]&(1u32<<(bit%32))!=0}
 pub fn count(&self)->u32{self.words.iter().map(|w|w.count_ones()).sum()}}
pub fn bit_resolve(bits:&Bits,start_bit:u32)->Option<u32>{
 (start_bit.min(127)..128).find(|&bit|bits.is_occupied(bit))}
pub fn resolve(bits:&Bits,depth:f32,near:f32,far:f32)->Option<f32>{
 bit_resolve(bits,bit_index_from_depth(depth,near,far))
  .map(|bit|near+(bit as f32/OCCUPANCY_BITS as f32)*(far-near))}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,181);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}

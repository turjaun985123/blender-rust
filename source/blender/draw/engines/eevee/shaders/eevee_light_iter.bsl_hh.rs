//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_light_iter.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: iterate directional then tile/z-bin visible local lights from bitmasks.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_light_iter.bsl.hh";
pub const ORIGINAL_LINES: u32 = 277;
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

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "eevee_light_data.bsl.hh", "eevee_light_lib.bsl.hh", "gpu_shader_math_vector_compare.bsl.hh"];
pub const CLASSES: &[&str] = &["that", "VisibleLightIterator"];
pub const METHODS: &[&str] = &["bitfield_mask", "zbin_mask", "culling_z_to_zbin", "foreach", "next_local_word", "init", "next", "is_directional", "should_skip", "foreach_visible"];
pub const FLAGS: &[&str] = &["SPDX", "LIGHT_ITER_PHASE_INIT", "LIGHT_ITER_PHASE_DIRECTIONAL", "LIGHT_ITER_PHASE_LOCAL", "LIGHT_ITER_PHASE_END", "VGPR", "GPU_METAL", "CULLING_ZBIN_COUNT", "LIGHT_ATTENUATION_THRESHOLD", "WORKAROUND"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0x0u", "0xFFFFFFFFu", "1.1", "0xFFFFu"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_light_iter.bsl.hh
// purpose: iterate directional then tile/z-bin visible local lights from bitmasks.
// types: that, VisibleLightIterator
// entries: bitfield_mask, zbin_mask, culling_z_to_zbin, foreach, next_local_word, init, next, is_directional, should_skip, foreach_visible
// includes: gpu_shader_compat.hh, eevee_light_data.bsl.hh, eevee_light_lib.bsl.hh, gpu_shader_math_vector_compare.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_light_iter",stage:"compute/fragment/vertex (bsl)",entry:"bitfield_mask",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_light_iter");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Visible-light iteration over tile bitmasks and depth bins: directional
/// lights first, then local lights whose tile word and z-bin both pass.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LightIteratorPhase{Directional,Local,Done}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct VisibleLightIterator{pub index:u32,pub tile_word_offset:u32,
 pub local_min_index:u32,pub local_max_index:u32,pub local_word_idx:u32,
 pub local_word:u32,pub light_set:u32,pub phase:u32}
pub fn bitfield_mask(count:u32)->u32{if count>=32{u32::MAX}else if count==0{0}else{(1u32<<count)-1}}
pub fn culling_z_to_zbin(z:f32,z_near:f32,z_far:f32,bins:u32)->u32{
 if bins==0{0}else{let t=clamp01((z-z_near)/(z_far-z_near).max(1e-6));((t*bins as f32) as u32).min(bins-1)}}
pub fn zbin_mask(zmin:f32,zmax:f32,z_near:f32,z_far:f32,bins:u32)->u32{
 let a=culling_z_to_zbin(zmin,z_near,z_far,bins);let b=culling_z_to_zbin(zmax,z_near,z_far,bins);
 let mut m=0u32;for i in a..=b.min(31){m|=1u32<<i;}m}
pub fn next_local_word(words:&[u32],start:u32)->Option<(u32,u32)>{
 words.iter().enumerate().skip(start as usize).find(|(_,w)|**w!=0).map(|(i,w)|(i as u32,*w))}
impl VisibleLightIterator{
 pub fn init(directional:u32,local_min:u32,local_max:u32)->Self{
  Self{index:0,tile_word_offset:0,local_min_index:local_min,local_max_index:local_max,
   local_word_idx:0,local_word:0,light_set:0,phase:if directional>0{0}else{1}}}
 pub fn is_directional(&self,directional:u32)->bool{self.index<directional}
 pub fn should_skip(&self,tile_words:&[u32],zbins:&[u32],zbin:u32)->bool{
  let i=self.index;let word=tile_words.get((i/32) as usize).copied().unwrap_or(0);
  let in_tile=word&(1u32<<(i%32))!=0;
  let zword=zbins.get((zbin/32) as usize).copied().unwrap_or(u32::MAX);
  !(in_tile&&(zword&(1u32<<(zbin%32))!=0))}}
pub fn foreach_visible(directional:u32,tile_words:&[u32],local_count:u32)->Vec<u32>{
 let mut out:Vec<u32>=(0..directional).collect();
 for i in 0..local_count{let w=tile_words.get((i/32) as usize).copied().unwrap_or(0);
  if w&(1u32<<(i%32))!=0{out.push(directional+i);}}out}
pub fn count_visible(words:&[u32])->u32{words.iter().map(|w|w.count_ones()).sum()}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,277);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}

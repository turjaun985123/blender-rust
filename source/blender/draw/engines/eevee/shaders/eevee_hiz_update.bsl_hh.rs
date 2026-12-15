//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_hiz_update.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: reduce depth tiles into a hierarchical-Z mip chain, electing the last tile for coarser levels.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_hiz_update.bsl.hh";
pub const ORIGINAL_LINES: u32 = 227;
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

pub const INCLUDES: &[&str] = &["eevee_defines.hh", "eevee_reverse_z_lib.bsl.hh", "gpu_shader_math_vector.bsl.hh", "gpu_shader_math_vector_reduce.bsl.hh"];
pub const CLASSES: &[&str] = &["Update"];
pub const METHODS: &[&str] = &["load_local_depths", "store_local_depth", "elect_tile", "update_main"];
pub const FLAGS: &[&str] = &["SPDX", "SFLOAT_32", "HIZ_GROUP_SIZE", "GLSL_CPP_STUBS"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_hiz_update.bsl.hh
// purpose: reduce depth tiles into a hierarchical-Z mip chain, electing the last tile for coarser levels.
// types: Update
// entries: load_local_depths, store_local_depth, elect_tile, update_main
// includes: eevee_defines.hh, eevee_reverse_z_lib.bsl.hh, gpu_shader_math_vector.bsl.hh, gpu_shader_math_vector_reduce.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_hiz_update",stage:"compute/fragment/vertex (bsl)",entry:"load_local_depths",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_hiz_update");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Hierarchical-Z update: each workgroup reduces a depth tile into the next
/// mip; the last finishing tile is elected to build coarser levels.
pub fn load_local_depths(depths:&[f32],base:usize,count:usize,fallback:f32)->Vec<f32>{
 (0..count).map(|i|depths.get(base+i).copied().unwrap_or(fallback)).collect()}
pub fn reduce_2x2(d:[f32;4],use_max:bool)->f32{
 if use_max{d.iter().fold(f32::MIN,|a,&b|a.max(b))}else{d.iter().fold(f32::MAX,|a,&b|a.min(b))}}
pub fn store_local_depth(mip:&mut [f32],texel:usize,value:f32){if let Some(s)=mip.get_mut(texel){*s=value;}}
pub fn elect_tile(finished:u32,num_groups:Uint2)->bool{
 let last=num_groups[0].saturating_mul(num_groups[1]).saturating_sub(1);finished>=last}
pub fn thread_id(local:Uint2,group_size:u32)->u32{local[1]*group_size+local[0]}
pub fn mip_size(base:Uint2,level:u32)->Uint2{[ (base[0]>>level).max(1),(base[1]>>level).max(1)]}
pub fn mip_levels(base:Uint2)->u32{32-base[0].max(base[1]).max(1).leading_zeros()}
pub fn update_main(depths:&[f32],size:Uint2,use_max:bool)->Vec<f32>{
 let out_size=mip_size(size,1);let mut out=vec![0.0;(out_size[0]*out_size[1]) as usize];
 for y in 0..out_size[1]{for x in 0..out_size[0]{
  let sx=(x*2).min(size[0]-1);let sy=(y*2).min(size[1]-1);
  let at=|dx:u32,dy:u32|depths.get((((sy+dy).min(size[1]-1))*size[0]+(sx+dx).min(size[0]-1)) as usize).copied().unwrap_or(1.0);
  store_local_depth(&mut out,(y*out_size[0]+x) as usize,reduce_2x2([at(0,0),at(1,0),at(0,1),at(1,1)],use_max));}}
 out}
pub fn build_chain(depths:&[f32],size:Uint2,use_max:bool)->Vec<Vec<f32>>{
 let mut chain=vec![depths.to_vec()];let mut cur_size=size;
 while cur_size[0]>1||cur_size[1]>1{let next=update_main(chain.last().unwrap(),cur_size,use_max);
  cur_size=mip_size(cur_size,1);chain.push(next);}chain}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,227);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}

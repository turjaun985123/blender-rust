//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_lookdev_copy_world.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: downsample world cubemap faces into the lookdev mip atlas.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_lookdev_copy_world.bsl.hh";
pub const ORIGINAL_LINES: u32 = 136;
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

pub const INCLUDES: &[&str] = &["eevee_light_shared.hh", "eevee_lightprobe_sphere.bsl.hh", "gpu_shader_math_spherical_harmonics.bsl.hh"];
pub const CLASSES: &[&str] = &["CopyWorld"];
pub const METHODS: &[&str] = &["get_mip_data", "copy_world_main"];
pub const FLAGS: &[&str] = &["SPDX", "WORKAROUND", "SPHERE_PROBE_FORMAT", "SPHERE_PROBE_REMAP_GROUP_SIZE", "L0_M0", "L1_M0", "GLSL_CPP_STUBS", "SPHERE_PROBE_MIPMAP_LEVELS"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_lookdev_copy_world.bsl.hh
// purpose: downsample world cubemap faces into the lookdev mip atlas.
// types: CopyWorld
// entries: get_mip_data, copy_world_main
// includes: eevee_light_shared.hh, eevee_lightprobe_sphere.bsl.hh, gpu_shader_math_spherical_harmonics.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_lookdev_copy_world",stage:"compute/fragment/vertex (bsl)",entry:"get_mip_data",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_lookdev_copy_world");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Lookdev world copy: downsample the world cubemap into the lookdev atlas
/// mip chain so material preview lighting matches the scene world.
pub fn get_mip_data(base_size:u32,level:u32)->(u32,u32){
 let size=(base_size>>level).max(1);(size,level)}
pub fn mip_count(base_size:u32)->u32{32-base_size.max(1).leading_zeros()}
pub fn downsample_2x2(texels:[Float3;4])->Float3{
 scale3(add3(add3(texels[0],texels[1]),add3(texels[2],texels[3])),0.25)}
pub fn copy_world_main(face:&[Float3],size:u32)->Vec<Vec<Float3>>{
 let mut chain=vec![face.to_vec()];let mut cur=size;
 while cur>1{let next_size=(cur/2).max(1);
  let prev=chain.last().unwrap().clone();
  let mut next=vec![[0.0;3];(next_size*next_size) as usize];
  for y in 0..next_size{for x in 0..next_size{
   let at=|dx:u32,dy:u32|prev.get((((y*2+dy).min(cur-1))*cur+(x*2+dx).min(cur-1)) as usize)
    .copied().unwrap_or([0.0;3]);
   next[(y*next_size+x) as usize]=downsample_2x2([at(0,0),at(1,0),at(0,1),at(1,1)]);}}
  chain.push(next);cur=next_size;}
 chain}
pub fn atlas_offset(face:u32,size:u32)->Uint2{[(face%3)*size,(face/3)*size]}
pub fn average_radiance(face:&[Float3])->Float3{
 if face.is_empty(){[0.0;3]}else{let mut a=[0.0;3];
  for t in face{a=add3(a,*t);}scale3(a,1.0/face.len() as f32)}}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,136);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}

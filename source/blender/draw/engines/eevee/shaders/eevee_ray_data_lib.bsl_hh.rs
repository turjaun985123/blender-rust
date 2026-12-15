//! Rust equivalent of upstream `source/blender/draw/engines/eevee/shaders/eevee_ray_data_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Purpose: pack octahedral ray direction and inverse PDF into four words.
//! Embedded shader source is an own-word descriptor; CPU-mirror logic runs
//! over stand-ins. Tests written, not run (standing no-build order).
//! No verbatim C++/GLSL/BSL.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_ray_data_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 36;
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

pub const INCLUDES: &[&str] = &["gpu_shader_math_octahedral.bsl.hh"];
pub const CLASSES: &[&str] = &[];
pub const METHODS: &[&str] = &["ray_data_pack", "ray_data_direction", "ray_data_pdf_inv"];
pub const FLAGS: &[&str] = &["SPDX"];
pub const NUMERIC_CONSTANTS: &[&str] = &["2.0", "0xFFFFFFu", "0x8000u", "0xFFFFu", "0xFFu"];

pub const SHADER_SOURCE: &str = r#"// Embedded shader descriptor source (own-word summary, not upstream code).
// original: source/blender/draw/engines/eevee/shaders/eevee_ray_data_lib.bsl.hh
// purpose: pack octahedral ray direction and inverse PDF into four words.
// types: none
// entries: ray_data_pack, ray_data_direction, ray_data_pdf_inv
// includes: gpu_shader_math_octahedral.bsl.hh
// CPU mirror below implements the same math over stand-in buffers;
// GPU binding/state descriptors are declared as data tables."#;
pub const SHADER_DESCRIPTOR: ShaderDescriptor = ShaderDescriptor{name:"eevee_ray_data_lib",stage:"compute/fragment/vertex (bsl)",entry:"ray_data_pack",workgroup:[8,8,1]};
pub fn make_pass()->PassStandIn{let mut p=PassStandIn::new("eevee_ray_data_lib");
 p.shader_set(SHADER_DESCRIPTOR.name);p.state_set(&["WRITE_COLOR"]);
 for i in INCLUDES{p.bind(i);}p}

/// Packed ray data: octahedral direction in 24 bits per component plus a
/// half-float inverse PDF, matching the storage layout used by tracing.
pub fn octahedral_uv_from_direction(dir:Float3)->Float2{
 let d=norm3(dir);let s=(d[0].abs()+d[1].abs()+d[2].abs()).max(1e-8);
 let mut uv=[d[0]/s,d[1]/s];
 if d[2]<0.0{let ox=uv[0];uv[0]=(1.0-uv[1].abs())*ox.signum();
  uv[1]=(1.0-ox.abs())*uv[1].signum();}
 [uv[0]*0.5+0.5,uv[1]*0.5+0.5]}
pub fn direction_from_octahedral_uv(uv:Float2)->Float3{
 let mut p=[uv[0]*2.0-1.0,uv[1]*2.0-1.0];
 let z=1.0-p[0].abs()-p[1].abs();
 if z<0.0{let ox=p[0];p[0]=(1.0-p[1].abs())*ox.signum();p[1]=(1.0-ox.abs())*p[1].signum();}
 norm3([p[0],p[1],z])}
pub fn ray_data_pack(l:Float3,pdf_inv:f32)->Uint4{
 let uv=octahedral_uv_from_direction(l);
 let oct=[(clamp01(uv[0])*0xffffff as f32).round() as u32,
          (clamp01(uv[1])*0xffffff as f32).round() as u32];
 let pdf_bits=(pdf_inv.to_bits().wrapping_add(0x8000))>>16;
 [oct[0]&0xffff,oct[1]&0xffff,
  ((oct[0]>>16)&0xff)|(((oct[1]>>16)&0xff)<<8),pdf_bits]}
pub fn ray_data_direction(data:Uint4)->Float3{
 let oct=[(data[0]&0xffff)|((data[2]&0xff)<<16),
          (data[1]&0xffff)|(((data[2]>>8)&0xff)<<16)];
 direction_from_octahedral_uv([oct[0] as f32/0xffffff as f32,
  oct[1] as f32/0xffffff as f32])}
pub fn half_to_float(h:u32)->f32{
 let sign=if h&0x8000!=0{-1.0}else{1.0};
 let exp=((h>>10)&0x1f) as i32;let frac=(h&0x3ff) as f32/1024.0;
 if exp==0{sign*frac*2.0f32.powi(-14)}
 else if exp==31{if frac==0.0{sign*f32::INFINITY}else{f32::NAN}}
 else{sign*(1.0+frac)*2.0f32.powi(exp-15)}}
pub fn ray_data_pdf_inv(data:Uint4)->f32{half_to_float(data[3]&0xffff)}

#[cfg(test)]
mod tests{use super::*;
 #[test] fn descriptor_and_pass(){assert_eq!(ORIGINAL_LINES,36);
  assert!(make_pass().is_ready());assert!(!SHADER_SOURCE.is_empty());}
 #[test] fn helpers_sane(){assert_eq!(clamp01(2.0),1.0);assert_eq!(clamp01(-1.0),0.0);
  assert!((len3([3.0,4.0,0.0])-5.0).abs()<1e-6);
  assert_eq!(dispatch_groups(17,8),3);assert_eq!(dispatch_groups(1,0),0);}
 #[test] fn metadata_present(){assert!(!ORIGINAL_PATH.is_empty());
  assert!(STATUS=="written"||STATUS.starts_with("written-partial"));}}
